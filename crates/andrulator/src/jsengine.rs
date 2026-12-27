//! Minimal clean-room JavaScript + DOM interpreter for the WebView fallback.
//!
//! This is not a full JS engine: it is a small tree-walking interpreter that
//! covers the script subset commonly found in simple WebView pages and
//! Capacitor-style boot shims: declarations, functions, conditionals/loops,
//! string/array basics, JSON, console, timers, DOM element creation and
//! mutation (getElementById/querySelector/createElement/appendChild/
//! textContent/innerHTML/classList/dataset/style/attributes/events), plus
//! synchronous calls into registered `addJavascriptInterface` objects.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cell::RefCell;

use crate::vm::{Val, Vm, VmError};

// ---------------------------------------------------------------------------
// Values
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub enum JsVal {
    Undefined,
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Obj(Rc<RefCell<Obj>>),
    Func(Rc<Func>),
}

pub struct Func {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
    pub env: Env,
    pub is_async: bool,
}

#[derive(Clone)]
pub struct Env(Rc<RefCell<Scope>>);

pub struct Scope {
    vars: BTreeMap<String, JsVal>,
    parent: Option<Env>,
}

impl Env {
    pub fn root() -> Env {
        Env(Rc::new(RefCell::new(Scope { vars: BTreeMap::new(), parent: None })))
    }
    pub fn child(&self) -> Env {
        Env(Rc::new(RefCell::new(Scope { vars: BTreeMap::new(), parent: Some(self.clone()) })))
    }
    pub fn get(&self, name: &str) -> Option<JsVal> {
        let s = self.0.borrow();
        if let Some(v) = s.vars.get(name) { return Some(v.clone()); }
        match &s.parent { Some(p) => p.get(name), None => None }
    }
    pub fn set(&self, name: &str, v: JsVal) {
        let mut s = self.0.borrow_mut();
        if s.vars.contains_key(name) { s.vars.insert(String::from(name), v); return; }
        // Walk up to find an existing binding.
        drop(s);
        let mut cur = Some(self.clone());
        while let Some(e) = cur {
            let mut b = e.0.borrow_mut();
            if b.vars.contains_key(name) { b.vars.insert(String::from(name), v); return; }
            cur = b.parent.clone();
        }
        self.0.borrow_mut().vars.insert(String::from(name), v);
    }
    pub fn declare(&self, name: &str, v: JsVal) {
        self.0.borrow_mut().vars.insert(String::from(name), v);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeKind {
    Element,
    Text,
    Document,
}

pub struct Obj {
    pub kind: ObjKind,
}

pub enum ObjKind {
    Plain(BTreeMap<String, JsVal>),
    /// DOM node. `tag` is lowercase for elements; `text` for text nodes.
    Node {
        kind: NodeKind,
        tag: String,
        attrs: BTreeMap<String, String>,
        children: Vec<usize>,
        parent: usize,
        text: String,
    },
    Array(Vec<JsVal>),
    /// Native host object (document/window/console/JSON/Math etc.).
    Native(String),
    /// A Java object registered via addJavascriptInterface.
    Bridge(Val),
}

impl JsVal {
    pub fn truthy(&self) -> bool {
        match self {
            JsVal::Undefined | JsVal::Null => false,
            JsVal::Bool(b) => *b,
            JsVal::Num(n) => *n != 0.0 && !n.is_nan(),
            JsVal::Str(s) => !s.is_empty(),
            JsVal::Obj(_) | JsVal::Func(_) => true,
        }
    }
    pub fn to_num(&self) -> f64 {
        match self {
            JsVal::Undefined => f64::NAN,
            JsVal::Null => 0.0,
            JsVal::Bool(b) => if *b { 1.0 } else { 0.0 },
            JsVal::Num(n) => *n,
            JsVal::Str(s) => s.trim().parse::<f64>().unwrap_or(f64::NAN),
            _ => f64::NAN,
        }
    }
    pub fn to_str(&self) -> String {
        match self {
            JsVal::Undefined => String::from("undefined"),
            JsVal::Null => String::from("null"),
            JsVal::Bool(b) => String::from(if *b { "true" } else { "false" }),
            JsVal::Num(n) => {
                if *n == (*n as i64) as f64 && if *n < 0.0 { -*n } else { *n } < 1e15 { format!("{}", *n as i64) } else { format!("{}", n) }
            }
            JsVal::Str(s) => s.clone(),
            JsVal::Obj(o) => {
                let b = o.borrow();
                match &b.kind {
                    ObjKind::Array(a) => {
                        let mut out = String::new();
                        for (i, v) in a.iter().enumerate() {
                            if i > 0 { out.push(','); }
                            if !matches!(v, JsVal::Undefined | JsVal::Null) { out.push_str(&v.to_str()); }
                        }
                        out
                    }
                    ObjKind::Node { kind, text, .. } if *kind == NodeKind::Text => text.clone(),
                    _ => String::from("[object Object]"),
                }
            }
            JsVal::Func(f) => format!("function {}", f.name),
        }
    }
    pub fn is_nullish(&self) -> bool { matches!(self, JsVal::Undefined | JsVal::Null) }
}

fn obj(k: ObjKind) -> JsVal {
    JsVal::Obj(Rc::new(RefCell::new(Obj { kind: k })))
}

fn promise_val(v: JsVal) -> JsVal {
    let mut m = BTreeMap::new();
    m.insert(String::from("__promise"), JsVal::Bool(true));
    m.insert(String::from("__value"), v);
    obj(ObjKind::Plain(m))
}
fn is_promise(v: &JsVal) -> Option<JsVal> {
    if let JsVal::Obj(o) = v {
        if let ObjKind::Plain(m) = &o.borrow().kind {
            if matches!(m.get("__promise"), Some(JsVal::Bool(true))) {
                return Some(m.get("__value").cloned().unwrap_or(JsVal::Undefined));
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// DOM
// ---------------------------------------------------------------------------

pub struct Dom {
    pub nodes: Vec<ObjKind>,
    pub listeners: BTreeMap<usize, Vec<(String, JsVal)>>,
    pub next_id: usize,
}

impl Dom {
    fn new() -> Dom {
        let mut d = Dom { nodes: Vec::new(), listeners: BTreeMap::new(), next_id: 0 };
        // node 0: document, node 1: <html>, node 2: <head>, node 3: <body>
        d.nodes.push(ObjKind::Node { kind: NodeKind::Document, tag: String::from("#document"), attrs: BTreeMap::new(), children: Vec::new(), parent: usize::MAX, text: String::new() });
        d.nodes.push(ObjKind::Node { kind: NodeKind::Element, tag: String::from("html"), attrs: BTreeMap::new(), children: Vec::new(), parent: 0, text: String::new() });
        d.nodes.push(ObjKind::Node { kind: NodeKind::Element, tag: String::from("head"), attrs: BTreeMap::new(), children: Vec::new(), parent: 1, text: String::new() });
        d.nodes.push(ObjKind::Node { kind: NodeKind::Element, tag: String::from("body"), attrs: BTreeMap::new(), children: Vec::new(), parent: 1, text: String::new() });
        if let ObjKind::Node { children, .. } = &mut d.nodes[0] { children.push(1); }
        if let ObjKind::Node { children, .. } = &mut d.nodes[1] { children.push(2); children.push(3); }
        d.next_id = 4;
        d
    }
    fn new_node(&mut self, kind: ObjKind) -> usize {
        let id = self.nodes.len();
        self.nodes.push(kind);
        id
    }
    pub fn text_content(&self, id: usize) -> String {
        match &self.nodes[id] {
            ObjKind::Node { kind, text, children, .. } => {
                if *kind == NodeKind::Text { return text.clone(); }
                let mut out = String::new();
                for (i, c) in children.iter().enumerate() {
                    if i > 0 { out.push('\n'); }
                    let t = self.text_content(*c);
                    if !t.is_empty() { out.push_str(&t); }
                }
                out
            }
            _ => String::new(),
        }
    }
    fn append_child(&mut self, parent: usize, child: usize) {
        // detach from old parent
        if let ObjKind::Node { parent: p, .. } = &self.nodes[child] {
            let oldp = *p;
            if oldp != usize::MAX {
                if let ObjKind::Node { children, .. } = &mut self.nodes[oldp] { children.retain(|x| *x != child); }
            }
        }
        if let ObjKind::Node { parent: p, .. } = &mut self.nodes[child] { *p = parent; }
        if let ObjKind::Node { children, .. } = &mut self.nodes[parent] { children.push(child); }
    }
    fn remove_child(&mut self, parent: usize, child: usize) {
        if let ObjKind::Node { children, .. } = &mut self.nodes[parent] { children.retain(|x| *x != child); }
        if let ObjKind::Node { parent: p, .. } = &mut self.nodes[child] { *p = usize::MAX; }
    }
    fn find_by_id(&self, id: &str) -> Option<usize> {
        for (i, n) in self.nodes.iter().enumerate() {
            if let ObjKind::Node { attrs, .. } = n {
                if attrs.get("id").map(|x| x == id).unwrap_or(false) { return Some(i); }
            }
        }
        None
    }
    fn matches_selector(&self, id: usize, sel: &str) -> bool {
        let n = match &self.nodes[id] { ObjKind::Node { attrs, tag, .. } => (attrs, tag), _ => return false };
        let (attrs, tag) = n;
        let sel = sel.trim();
        if sel.is_empty() { return false; }
        // Support simple compound selectors: tag, #id, .class, [attr], combinations
        // like `button.primary`, and comma-separated lists (handled by caller).
        let mut rest = sel;
        if !rest.starts_with('#') && !rest.starts_with('.') && !rest.starts_with('[') && !rest.starts_with('*') {
            let end = rest.find(|c: char| c == '#' || c == '.' || c == '[').unwrap_or(rest.len());
            let t = &rest[..end];
            if t != "*" && !tag.eq_ignore_ascii_case(t) { return false; }
            rest = &rest[end..];
        }
        while !rest.is_empty() {
            if let Some(r) = rest.strip_prefix('#') {
                let end = r.find(|c: char| c == '.' || c == '[' || c == '#').unwrap_or(r.len());
                let want = &r[..end];
                if attrs.get("id").map(|x| x != want).unwrap_or(true) { return false; }
                rest = &r[end..];
            } else if let Some(r) = rest.strip_prefix('.') {
                let end = r.find(|c: char| c == '.' || c == '[' || c == '#').unwrap_or(r.len());
                let want = &r[..end];
                let cls = attrs.get("class").map(|s| s.as_str()).unwrap_or("");
                if !cls.split_whitespace().any(|c| c == want) { return false; }
                rest = &r[end..];
            } else if let Some(r) = rest.strip_prefix('[') {
                let end = r.find(']').unwrap_or(r.len());
                let inner = &r[..end];
                let (k, v) = match inner.find('=') {
                    Some(i) => (&inner[..i], Some(inner[i + 1..].trim_matches(|c| c == '"' || c == '\''))),
                    None => (inner, None),
                };
                match (attrs.get(k), v) {
                    (None, _) => return false,
                    (Some(_), None) => {}
                    (Some(av), Some(vv)) => if av != vv { return false; },
                }
                rest = if end < r.len() { &r[end + 1..] } else { "" };
            } else {
                return false;
            }
        }
        true
    }
    pub fn child_all(&self, id: usize) -> Vec<usize> {
        match &self.nodes[id] { ObjKind::Node { children, .. } => children.clone(), _ => Vec::new() }
    }
    fn query(&self, root: usize, sel: &str) -> Vec<usize> {
        let mut out = Vec::new();
        for part in sel.split(',') {
            let part = part.trim();
            // Descendant combinator support (simple: last token matched anywhere under root).
            let last = part.split_whitespace().last().unwrap_or(part);
            let mut stack = Vec::new();
            if let ObjKind::Node { children, .. } = &self.nodes[root] { for c in children.iter().rev() { stack.push(*c); } }
            while let Some(id) = stack.pop() {
                if self.matches_selector(id, last) { out.push(id); }
                if let ObjKind::Node { children, .. } = &self.nodes[id] { for c in children.iter().rev() { stack.push(*c); } }
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// HTML parsing (simple)
// ---------------------------------------------------------------------------

const VOID_TAGS: &[&str] = &["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"];

fn decode_entities(s: &str) -> String {
    s.replace("&nbsp;", " ").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&#x27;", "'")
}

fn parse_attrs(s: &str) -> (String, BTreeMap<String, String>, bool) {
    let mut tag = String::new();
    let mut attrs = BTreeMap::new();
    let mut self_close = false;
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'/' && b[i] != b'>' { tag.push(b[i] as char); i += 1; }
    while i < b.len() {
        while i < b.len() && (b[i] as char).is_whitespace() { i += 1; }
        if i >= b.len() { break; }
        if b[i] == b'/' { self_close = true; i += 1; continue; }
        if b[i] == b'>' { i += 1; continue; }
        let mut k = String::new();
        while i < b.len() && !(b[i] as char).is_whitespace() && b[i] != b'=' && b[i] != b'>' && b[i] != b'/' { k.push(b[i] as char); i += 1; }
        while i < b.len() && (b[i] as char).is_whitespace() { i += 1; }
        let mut v = String::new();
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && (b[i] as char).is_whitespace() { i += 1; }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i]; i += 1;
                while i < b.len() && b[i] != q { v.push(b[i] as char); i += 1; }
                if i < b.len() { i += 1; }
            } else {
                while i < b.len() && !(b[i] as char).is_whitespace() && b[i] != b'>' { v.push(b[i] as char); i += 1; }
            }
        }
        if !k.is_empty() { attrs.insert(k.to_ascii_lowercase(), decode_entities(&v)); }
    }
    (tag.to_ascii_lowercase(), attrs, self_close)
}

/// Parse an HTML document into `dom`; returns inline script bodies and
/// external script sources in document order.
pub fn parse_html(dom: &mut Dom, html: &str) -> Vec<(String, Option<String>)> {
    let mut scripts: Vec<(String, Option<String>)> = Vec::new();
    let b = html.as_bytes();
    let mut i = 0;
    let mut stack: Vec<usize> = alloc::vec![3usize]; // body
    let mut raw_tag: Option<String> = None;
    while i < b.len() {
        if let Some(rt) = raw_tag.clone() {
            // Inside <script>/<style>: read until closing tag.
            let close = format!("</{}", rt);
            let lower = html[i..].to_ascii_lowercase();
            let end = match lower.find(&close) { Some(p) => i + p, None => b.len() };
            if rt == "script" {
                let body = html[i..end].to_string();
                let cur = *stack.last().unwrap_or(&3);
                if let ObjKind::Node { attrs, .. } = &dom.nodes[cur] {
                    if let Some(src) = attrs.get("src") { scripts.push((String::new(), Some(src.clone()))); }
                }
                if !body.trim().is_empty() { scripts.push((body, None)); }
            }
            i = end;
            raw_tag = None;
            continue;
        }
        if b[i] == b'<' {
            if i + 1 < b.len() && b[i + 1] == b'!' {
                // comment or doctype
                if html[i..].starts_with("<!--") {
                    match html[i + 4..].find("-->") { Some(p) => { i = i + 4 + p + 3; continue; } None => { i = b.len(); continue; } }
                }
                match html[i..].find('>') { Some(p) => { i += p + 1; continue; } None => break }
            }
            let end = match html[i..].find('>') { Some(p) => i + p, None => b.len() };
            let inner = &html[i + 1..end];
            i = end + 1;
            if inner.starts_with('/') {
                let name = inner[1..].trim().to_ascii_lowercase();
                // pop until matching tag
                let mut idx = stack.len();
                while idx > 1 {
                    idx -= 1;
                    if let ObjKind::Node { tag, .. } = &dom.nodes[stack[idx]] {
                        if *tag == name { stack.truncate(idx); break; }
                    }
                }
                continue;
            }
            let (tag, attrs, self_close) = parse_attrs(inner);
            if tag.is_empty() { continue; }
            // Map document structure tags onto the pre-created document tree
            // (html=1, head=2, body=3) so document.title/body/head work.
            if tag == "html" || tag == "head" || tag == "body" {
                let nid = if tag == "html" { 1 } else if tag == "head" { 2 } else { 3 };
                if let ObjKind::Node { attrs: a, .. } = &mut dom.nodes[nid] { for (k, v) in attrs { a.insert(k, v); } }
                if !self_close {
                    // pop to body if switching to a new structural section
                    while stack.len() > 1 { stack.pop(); }
                    stack.push(nid);
                }
                continue;
            }
            let parent = *stack.last().unwrap_or(&3);
            let node = dom.new_node(ObjKind::Node { kind: NodeKind::Element, tag: tag.clone(), attrs, children: Vec::new(), parent, text: String::new() });
            dom.append_child(parent, node);
            if tag == "script" || tag == "style" { raw_tag = Some(tag.clone()); }
            if !self_close && !VOID_TAGS.contains(&tag.as_str()) { stack.push(node); }
            continue;
        }
        // text until next '<'
        let start = i;
        while i < b.len() && b[i] != b'<' { i += 1; }
        let raw = &html[start..i];
        if raw.trim().is_empty() { continue; }
        let parent = *stack.last().unwrap_or(&3);
        let node = dom.new_node(ObjKind::Node { kind: NodeKind::Text, tag: String::from("#text"), attrs: BTreeMap::new(), children: Vec::new(), parent, text: decode_entities(raw.trim()) });
        dom.append_child(parent, node);
    }
    scripts
}

// ---------------------------------------------------------------------------
// Lexer
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Ident(String),
    Punct(String),
    Regex(String, String),
    Eof,
}

fn lex(src: &str) -> Vec<Tok> {
    let b = src.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i] as char;
        if c.is_whitespace() { i += 1; continue; }
        if c == '/' && i + 1 < b.len() && b[i + 1] == b'/' { while i < b.len() && b[i] != b'\n' { i += 1; } continue; }
        if c == '/' && i + 1 < b.len() && b[i + 1] == b'*' { i += 2; while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') { i += 1; } i += 2; continue; }
        if c.is_ascii_digit() || (c == '.' && i + 1 < b.len() && (b[i + 1] as char).is_ascii_digit()) {
            let start = i;
            while i < b.len() && ((b[i] as char).is_ascii_digit() || b[i] == b'.' || ((b[i] == b'e' || b[i] == b'E') && i + 1 < b.len())) { i += 1; }
            let s = &src[start..i];
            out.push(Tok::Num(s.parse::<f64>().unwrap_or(0.0)));
            continue;
        }
        if c == '"' || c == '\'' || c == '`' {
            let q = b[i]; i += 1;
            let mut s = String::new();
            while i < b.len() && b[i] != q {
                if b[i] == b'\\' && i + 1 < b.len() {
                    i += 1;
                    match b[i] as char {
                        'n' => s.push('\n'), 't' => s.push('\t'), 'r' => s.push('\r'),
                        'u' => {
                            if i + 4 < b.len() && b[i + 1].is_ascii() && b[i + 2].is_ascii() && b[i + 3].is_ascii() && b[i + 4].is_ascii() {
                                if let Ok(cp) = u32::from_str_radix(&src[i + 1..i + 5], 16) {
                                    if let Some(ch) = char::from_u32(cp) { s.push(ch); }
                                    i += 4;
                                }
                            }
                        }
                        o => s.push(o),
                    }
                    i += 1;
                } else {
                    // copy UTF-8 char safely
                    let ch = src[i..].chars().next().unwrap_or('\u{fffd}');
                    s.push(ch);
                    i += ch.len_utf8();
                }
            }
            if i < b.len() { i += 1; }
            out.push(Tok::Str(s));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' || c == '$' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'$') { i += 1; }
            out.push(Tok::Ident(src[start..i].to_string()));
            continue;
        }
        // Non-ASCII UTF-8 character: skip it safely (never slice mid-char).
        if !c.is_ascii() {
            let n = utf8_len(b[i]);
            i = (i + n).min(b.len());
            continue;
        }
        // Regex literal: `/pattern/flags` after an expression position token
        // (e.g. `return /x/`, `=/x/`, `(/x/`, `,/x/`, `:/x/`). Without this,
        // `/` is lexed as a bare operator and the parser desynchronizes on
        // large bundles.
        if c == '/' {
            let prev_allows_regex = match out.last() {
                None => true,
                Some(Tok::Punct(p)) => !matches!(p.as_str(), ")" | "]" | "}" | "++" | "--"),
                Some(Tok::Ident(kw)) => matches!(kw.as_str(), "return" | "typeof" | "case" | "in" | "of" | "new" | "delete" | "void" | "throw" | "instanceof" | "else" | "do" | "yield" | "await"),
                _ => false,
            };
            if prev_allows_regex && i + 1 < b.len() && b[i + 1] != b'=' {
                // Scan to the closing unescaped '/' (not across a newline).
                let mut k = i + 1;
                let mut in_class = false;
                let mut ok = false;
                while k < b.len() {
                    let ch = b[k];
                    if ch == b'\\' && k + 1 < b.len() { k += 2; continue; }
                    if ch == b'\n' { break; }
                    if ch == b'[' { in_class = true; }
                    else if ch == b']' { in_class = false; }
                    else if ch == b'/' && !in_class { ok = true; break; }
                    k += 1;
                }
                if ok {
                    let pat = &src[i + 1..k];
                    let mut flags = String::new();
                    let mut fe = k + 1;
                    while fe < b.len() && (b[fe] as char).is_ascii_alphabetic() { flags.push(b[fe] as char); fe += 1; }
                    out.push(Tok::Regex(pat.to_string(), flags));
                    i = fe;
                    continue;
                }
            }
        }
        // multi-char punct (all ASCII, so byte slicing is safe here)
        let two = if i + 1 < b.len() && b[i + 1].is_ascii() { &src[i..i + 2] } else { "" };
        let three = if i + 2 < b.len() && b[i + 1].is_ascii() && b[i + 2].is_ascii() { &src[i..i + 3] } else { "" };
        if three == "===" || three == "!==" {
            out.push(Tok::Punct(three.to_string())); i += 3; continue;
        }
        if ["==", "!=", "<=", ">=", "&&", "||", "++", "--", "+=", "-=", "*=", "/=", "=>", "??"].contains(&two) {
            out.push(Tok::Punct(two.to_string())); i += 2; continue;
        }
        out.push(Tok::Punct(c.to_string()));
        i += 1;
    }
    out.push(Tok::Eof);
    out
}

fn utf8_len(b: u8) -> usize {
    if b < 0x80 { 1 } else if b & 0xE0 == 0xC0 { 2 } else if b & 0xF0 == 0xE0 { 3 } else { 4 }
}

// ---------------------------------------------------------------------------
// AST
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum Stmt {
    Var(String, Option<Expr>),
    FuncDecl(String, Vec<String>, Vec<Stmt>),
    ClassDecl(String, Option<String>, Vec<ClassMember>),
    Expr(Expr),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    For(Box<Stmt>, Option<Expr>, Option<Expr>, Vec<Stmt>),
    ForIn(String, Expr, Vec<Stmt>),
    DoWhile(Vec<Stmt>, Expr),
    Switch(Expr, Vec<(Vec<Expr>, Vec<Stmt>)>, Option<Vec<Stmt>>),
    Try(Vec<Stmt>, Option<(String, Vec<Stmt>)>, Option<Vec<Stmt>>),
    Return(Option<Expr>),
    Block(Vec<Stmt>),
    Break,
    Continue,
}

#[derive(Clone, Debug)]
enum Expr {
    Num(f64),
    Str(String),
    Bool(bool),
    Null,
    Undefined,
    Ident(String),
    This,
    Member(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    New(Box<Expr>, Vec<Expr>),
    Assign(Box<Expr>, String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
    Unary(String, Box<Expr>),
    Postfix(String, Box<Expr>),
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    Array(Vec<Expr>),
    Regex(String, String),
    Object(Vec<(String, Expr)>),
    Func(Vec<String>, Vec<Stmt>),
    AsyncFunc(Vec<String>, Vec<Stmt>),
}

#[derive(Clone, Debug)]
enum ClassMember {
    Method(String, Vec<String>, Vec<Stmt>, bool /*static*/),
    Field(String, Option<Expr>, bool /*static*/),
}

// ---------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------

struct Parser { toks: Vec<Tok>, pos: usize }

impl Parser {
    fn peek(&self) -> &Tok { self.toks.get(self.pos).unwrap_or(&Tok::Eof) }
    fn next(&mut self) -> Tok { let t = self.peek().clone(); if self.pos < self.toks.len() { self.pos += 1; } t }
    fn is_punct(&self, p: &str) -> bool { matches!(self.peek(), Tok::Punct(x) if x == p) }
    fn is_ident(&self, s: &str) -> bool { matches!(self.peek(), Tok::Ident(x) if x == s) }
    fn eat_punct(&mut self, p: &str) -> bool { if self.is_punct(p) { self.pos += 1; true } else { false } }
    fn eat_ident(&mut self, s: &str) -> bool { if self.is_ident(s) { self.pos += 1; true } else { false } }
    fn expect_punct(&mut self, p: &str) { if !self.eat_punct(p) { /* tolerant */ } }
    fn ident_name(&mut self) -> String {
        match self.next() { Tok::Ident(s) => s, Tok::Str(s) => s, _ => String::new() }
    }
    fn program(&mut self) -> Vec<Stmt> {
        let mut out = Vec::new();
        while *self.peek() != Tok::Eof {
            let before = self.pos;
            out.push(self.stmt());
            if self.pos == before { self.pos += 1; }
        }
        out
    }
    fn block(&mut self) -> Vec<Stmt> {
        let mut out = Vec::new();
        if !self.eat_punct("{") { return out; }
        while !self.is_punct("}") && *self.peek() != Tok::Eof {
            let before = self.pos;
            out.push(self.stmt());
            if self.pos == before { self.pos += 1; }
        }
        self.eat_punct("}");
        out
    }
    fn skip_to_semi(&mut self) {
        let mut depth = 0;
        loop {
            match self.peek() {
                Tok::Punct(p) if p == "(" || p == "[" || p == "{" => { depth += 1; self.pos += 1; }
                Tok::Punct(p) if p == ")" || p == "]" || p == "}" => { if depth == 0 { break; } depth -= 1; self.pos += 1; }
                Tok::Punct(p) if p == ";" && depth == 0 => { self.pos += 1; break; }
                Tok::Eof => break,
                _ => self.pos += 1,
            }
        }
    }
    fn parse_class(&mut self) -> Stmt {
        let name = if matches!(self.peek(), Tok::Ident(_)) { self.ident_name() } else { String::new() };
        let mut sup: Option<String> = None;
        if self.eat_ident("extends") {
            // superclass: identifier (possibly dotted member)
            if let Tok::Ident(_) = self.peek() { sup = Some(self.ident_name()); }
            while self.eat_punct(".") { let _ = self.ident_name(); }
        }
        let mut members = Vec::new();
        if !self.eat_punct("{") { return Stmt::ClassDecl(name, sup, members); }
        while !self.is_punct("}") && *self.peek() != Tok::Eof {
            if self.eat_punct(";") { continue; }
            let mut is_static = false;
            if self.is_ident("static") {
                // `static` modifier unless followed by '(' (a method named static)
                let next_is_paren = matches!(self.toks.get(self.pos + 1), Some(Tok::Punct(p)) if p == "(");
                if !next_is_paren { self.pos += 1; is_static = true; }
            }
            let mut is_async = false;
            if self.is_ident("async") {
                let next_ok = matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_)))
                    || matches!(self.toks.get(self.pos + 1), Some(Tok::Punct(p)) if p == "(");
                if next_ok { self.pos += 1; is_async = true; }
            }
            let mut is_getset = false;
            if (self.is_ident("get") || self.is_ident("set")) && matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_))) {
                // getter/setter accessor
                is_getset = true; self.pos += 1;
            }
            let mname = if self.is_punct("[") {
                // computed method name: skip [...]
                let mut d = 0; let mut nm = String::new();
                loop {
                    match self.next() {
                        Tok::Punct(p) if p == "[" => d += 1,
                        Tok::Punct(p) if p == "]" => { d -= 1; if d == 0 { break; } }
                        Tok::Eof => break,
                        t => { if d == 1 { nm = match t { Tok::Ident(x) => x, Tok::Str(x) => x, Tok::Num(n) => format!("{}", n), _ => String::new() }; } }
                    }
                }
                nm
            } else {
                self.ident_name()
            };
            if mname.is_empty() { self.pos += 1; continue; }
            if self.is_punct("(") {
                let params = self.params();
                let body = self.block();
                let _ = (is_async, is_getset);
                members.push(ClassMember::Method(mname, params, body, is_static));
            } else {
                // class field: `name = expr;` or `name;`
                let init = if self.eat_punct("=") { Some(self.assign()) } else { None };
                if !self.eat_punct(";") && !self.is_punct("}") && !self.is_punct("
") {
                    // tolerate missing semicolon: consume to next ; or }
                    while !self.is_punct(";") && !self.is_punct("}") && *self.peek() != Tok::Eof { self.pos += 1; }
                    self.eat_punct(";");
                }
                members.push(ClassMember::Field(mname, init, is_static));
            }
        }
        self.eat_punct("}");
        Stmt::ClassDecl(name, sup, members)
    }
    fn stmt(&mut self) -> Stmt {
        if self.eat_punct(";") { return Stmt::Block(Vec::new()); }
        // ES module syntax: imports are resolved by the module loader before
        // evaluation; ignore the statement itself.
        if self.is_ident("import") { self.pos += 1; self.skip_to_semi(); return Stmt::Block(Vec::new()); }
        if self.is_ident("export") {
            self.pos += 1;
            if self.is_ident("default") { self.pos += 1; }
            if self.is_punct("{") { self.skip_to_semi(); return Stmt::Block(Vec::new()); }
            return self.stmt();
        }
        if self.is_ident("class") { self.pos += 1; return self.parse_class(); }
        if self.is_ident("var") || self.is_ident("let") || self.is_ident("const") {
            self.pos += 1;
            return self.var_decl();
        }
        if self.eat_ident("function") {
            let name = self.ident_name();
            let params = self.params();
            let body = self.block();
            return Stmt::FuncDecl(name, params, body);
        }
        if self.eat_ident("async") {
            if self.eat_ident("function") {
                let name = self.ident_name();
                let params = self.params();
                let body = self.block();
                return Stmt::FuncDecl(format!("\u{1}async\u{1}{}", name), params, body);
            }
        }
        if self.eat_ident("if") {
            self.expect_punct("(");
            let cond = self.expr();
            self.expect_punct(")");
            let then = if self.is_punct("{") { self.block() } else { alloc::vec![self.stmt()] };
            let mut els = Vec::new();
            if self.eat_ident("else") {
                els = if self.is_punct("{") { self.block() } else { alloc::vec![self.stmt()] };
            }
            return Stmt::If(cond, then, els);
        }
        if self.eat_ident("while") {
            self.expect_punct("(");
            let cond = self.expr();
            self.expect_punct(")");
            let body = if self.is_punct("{") { self.block() } else { alloc::vec![self.stmt()] };
            return Stmt::While(cond, body);
        }
        if self.eat_ident("for") {
            self.expect_punct("(");
            // for (var/let/const x in|of expr) / for (x in|of expr)
            let save = self.pos;
            let mut is_decl = false;
            if self.is_ident("var") || self.is_ident("let") || self.is_ident("const") { self.pos += 1; is_decl = true; }
            let vname = if matches!(self.peek(), Tok::Ident(_)) { self.ident_name() } else { String::new() };
            if !vname.is_empty() && (self.is_ident("in") || self.is_ident("of")) {
                let is_of = self.is_ident("of");
                self.pos += 1;
                let obj = self.expr();
                self.expect_punct(")");
                let body = if self.is_punct("{") { self.block() } else { alloc::vec![self.stmt()] };
                let _ = (is_decl, is_of);
                return Stmt::ForIn(vname, obj, body);
            }
            self.pos = save;
            let init = if self.is_punct(";") { Stmt::Block(Vec::new()) } else if self.is_ident("var") || self.is_ident("let") || self.is_ident("const") { self.stmt_no_semi() } else { Stmt::Expr(self.expr()) };
            self.eat_punct(";");
            let cond = if self.is_punct(";") { None } else { Some(self.expr()) };
            self.expect_punct(";");
            let inc = if self.is_punct(")") { None } else { Some(self.expr()) };
            self.expect_punct(")");
            let body = if self.is_punct("{") { self.block() } else { alloc::vec![self.stmt()] };
            return Stmt::For(Box::new(init), cond, inc, body);
        }
        if self.eat_ident("do") {
            let body = if self.is_punct("{") { self.block() } else { alloc::vec![self.stmt()] };
            self.eat_ident("while");
            self.expect_punct("(");
            let cond = self.expr();
            self.expect_punct(")");
            self.eat_punct(";");
            return Stmt::DoWhile(body, cond);
        }
        if self.eat_ident("switch") {
            self.expect_punct("(");
            let disc = self.expr();
            self.expect_punct(")");
            let mut cases: Vec<(Vec<Expr>, Vec<Stmt>)> = Vec::new();
            let mut default_body: Option<Vec<Stmt>> = None;
            if self.eat_punct("{") {
                while !self.is_punct("}") && *self.peek() != Tok::Eof {
                    if self.eat_ident("case") {
                        let val = self.expr();
                        self.eat_punct(":");
                        let mut body = Vec::new();
                        while !self.is_ident("case") && !self.is_ident("default") && !self.is_punct("}") && *self.peek() != Tok::Eof {
                            let before = self.pos;
                            body.push(self.stmt());
                            if self.pos == before { self.pos += 1; }
                        }
                        cases.push((alloc::vec![val], body));
                    } else if self.eat_ident("default") {
                        self.eat_punct(":");
                        let mut body = Vec::new();
                        while !self.is_ident("case") && !self.is_ident("default") && !self.is_punct("}") && *self.peek() != Tok::Eof {
                            let before = self.pos;
                            body.push(self.stmt());
                            if self.pos == before { self.pos += 1; }
                        }
                        default_body = Some(body);
                    } else { self.pos += 1; }
                }
                self.eat_punct("}");
            }
            return Stmt::Switch(disc, cases, default_body);
        }
        if self.eat_ident("try") {
            let body = self.block();
            let mut catch: Option<(String, Vec<Stmt>)> = None;
            if self.eat_ident("catch") {
                let mut name = String::new();
                if self.eat_punct("(") {
                    name = self.ident_name();
                    self.eat_punct(")");
                }
                let cbody = self.block();
                catch = Some((name, cbody));
            }
            let mut fin: Option<Vec<Stmt>> = None;
            if self.eat_ident("finally") { fin = Some(self.block()); }
            return Stmt::Try(body, catch, fin);
        }
        // Labeled statement: `name: stmt`
        if matches!(self.peek(), Tok::Ident(_)) && matches!(self.toks.get(self.pos + 1), Some(Tok::Punct(p)) if p == ":") {
            self.pos += 2;
            return self.stmt();
        }
        if self.eat_ident("return") {
            if self.is_punct(";") || self.is_punct("}") { self.eat_punct(";"); return Stmt::Return(None); }
            let e = self.expr();
            self.eat_punct(";");
            return Stmt::Return(Some(e));
        }
        if self.eat_ident("break") { self.eat_punct(";"); return Stmt::Break; }
        if self.eat_ident("continue") { self.eat_punct(";"); return Stmt::Continue; }
        if self.is_punct("{") { return Stmt::Block(self.block()); }
        let e = self.expr();
        self.eat_punct(";");
        Stmt::Expr(e)
    }
    fn var_decl(&mut self) -> Stmt {
        // One or more declarators: `const a = 1, b = 2, c;`
        let mut decls: Vec<Stmt> = Vec::new();
        loop {
            let name = self.ident_name();
            let init = if self.eat_punct("=") { Some(self.assign()) } else { None };
            decls.push(Stmt::Var(name, init));
            if !self.eat_punct(",") { break; }
        }
        if decls.len() == 1 { decls.pop().unwrap() } else { Stmt::Block(decls) }
    }
    fn stmt_no_semi(&mut self) -> Stmt {
        // var/let/const decl inside for-init (without consuming ';')
        self.pos += 1;
        self.var_decl()
    }
    fn params(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        self.expect_punct("(");
        while !self.is_punct(")") && *self.peek() != Tok::Eof {
            out.push(self.ident_name());
            if !self.eat_punct(",") { break; }
        }
        self.expect_punct(")");
        out
    }
    fn expr(&mut self) -> Expr { self.assign() }
    fn try_arrow(&mut self) -> Option<Expr> {
        // Lookahead for `ident =>` or `(params) =>` (optionally `async`).
        let save = self.pos;
        let mut is_async = false;
        if self.is_ident("async") {
            let p2 = self.pos + 1;
            let next_ok = matches!(self.toks.get(p2), Some(Tok::Punct(p)) if p == "(") || matches!(self.toks.get(p2), Some(Tok::Ident(_)));
            if next_ok { self.pos += 1; is_async = true; }
        }
        let mut params = Vec::new();
        if let Tok::Ident(n) = self.peek().clone() {
            self.pos += 1;
            if self.eat_punct("=>") {
                params.push(n);
            } else { self.pos = save; return None; }
        } else if self.is_punct("(") {
            self.pos += 1;
            while !self.is_punct(")") && *self.peek() != Tok::Eof {
                if let Tok::Ident(n) = self.peek().clone() { params.push(n); self.pos += 1; } else { break; }
                if !self.eat_punct(",") { break; }
            }
            if !self.eat_punct(")") || !self.eat_punct("=>") { self.pos = save; return None; }
        } else { return None; }
        let body = if self.is_punct("{") { self.block() } else { alloc::vec![Stmt::Return(Some(self.assign()))] };
        if is_async {
            // Encode async arrows as a call to the async wrapper: Func name marker.
            Some(Expr::AsyncFunc(params, body))
        } else {
            Some(Expr::Func(params, body))
        }
    }
    fn assign(&mut self) -> Expr {
        if let Some(f) = self.try_arrow() { return f; }
        let lhs = self.ternary();
        if let Tok::Punct(p) = self.peek().clone() {
            if ["=", "+=", "-=", "*=", "/="].contains(&p.as_str()) {
                self.pos += 1;
                let rhs = self.assign();
                return Expr::Assign(Box::new(lhs), p, Box::new(rhs));
            }
        }
        lhs
    }
    fn ternary(&mut self) -> Expr {
        let c = self.or();
        if self.eat_punct("?") {
            let a = self.assign();
            self.expect_punct(":");
            let b = self.assign();
            return Expr::Ternary(Box::new(c), Box::new(a), Box::new(b));
        }
        c
    }
    fn or(&mut self) -> Expr {
        let mut l = self.and();
        while self.is_punct("||") || self.is_punct("??") { let op = if let Tok::Punct(p) = self.next() { p } else { String::new() }; let r = self.and(); l = Expr::Binary(op, Box::new(l), Box::new(r)); }
        l
    }
    fn and(&mut self) -> Expr {
        let mut l = self.equality();
        while self.is_punct("&&") { self.pos += 1; let r = self.equality(); l = Expr::Binary(String::from("&&"), Box::new(l), Box::new(r)); }
        l
    }
    fn equality(&mut self) -> Expr {
        let mut l = self.comparison();
        loop {
            let op = match self.peek() { Tok::Punct(p) if ["==", "!=", "===", "!=="].contains(&p.as_str()) => p.clone(), _ => break };
            self.pos += 1;
            let r = self.comparison();
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
        l
    }
    fn comparison(&mut self) -> Expr {
        let mut l = self.additive();
        loop {
            let op = match self.peek() { Tok::Punct(p) if ["<", ">", "<=", ">="].contains(&p.as_str()) => p.clone(), _ => break };
            self.pos += 1;
            let r = self.additive();
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
        l
    }
    fn additive(&mut self) -> Expr {
        let mut l = self.multiplicative();
        loop {
            let op = match self.peek() { Tok::Punct(p) if p == "+" || p == "-" => p.clone(), _ => break };
            self.pos += 1;
            let r = self.multiplicative();
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
        l
    }
    fn multiplicative(&mut self) -> Expr {
        let mut l = self.unary();
        loop {
            let op = match self.peek() { Tok::Punct(p) if ["*", "/", "%"].contains(&p.as_str()) => p.clone(), _ => break };
            self.pos += 1;
            let r = self.unary();
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
        l
    }
    fn unary(&mut self) -> Expr {
        if let Tok::Punct(p) = self.peek().clone() {
            if ["!", "-", "+", "++", "--"].contains(&p.as_str()) {
                self.pos += 1;
                let e = self.unary();
                return Expr::Unary(p, Box::new(e));
            }
        }
        if self.eat_ident("typeof") { let e = self.unary(); return Expr::Unary(String::from("typeof"), Box::new(e)); }
        if self.eat_ident("void") { let e = self.unary(); return Expr::Unary(String::from("void"), Box::new(e)); }
        if self.eat_ident("await") { let e = self.unary(); return Expr::Unary(String::from("await"), Box::new(e)); }
        if self.eat_ident("new") {
            let e = self.postfix();
            return match e {
                Expr::Call(callee, args) => Expr::New(callee, args),
                other => Expr::New(Box::new(other), Vec::new()),
            };
        }
        self.postfix()
    }
    fn postfix(&mut self) -> Expr {
        let mut e = self.primary();
        loop {
            if self.eat_punct(".") {
                let name = self.ident_name();
                e = Expr::Member(Box::new(e), name);
            } else if self.eat_punct("[") {
                let idx = self.expr();
                self.expect_punct("]");
                e = Expr::Index(Box::new(e), Box::new(idx));
            } else if self.eat_punct("(") {
                let mut args = Vec::new();
                while !self.is_punct(")") && *self.peek() != Tok::Eof {
                    args.push(self.assign());
                    if !self.eat_punct(",") { break; }
                }
                self.expect_punct(")");
                e = Expr::Call(Box::new(e), args);
            } else if self.is_punct("++") || self.is_punct("--") {
                let op = if let Tok::Punct(p) = self.next() { p } else { String::new() };
                e = Expr::Postfix(op, Box::new(e));
            } else { break; }
        }
        e
    }
    fn primary(&mut self) -> Expr {
        match self.next() {
            Tok::Num(n) => Expr::Num(n),
            Tok::Str(s) => Expr::Str(s),
            Tok::Regex(p, f) => Expr::Regex(p, f),
            Tok::Ident(s) => match s.as_str() {
                "true" => Expr::Bool(true),
                "false" => Expr::Bool(false),
                "null" => Expr::Null,
                "undefined" => Expr::Undefined,
                "this" => Expr::This,
                "function" => {
                    let mut name = String::new();
                    if let Tok::Ident(n) = self.peek().clone() { name = n; self.pos += 1; }
                    let params = self.params();
                    let body = self.block();
                    let _ = name;
                    Expr::Func(params, body)
                }
                _ => Expr::Ident(s),
            },
            Tok::Punct(p) if p == "(" => { let e = self.expr(); self.expect_punct(")"); e }
            Tok::Punct(p) if p == "[" => {
                let mut items = Vec::new();
                while !self.is_punct("]") && *self.peek() != Tok::Eof {
                    if self.is_punct(",") { self.pos += 1; items.push(Expr::Undefined); continue; }
                    items.push(self.assign());
                    if !self.eat_punct(",") { break; }
                }
                self.expect_punct("]");
                Expr::Array(items)
            }
            Tok::Punct(p) if p == "{" => {
                let mut items = Vec::new();
                while !self.is_punct("}") && *self.peek() != Tok::Eof {
                    let k = match self.next() { Tok::Ident(s) => s, Tok::Str(s) => s, Tok::Num(n) => format!("{}", n), _ => break };
                    let v = if self.eat_punct(":") { self.assign() } else { Expr::Ident(k.clone()) };
                    items.push((k, v));
                    if !self.eat_punct(",") { break; }
                }
                self.expect_punct("}");
                Expr::Object(items)
            }
            _ => Expr::Undefined,
        }
    }
}

// ---------------------------------------------------------------------------
// Interpreter
// ---------------------------------------------------------------------------

enum Flow { Normal(JsVal), Return(JsVal), Break, Continue }

pub struct JsState {
    pub dom: Dom,
    pub env: Env,
    pub window_obj: JsVal,
    pub doc_obj: JsVal,
    pub timers: Vec<(f64, JsVal)>,
    pub now: f64,
    /// ES module export tables keyed by asset path (object values).
    pub modules: BTreeMap<String, JsVal>,
    /// Last value passed to a Promise executor's resolve callback.
    pub last_resolved: Option<JsVal>,
}

fn node_val(id: usize) -> JsVal {
    obj(ObjKind::Node { kind: NodeKind::Element, tag: String::new(), attrs: BTreeMap::new(), children: Vec::new(), parent: usize::MAX, text: String::from(format!("\u{1}node{}", id)) })
}

fn node_id_of(v: &JsVal) -> Option<usize> {
    if let JsVal::Obj(o) = v {
        if let ObjKind::Node { tag, text, .. } = &o.borrow().kind {
            if tag == "\u{1}ref" {
                if let Some(rest) = text.strip_prefix("\u{1}node") { return rest.parse::<usize>().ok(); }
            }
        }
    }
    None
}

fn is_ref(v: &JsVal) -> bool {
    if let JsVal::Obj(o) = v {
        if let ObjKind::Node { tag, .. } = &o.borrow().kind { return tag == "\u{1}ref"; }
    }
    false
}

pub struct Interp<'a, 'h> {
    pub vm: &'a mut Vm<'h>,
    pub state: &'a mut JsState,
    pub depth: usize,
    pub steps: u64,
}

impl<'a, 'h> Interp<'a, 'h> {
    fn wrap_node(&self, id: usize) -> JsVal {
        obj(ObjKind::Node { kind: NodeKind::Element, tag: String::from("\u{1}ref"), attrs: BTreeMap::new(), children: Vec::new(), parent: usize::MAX, text: format!("\u{1}node{}", id) })
    }
    fn run_program(&mut self, stmts: &[Stmt]) -> Result<JsVal, VmError> {
        let mut last = JsVal::Undefined;
        let top = self.depth == 0;
        let mut idx = 0usize;
        for s in stmts {
            match self.exec(s)? {
                Flow::Normal(v) => last = v,
                // A top-level return/break (mis-parsed constructs in large
                // bundles) must not abort the rest of the module: exports at
                // the end of the file still have to run.
                Flow::Return(v) => {
                    if top { last = v; }
                    else { return Ok(v); }
                }
                Flow::Break | Flow::Continue => { if !top { break; } }
            }
            idx += 1;
        }
        Ok(last)
    }
    fn exec(&mut self, s: &Stmt) -> Result<Flow, VmError> {
        if self.steps > 8_000_000 { return Ok(Flow::Normal(JsVal::Undefined)); }
        match s {
            Stmt::Var(name, init) => {
                let v = match init { Some(e) => self.eval(e)?, None => JsVal::Undefined };
                self.state.env.declare(name, v);
                Ok(Flow::Normal(JsVal::Undefined))
            }
            Stmt::FuncDecl(name, params, body) => {
                let (plain, is_async) = if let Some(rest) = name.strip_prefix("\u{1}async\u{1}") { (String::from(rest), true) } else { (name.clone(), false) };
                let f = JsVal::Func(Rc::new(Func { name: plain.clone(), params: params.clone(), body: body.clone(), env: self.state.env.clone(), is_async }));
                self.state.env.declare(&plain, f);
                Ok(Flow::Normal(JsVal::Undefined))
            }
            Stmt::ClassDecl(name, sup, members) => {
                // Represent a class as a plain object: `__class` marker plus
                // methods (and a constructor) as function values. `new C()`
                // creates a plain object with those methods and runs the
                // constructor with `this` bound to it.
                let mut m = BTreeMap::new();
                m.insert(String::from("__class"), JsVal::Bool(true));
                if let Some(s) = sup { m.insert(String::from("__super"), JsVal::Str(s.clone())); }
                for mem in members {
                    match mem {
                        ClassMember::Method(mn, params, body, _is_static) => {
                            let f = JsVal::Func(Rc::new(Func { name: mn.clone(), params: params.clone(), body: body.clone(), env: self.state.env.clone(), is_async: false }));
                            m.insert(mn.clone(), f);
                        }
                        ClassMember::Field(fn_, init, _is_static) => {
                            if let Some(e) = init { let v = self.eval(e)?; m.insert(fn_.clone(), v); } else { m.insert(fn_.clone(), JsVal::Undefined); }
                        }
                    }
                }
                let cv = obj(ObjKind::Plain(m));
                if !name.is_empty() { self.state.env.declare(name, cv.clone()); }
                Ok(Flow::Normal(cv))
            }
            Stmt::Expr(e) => Ok(Flow::Normal(self.eval(e)?)),
            Stmt::If(c, t, e) => {
                if self.eval(c)?.truthy() { self.run_block(t) } else { self.run_block(e) }
            }
            Stmt::While(c, body) => {
                let mut iters = 0;
                while self.eval(c)?.truthy() {
                    iters += 1; if iters > 5_000 { break; }
                    match self.run_block(body)? {
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Break => break,
                        _ => {}
                    }
                }
                Ok(Flow::Normal(JsVal::Undefined))
            }
            Stmt::For(init, cond, inc, body) => {
                self.exec(init)?;
                let mut iters = 0;
                loop {
                    iters += 1; if iters > 5_000 { break; }
                    if let Some(c) = cond { if !self.eval(c)?.truthy() { break; } }
                    match self.run_block(body)? {
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Break => break,
                        _ => {}
                    }
                    if let Some(i) = inc { self.eval(i)?; }
                }
                Ok(Flow::Normal(JsVal::Undefined))
            }
            Stmt::ForIn(vname, obj_expr, body) => {
                let ov = self.eval(obj_expr)?;
                let mut keys: Vec<JsVal> = Vec::new();
                match &ov {
                    JsVal::Obj(o) => match &o.borrow().kind {
                        ObjKind::Array(a) => { for i in 0..a.len() { keys.push(JsVal::Num(i as f64)); } }
                        ObjKind::Plain(m) => { for k in m.keys() { keys.push(JsVal::Str(k.clone())); } }
                        ObjKind::Node { kind, tag, attrs, .. } => {
                            let _ = tag;
                            if *kind == NodeKind::Element { for k in attrs.keys() { keys.push(JsVal::Str(k.clone())); } }
                        }
                        _ => {}
                    },
                    JsVal::Str(s) => { for (i, _) in s.chars().enumerate() { keys.push(JsVal::Num(i as f64)); } }
                    _ => {}
                }
                let mut iters = 0;
                for k in keys {
                    iters += 1; if iters > 5_000 { break; }
                    self.state.env.set(vname, k);
                    match self.run_block(body)? {
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Break => break,
                        _ => {}
                    }
                }
                Ok(Flow::Normal(JsVal::Undefined))
            }
            Stmt::DoWhile(body, cond) => {
                let mut iters = 0;
                loop {
                    iters += 1; if iters > 5_000 { break; }
                    match self.run_block(body)? {
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Break => break,
                        _ => {}
                    }
                    if !self.eval(cond)?.truthy() { break; }
                }
                Ok(Flow::Normal(JsVal::Undefined))
            }
            Stmt::Switch(disc, cases, default_body) => {
                let d = self.eval(disc)?;
                let mut matched: Option<usize> = None;
                for (i, (vals, _)) in cases.iter().enumerate() {
                    for ve in vals {
                        let v = self.eval(ve)?;
                        if self.binop("===", d.clone(), v)?.truthy() { matched = Some(i); break; }
                    }
                    if matched.is_some() { break; }
                }
                // Fall-through semantics: execute from the matched case onward.
                if let Some(mi) = matched {
                    for i in mi..cases.len() {
                        match self.run_block(&cases[i].1)? {
                            Flow::Return(v) => return Ok(Flow::Return(v)),
                            Flow::Break => return Ok(Flow::Normal(JsVal::Undefined)),
                            _ => {}
                        }
                    }
                    if let Some(db) = default_body {
                        match self.run_block(db)? {
                            Flow::Return(v) => return Ok(Flow::Return(v)),
                            _ => {}
                        }
                    }
                } else if let Some(db) = default_body {
                    match self.run_block(db)? {
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
                Ok(Flow::Normal(JsVal::Undefined))
            }
            Stmt::Try(body, catch, fin) => {
                let r = self.run_block(body);
                let out = match r {
                    Ok(f) => match f {
                        Flow::Normal(_) | Flow::Return(_) => Ok(f),
                        Flow::Break | Flow::Continue => Ok(f),
                    },
                    Err(e) => {
                        if let Some((cname, cbody)) = catch {
                            // Bind the thrown value (or a generic error object).
                            let ev = match &e {
                                VmError::Throw(r) => JsVal::Str(format!("Error(ref {})", r)),
                                VmError::Fatal(m) => JsVal::Str(m.clone()),
                            };
                            let saved = self.state.env.clone();
                            let env = saved.child();
                            if !cname.is_empty() { env.declare(cname, ev); }
                            self.state.env = env;
                            let rr = self.run_block(cbody);
                            self.state.env = saved;
                            rr
                        } else {
                            Err(e)
                        }
                    }
                };
                if let Some(f) = fin {
                    let fr = self.run_block(f)?;
                    if let Flow::Return(v) = fr { return Ok(Flow::Return(v)); }
                }
                out
            }
            Stmt::Return(e) => {
                let v = match e { Some(x) => self.eval(x)?, None => JsVal::Undefined };
                Ok(Flow::Return(v))
            }
            Stmt::Block(b) => self.run_block(b),
            Stmt::Break => Ok(Flow::Break),
            Stmt::Continue => Ok(Flow::Continue),
        }
    }
    fn run_block(&mut self, b: &[Stmt]) -> Result<Flow, VmError> {
        let mut last = JsVal::Undefined;
        for s in b {
            match self.exec(s)? {
                Flow::Normal(v) => last = v,
                other => return Ok(other),
            }
        }
        Ok(Flow::Normal(last))
    }
    fn eval(&mut self, e: &Expr) -> Result<JsVal, VmError> {
        self.steps += 1;
        if self.steps > 8_000_000 { return Ok(JsVal::Undefined); }
        match e {
            Expr::Num(n) => Ok(JsVal::Num(*n)),
            Expr::Str(s) => Ok(JsVal::Str(s.clone())),
            Expr::Bool(b) => Ok(JsVal::Bool(*b)),
            Expr::Null => Ok(JsVal::Null),
            Expr::Undefined => Ok(JsVal::Undefined),
            Expr::This => Ok(self.state.env.get("this").unwrap_or_else(|| self.state.window_obj.clone())),
            Expr::Ident(name) => Ok(self.state.env.get(name).unwrap_or(JsVal::Undefined)),
            Expr::Regex(p, f) => Ok(obj(ObjKind::Plain({
                let mut m = BTreeMap::new();
                m.insert(String::from("__regex"), JsVal::Bool(true));
                m.insert(String::from("source"), JsVal::Str(p.clone()));
                m.insert(String::from("flags"), JsVal::Str(f.clone()));
                m
            }))),
            Expr::Array(items) => {
                let mut a = Vec::new();
                for i in items { a.push(self.eval(i)?); }
                Ok(obj(ObjKind::Array(a)))
            }
            Expr::Object(items) => {
                let mut m = BTreeMap::new();
                for (k, v) in items { let vv = self.eval(v)?; m.insert(k.clone(), vv); }
                Ok(obj(ObjKind::Plain(m)))
            }
            Expr::Func(params, body) => Ok(JsVal::Func(Rc::new(Func { name: String::from("anonymous"), params: params.clone(), body: body.clone(), env: self.state.env.clone(), is_async: false }))),
            Expr::AsyncFunc(params, body) => Ok(JsVal::Func(Rc::new(Func { name: String::from("anonymous"), params: params.clone(), body: body.clone(), env: self.state.env.clone(), is_async: true }))),
            Expr::Member(base, name) => {
                let b = self.eval(base)?;
                self.get_prop(&b, name)
            }
            Expr::Index(base, idx) => {
                let b = self.eval(base)?;
                let i = self.eval(idx)?;
                match &b {
                    JsVal::Obj(o) => {
                        if let ObjKind::Array(a) = &o.borrow().kind {
                            let n = i.to_num();
                            if n >= 0.0 && (n as usize) < a.len() { return Ok(a[n as usize].clone()); }
                            return Ok(JsVal::Undefined);
                        }
                    }
                    _ => {}
                }
                self.get_prop(&b, &i.to_str())
            }
            Expr::Assign(lhs, op, rhs) => {
                let r = self.eval(rhs)?;
                let v = if op == "=" { r } else {
                    let cur = self.eval(lhs)?;
                    let bop = &op[..1];
                    self.binop(bop, cur, r)?
                };
                self.assign_to(lhs, v.clone())?;
                Ok(v)
            }
            Expr::Postfix(op, lhs) => {
                let cur = self.eval(lhs)?;
                let n = cur.to_num();
                let nv = if op == "++" { n + 1.0 } else { n - 1.0 };
                self.assign_to(lhs, JsVal::Num(nv))?;
                Ok(JsVal::Num(n))
            }
            Expr::Unary(op, inner) => {
                match op.as_str() {
                    "!" => Ok(JsVal::Bool(!self.eval(inner)?.truthy())),
                    "-" => Ok(JsVal::Num(-self.eval(inner)?.to_num())),
                    "+" => Ok(JsVal::Num(self.eval(inner)?.to_num())),
                    "typeof" => {
                        let v = self.eval(inner)?;
                        let t = match v { JsVal::Undefined => "undefined", JsVal::Null => "object", JsVal::Bool(_) => "boolean", JsVal::Num(_) => "number", JsVal::Str(_) => "string", JsVal::Func(_) => "function", JsVal::Obj(_) => "object" };
                        Ok(JsVal::Str(String::from(t)))
                    }
                    "void" => { self.eval(inner)?; Ok(JsVal::Undefined) }
                    "await" => {
                        let v = self.eval(inner)?;
                        Ok(is_promise(&v).unwrap_or(v))
                    }
                    "++" | "--" => {
                        let cur = self.eval(inner)?.to_num();
                        let nv = if op == "++" { cur + 1.0 } else { cur - 1.0 };
                        self.assign_to(inner, JsVal::Num(nv))?;
                        Ok(JsVal::Num(nv))
                    }
                    _ => Ok(JsVal::Undefined),
                }
            }
            Expr::Binary(op, l, r) => {
                if op == "&&" { let lv = self.eval(l)?; return if lv.truthy() { self.eval(r) } else { Ok(lv) }; }
                if op == "||" { let lv = self.eval(l)?; return if lv.truthy() { Ok(lv) } else { self.eval(r) }; }
                if op == "??" { let lv = self.eval(l)?; return if lv.is_nullish() { self.eval(r) } else { Ok(lv) }; }
                let lv = self.eval(l)?; let rv = self.eval(r)?;
                self.binop(op, lv, rv)
            }
            Expr::Ternary(c, a, b) => {
                if self.eval(c)?.truthy() { self.eval(a) } else { self.eval(b) }
            }
            Expr::Call(callee, args) => self.eval_call(callee, args),
            Expr::New(callee, args) => {
                // Support `new Date(...)`, `new Error(msg)`, `new CustomEvent(name, opts)`, etc.
                let cname = match &**callee { Expr::Ident(n) => n.clone(), Expr::Member(_, n) => n.clone(), _ => String::new() };
                let mut vals = Vec::new();
                for a in args { vals.push(self.eval(a)?); }
                match cname.as_str() {
                    "Date" => Ok(JsVal::Num(self.state.now)),
                    "Error" | "TypeError" | "RangeError" => {
                        let msg = vals.get(0).map(|v| v.to_str()).unwrap_or_default();
                        Ok(obj(ObjKind::Plain({
                            let mut m = BTreeMap::new(); m.insert(String::from("message"), JsVal::Str(msg.clone())); m.insert(String::from("name"), JsVal::Str(cname.clone())); m
                        })))
                    }
                    "CustomEvent" | "Event" => {
                        let ty = vals.get(0).map(|v| v.to_str()).unwrap_or_default();
                        let mut m = BTreeMap::new();
                        m.insert(String::from("type"), JsVal::Str(ty));
                        m.insert(String::from("detail"), vals.get(1).cloned().unwrap_or(JsVal::Undefined));
                        m.insert(String::from("\u{1}event"), JsVal::Bool(true));
                        Ok(obj(ObjKind::Plain(m)))
                    }
                    "Array" => Ok(obj(ObjKind::Array(Vec::new()))),
                    _ => {
                        // User-defined class: `new C(args)`.
                        let ctor_val = match &**callee { Expr::Ident(n) => self.state.env.get(n), Expr::Member(b, m) => { let bv = self.eval(b)?; self.get_prop(&bv, m).ok() }, _ => None };
                        if let Some(JsVal::Obj(co)) = ctor_val {
                            let methods = if let ObjKind::Plain(pm) = &co.borrow().kind { pm.clone() } else { BTreeMap::new() };
                            if matches!(methods.get("__class"), Some(JsVal::Bool(true))) {
                                let inst = obj(ObjKind::Plain(BTreeMap::new()));
                                if let JsVal::Obj(io) = &inst {
                                    if let ObjKind::Plain(ref mut im) = io.borrow_mut().kind {
                                        for (k, v) in &methods {
                                            if k != "__class" && k != "__super" && k != "constructor" { im.insert(k.clone(), v.clone()); }
                                        }
                                        im.insert(String::from("__class"), JsVal::Bool(true));
                                        if let Some(sv) = methods.get("__super") { im.insert(String::from("__super"), sv.clone()); }
                                    }
                                }
                                if let Some(ctor) = methods.get("constructor").cloned() {
                                    let _ = self.invoke(ctor, Some(inst.clone()), String::from("constructor"), vals);
                                }
                                return Ok(inst);
                            }
                        }
                        return Ok(obj(ObjKind::Plain(BTreeMap::new())));
                    }
                    "Promise" => {
                        let ex = vals.get(0).cloned().unwrap_or(JsVal::Undefined);
                        self.state.last_resolved = None;
                        let resolve = JsVal::Func(Rc::new(Func { name: String::from("__promise_resolve"), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false }));
                        let reject = resolve.clone();
                        let _ = self.invoke(ex, None, String::new(), alloc::vec![resolve, reject]);
                        let v = self.state.last_resolved.take().unwrap_or(JsVal::Undefined);
                        Ok(promise_val(v))
                    }
                }
            }
        }
    }
    fn binop(&mut self, op: &str, l: JsVal, r: JsVal) -> Result<JsVal, VmError> {
        match op {
            "+" => {
                if matches!(l, JsVal::Str(_)) || matches!(r, JsVal::Str(_)) { Ok(JsVal::Str(format!("{}{}", l.to_str(), r.to_str()))) }
                else { Ok(JsVal::Num(l.to_num() + r.to_num())) }
            }
            "-" => Ok(JsVal::Num(l.to_num() - r.to_num())),
            "*" => Ok(JsVal::Num(l.to_num() * r.to_num())),
            "/" => Ok(JsVal::Num(l.to_num() / r.to_num())),
            "%" => Ok(JsVal::Num(l.to_num() % r.to_num())),
            "==" | "===" => {
                let eq = match (&l, &r) {
                    (JsVal::Str(a), JsVal::Str(b)) => a == b,
                    (JsVal::Num(a), JsVal::Num(b)) => a == b,
                    (JsVal::Bool(a), JsVal::Bool(b)) => a == b,
                    (JsVal::Null, JsVal::Null) | (JsVal::Undefined, JsVal::Undefined) => true,
                    (JsVal::Null, JsVal::Undefined) | (JsVal::Undefined, JsVal::Null) => op == "==",
                    _ => {
                        if matches!(l, JsVal::Obj(_)) || matches!(r, JsVal::Obj(_)) { same_ref(&l, &r) } else { l.to_num() == r.to_num() && !l.to_num().is_nan() }
                    }
                };
                Ok(JsVal::Bool(eq))
            }
            "!=" | "!==" => {
                let eq = match (&l, &r) {
                    (JsVal::Str(a), JsVal::Str(b)) => a == b,
                    (JsVal::Num(a), JsVal::Num(b)) => a == b,
                    (JsVal::Bool(a), JsVal::Bool(b)) => a == b,
                    (JsVal::Null, JsVal::Null) | (JsVal::Undefined, JsVal::Undefined) => true,
                    _ => same_ref(&l, &r) || (l.to_num() == r.to_num() && !l.to_num().is_nan()),
                };
                Ok(JsVal::Bool(!eq))
            }
            "<" => Ok(JsVal::Bool(if matches!(l, JsVal::Str(_)) && matches!(r, JsVal::Str(_)) { l.to_str() < r.to_str() } else { l.to_num() < r.to_num() })),
            ">" => Ok(JsVal::Bool(if matches!(l, JsVal::Str(_)) && matches!(r, JsVal::Str(_)) { l.to_str() > r.to_str() } else { l.to_num() > r.to_num() })),
            "<=" => Ok(JsVal::Bool(l.to_num() <= r.to_num())),
            ">=" => Ok(JsVal::Bool(l.to_num() >= r.to_num())),
            _ => Ok(JsVal::Undefined),
        }
    }
    fn assign_to(&mut self, lhs: &Expr, v: JsVal) -> Result<(), VmError> {
        match lhs {
            Expr::Ident(name) => { self.state.env.set(name, v); Ok(()) }
            Expr::Member(base, name) => {
                let b = self.eval(base)?;
                self.set_prop(&b, name, v)
            }
            Expr::Index(base, idx) => {
                let b = self.eval(base)?;
                let i = self.eval(idx)?;
                if let JsVal::Obj(o) = &b {
                    if let ObjKind::Array(ref mut a) = o.borrow_mut().kind {
                        let n = i.to_num() as usize;
                        if n < a.len() { a[n] = v; } else { while a.len() <= n { a.push(JsVal::Undefined); } a[n] = v; }
                        return Ok(());
                    }
                }
                self.set_prop(&b, &i.to_str(), v)
            }
            _ => Ok(()),
        }
    }
    fn eval_call(&mut self, callee: &Expr, args: &[Expr]) -> Result<JsVal, VmError> {
        // Method calls need the receiver for `this`.
        let mut recv: Option<JsVal> = None;
        let mut name = String::new();
        let func: JsVal;
        match callee {
            Expr::Member(base, m) => {
                let b = self.eval(base)?;
                name = m.clone();
                recv = Some(b.clone());
                func = self.get_prop(&b, m)?;
            }
            Expr::Ident(n) => {
                name = n.clone();
                func = self.state.env.get(n).unwrap_or(JsVal::Undefined);
                if n == "super" {
                    // Call the parent class constructor with the current `this`.
                    if let Some(JsVal::Obj(inst)) = self.state.env.get("this") {
                        let sup_name = if let ObjKind::Plain(m) = &inst.borrow().kind {
                            match m.get("__super") { Some(JsVal::Str(s)) => Some(s.clone()), _ => None }
                        } else { None };
                        let sup_name = sup_name.or_else(|| self.state.env.get("__current_class_super").and_then(|v| match v { JsVal::Str(s) => Some(s), _ => None }));
                        if let Some(sn) = sup_name {
                            if let Some(JsVal::Obj(co)) = self.state.env.get(&sn) {
                                let ctor = if let ObjKind::Plain(m) = &co.borrow().kind { m.get("constructor").cloned() } else { None };
                                let mut vals = Vec::new();
                                for a in args { vals.push(self.eval(a)?); }
                                if let Some(c) = ctor {
                                    return self.invoke(c, Some(JsVal::Obj(inst.clone())), String::from("constructor"), vals);
                                }
                            }
                        }
                    }
                    return Ok(JsVal::Undefined);
                }
            }
            other => { func = self.eval(other)?; }
        }
        let mut vals = Vec::new();
        for a in args { vals.push(self.eval(a)?); }
        self.invoke(func, recv, name, vals)
    }
    fn invoke(&mut self, func: JsVal, recv: Option<JsVal>, name: String, args: Vec<JsVal>) -> Result<JsVal, VmError> {
        match func {
            JsVal::Func(f) => {
                if self.depth > 64 { return Ok(JsVal::Undefined); }
                if f.name == "__promise_then" {
                    // args[0] = onFulfilled callback
                    let val = recv.and_then(|r| is_promise(&r)).unwrap_or(JsVal::Undefined);
                    let cb = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                    let r = self.invoke(cb, None, String::new(), alloc::vec![val])?;
                    return Ok(promise_val(r));
                }
                if f.name == "__promise_resolve" {
                    self.state.last_resolved = Some(args.get(0).cloned().unwrap_or(JsVal::Undefined));
                    return Ok(JsVal::Undefined);
                }
                if matches!(f.name.as_str(), "__export" | "__mod" | "__modns") {
                    let helper = obj(ObjKind::Native(String::from("modhelper")));
                    return self.invoke(helper, None, f.name.clone(), args);
                }
                let env = f.env.child();
                if let Some(r) = &recv { env.declare("this", r.clone()); } else { env.declare("this", self.state.window_obj.clone()); }
                for (i, p) in f.params.iter().enumerate() { env.declare(p, args.get(i).cloned().unwrap_or(JsVal::Undefined)); }
                env.declare("arguments", obj(ObjKind::Array(args.clone())));
                let prev = self.state.env.clone();
                self.state.env = env;
                self.depth += 1;
                let r = self.run_program(&f.body);
                self.depth -= 1;
                self.state.env = prev;
                let out = match r { Ok(v) => v, Err(e) => return Err(e) };
                if f.is_async { Ok(promise_val(out)) } else { Ok(out) }
            }
            JsVal::Obj(o) => {
                // native/host object: method dispatch by name
                let kind_tag = match &o.borrow().kind {
                    ObjKind::Native(n) => n.clone(),
                    ObjKind::Bridge(v) => format!("\u{1}bridge:{}", v.as_ref()),
                    _ => String::new(),
                };
                if kind_tag == "console" {
                    if name == "log" || name == "info" || name == "warn" || name == "error" || name == "debug" {
                        let mut parts = Vec::new();
                        for a in &args { parts.push(a.to_str()); }
                        let msg = parts.join(" ");
                        self.vm.host.log("WebView", &msg);
                    }
                    return Ok(JsVal::Undefined);
                }
                if kind_tag == "JSON" {
                    match name.as_str() {
                        "stringify" => {
                            let v = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                            return Ok(JsVal::Str(crate::jsbridge::to_json(&jval_of(&v))));
                        }
                        "parse" => {
                            let s = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                            return Ok(match crate::jsbridge::parse_json(&s) { Some(j) => val_of(&j), None => JsVal::Undefined });
                        }
                        _ => return Ok(JsVal::Undefined),
                    }
                }
                if kind_tag == "modhelper" {
                    match name.as_str() {
                        "__export" => {
                            let path = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                            let key = args.get(1).map(|v| v.to_str()).unwrap_or_default();
                            let val = args.get(2).cloned().unwrap_or(JsVal::Undefined);
                            let m = self.state.modules.entry(path).or_insert_with(|| obj(ObjKind::Plain(BTreeMap::new())));
                            if let JsVal::Obj(o) = m { if let ObjKind::Plain(ref mut pm) = o.borrow_mut().kind { pm.insert(key, val); } }
                            return Ok(JsVal::Undefined);
                        }
                        "__mod" => {
                            let path = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                            let key = args.get(1).map(|v| v.to_str()).unwrap_or_default();
                            if let Some(m) = self.state.modules.get(&path).cloned() {
                                return self.get_prop(&m, &key);
                            }
                            return Ok(JsVal::Undefined);
                        }
                        "__modns" => {
                            let path = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                            return Ok(self.state.modules.get(&path).cloned().unwrap_or(JsVal::Undefined));
                        }
                        _ => return Ok(JsVal::Undefined),
                    }
                }
                if kind_tag == "Promise" {
                    match name.as_str() {
                        "resolve" => {
                            let v = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                            return Ok(if is_promise(&v).is_some() { v } else { promise_val(v) });
                        }
                        "reject" => {
                            let v = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                            return Ok(promise_val(v));
                        }
                        "all" | "race" | "allSettled" | "any" => {
                            let list = match args.get(0) {
                                Some(JsVal::Obj(o)) => match &o.borrow().kind {
                                    ObjKind::Array(a) => a.clone(),
                                    _ => Vec::new(),
                                },
                                _ => Vec::new(),
                            };
                            if name == "race" {
                                return Ok(promise_val(list.get(0).cloned().map(|v| is_promise(&v).unwrap_or(v)).unwrap_or(JsVal::Undefined)));
                            }
                            let mut out = Vec::new();
                            for v in list { out.push(is_promise(&v).unwrap_or(v)); }
                            return Ok(promise_val(obj(ObjKind::Array(out))));
                        }
                        _ => return Ok(JsVal::Undefined),
                    }
                }
                if kind_tag == "Math" {
                    let n = args.get(0).map(|v| v.to_num()).unwrap_or(0.0);
                    let r = match name.as_str() {
                        "floor" => crate::mathutil::floor(n), "ceil" => crate::mathutil::ceil(n), "round" => crate::mathutil::floor(n + 0.5), "abs" => if n < 0.0 { -n } else { n },
                        "max" => args.iter().map(|v| v.to_num()).fold(f64::NEG_INFINITY, f64::max),
                        "min" => args.iter().map(|v| v.to_num()).fold(f64::INFINITY, f64::min),
                        "sqrt" => crate::mathutil::sqrt(n), "pow" => crate::mathutil::pow(n, args.get(1).map(|v| v.to_num()).unwrap_or(1.0)),
                        "random" => 0.5,
                        _ => n,
                    };
                    return Ok(JsVal::Num(r));
                }
                if let Some(rest) = kind_tag.strip_prefix("\u{1}bridge:") {
                    // Call a Java method on the registered interface object.
                    let json_args = {
                        let mut out = String::from("[");
                        for (i, a) in args.iter().enumerate() { if i > 0 { out.push(','); } out.push_str(&crate::jsbridge::to_json(&jval_of(a))); }
                        out.push(']');
                        out
                    };
                    let fake = Val::Ref(rest.parse::<u32>().unwrap_or(0));
                    return crate::jsbridge::call_bridge(self.vm, fake, &name, &json_args).map(|s| {
                        match crate::jsbridge::parse_json(&s) { Some(j) => val_of(&j), None => JsVal::Undefined }
                    });
                }
                if let Some(id) = node_id_of(&JsVal::Obj(o.clone())) {
                    return self.node_method(id, &name, &args);
                }
                // Plain object with a function property.
                if let ObjKind::Plain(m) = &o.borrow().kind {
                    if let Some(JsVal::Func(f)) = m.get(&name).cloned() {
                        let env = f.env.child();
                        for (i, p) in f.params.iter().enumerate() { env.declare(p, args.get(i).cloned().unwrap_or(JsVal::Undefined)); }
                        let prev = self.state.env.clone();
                        self.state.env = env;
                        let r = self.run_program(&f.body);
                        self.state.env = prev;
                        return r;
                    }
                }
                Ok(JsVal::Undefined)
            }
            _ => Ok(JsVal::Undefined),
        }
    }
    fn get_prop(&mut self, base: &JsVal, name: &str) -> Result<JsVal, VmError> {
        match base {
            JsVal::Str(s) => {
                match name {
                    "length" => Ok(JsVal::Num(s.chars().count() as f64)),
                    _ => Ok(JsVal::Undefined),
                }
            }
            JsVal::Obj(o) => {
                if let Some(id) = node_id_of(base) {
                    if name == "style" { return Ok(self.style_obj(id)); }
                    if name == "classList" { return Ok(self.classlist_obj(id)); }
                    if name == "dataset" { return Ok(self.dataset_obj(id)); }
                    if name == "children" {
                        let kids = self.child_elems(id);
                        return Ok(obj(ObjKind::Array(kids.into_iter().map(|k| self.wrap_node(k)).collect())));
                    }
                    if name == "childNodes" {
                        let kids = self.child_all(id);
                        return Ok(obj(ObjKind::Array(kids.into_iter().map(|k| self.wrap_node(k)).collect())));
                    }
                    if name == "firstChild" { let k = self.child_all(id); return Ok(k.first().map(|x| self.wrap_node(*x)).unwrap_or(JsVal::Null)); }
                    if name == "lastChild" { let k = self.child_all(id); return Ok(k.last().map(|x| self.wrap_node(*x)).unwrap_or(JsVal::Null)); }
                    if name == "parentNode" || name == "parentElement" {
                        let p = match &self.state.dom.nodes[id] { ObjKind::Node { parent, .. } => *parent, _ => usize::MAX };
                        return Ok(if p == usize::MAX || p == 0 { JsVal::Null } else { self.wrap_node(p) });
                    }
                    if name == "textContent" || name == "innerText" || name == "innerHTML" {
                        let t = self.state.dom.text_content(id);
                        return Ok(JsVal::Str(t));
                    }
                    if name == "nodeType" { return Ok(JsVal::Num(1.0)); }
                    if name == "tagName" || name == "nodeName" {
                        let t = match &self.state.dom.nodes[id] { ObjKind::Node { tag, .. } => tag.to_ascii_uppercase(), _ => String::new() };
                        return Ok(JsVal::Str(t));
                    }
                    // attributes
                    let attrs_val = match &self.state.dom.nodes[id] {
                        ObjKind::Node { attrs, .. } => attrs.get(name).cloned(),
                        _ => None,
                    };
                    if let Some(v) = attrs_val {
                        match name {
                            "value" | "checked" | "hidden" | "disabled" | "selected" => {
                                if v == "checked" || v == "true" || v == "1" || v == "selected" { return Ok(JsVal::Bool(true)); }
                                if v.is_empty() { return Ok(JsVal::Str(String::new())); }
                                return Ok(JsVal::Str(v));
                            }
                            _ => return Ok(JsVal::Str(v)),
                        }
                    }
                    if name == "checked" || name == "hidden" || name == "disabled" || name == "selected" { return Ok(JsVal::Bool(false)); }
                    return Ok(JsVal::Undefined);
                }
                if let Some(v) = is_promise(base) {
                    if name == "then" || name == "catch" || name == "finally" {
                        let f = Func { name: String::from("__promise_then"), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                        let _ = v;
                        return Ok(JsVal::Func(Rc::new(f)));
                    }
                    return Ok(JsVal::Undefined);
                }
                match &o.borrow().kind {
                    ObjKind::Array(a) => {
                        if name == "length" { return Ok(JsVal::Num(a.len() as f64)); }
                        if let Ok(n) = name.parse::<usize>() { return Ok(a.get(n).cloned().unwrap_or(JsVal::Undefined)); }
                        Ok(JsVal::Undefined)
                    }
                    ObjKind::Plain(m) => Ok(m.get(name).cloned().unwrap_or(JsVal::Undefined)),
                    ObjKind::Node { kind, tag, attrs, text, children, .. } => {
                        let kind = *kind; let tag = tag.clone(); let attrs = attrs.clone(); let text = text.clone(); let children = children.clone();
                        let _ = (tag, children);
                        if kind == NodeKind::Text && (name == "textContent" || name == "data" || name == "nodeValue") { return Ok(JsVal::Str(text)); }
                        if let Some(v) = attrs.get(name) { return Ok(JsVal::Str(v.clone())); }
                        if name == "value" { return Ok(JsVal::Str(String::new())); }
                        Ok(JsVal::Undefined)
                    }
                    ObjKind::Native(n) => {
                        let n = n.clone();
                        if n == "document" {
                            return Ok(self.document_prop(name));
                        }
                        if n == "window" {
                            return Ok(self.window_prop(name));
                        }
                        if n == "modhelper" {
                            // `__export`, `__mod`, `__modns` are callable globals:
                            // return a function value that invokes the helper.
                            let f = Func { name: String::from(name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                            return Ok(JsVal::Func(Rc::new(f)));
                        }
                        Ok(JsVal::Undefined)
                    }
                    ObjKind::Bridge(_) => Ok(JsVal::Undefined),
                }
            }
            _ => Ok(JsVal::Undefined),
        }
    }
    fn set_prop(&mut self, base: &JsVal, name: &str, v: JsVal) -> Result<(), VmError> {
        if let Some(id) = node_id_of(base) {
            match name {
                "textContent" | "innerText" => {
                    let t = v.to_str();
                    let kids = self.child_all(id);
                    for k in kids { self.state.dom.remove_child(id, k); }
                    let tn = self.state.dom.new_node(ObjKind::Node { kind: NodeKind::Text, tag: String::from("#text"), attrs: BTreeMap::new(), children: Vec::new(), parent: id, text: t });
                    self.state.dom.append_child(id, tn);
                    return Ok(());
                }
                "innerHTML" => {
                    let html = v.to_str();
                    let kids = self.child_all(id);
                    for k in kids { self.state.dom.remove_child(id, k); }
                    // Parse fragment: reuse parse_html on a temp body and move children.
                    let mut tmp = Dom::new();
                    parse_html(&mut tmp, &html);
                    let bkids = tmp.child_all(3);
                    for bk in bkids {
                        let copy = self.clone_node(&tmp, bk, id);
                        self.state.dom.append_child(id, copy);
                    }
                    return Ok(());
                }
                _ => {
                    if let ObjKind::Node { attrs, .. } = &mut self.state.dom.nodes[id] {
                        attrs.insert(String::from(name), v.to_str());
                    }
                    return Ok(());
                }
            }
        }
        if let JsVal::Obj(o) = base {
            if let ObjKind::Plain(ref mut m) = o.borrow_mut().kind { m.insert(String::from(name), v); }
        }
        Ok(())
    }
    fn clone_node(&mut self, src: &Dom, sid: usize, parent: usize) -> usize {
        let (kind, tag, attrs, text, children) = match &src.nodes[sid] {
            ObjKind::Node { kind, tag, attrs, text, children, .. } => (*kind, tag.clone(), attrs.clone(), text.clone(), children.clone()),
            _ => return 0,
        };
        let id = self.state.dom.new_node(ObjKind::Node { kind, tag, attrs, children: Vec::new(), parent, text });
        for c in children {
            let cc = self.clone_node(src, c, id);
            self.state.dom.append_child(id, cc);
        }
        id
    }
    fn child_all(&self, id: usize) -> Vec<usize> {
        match &self.state.dom.nodes[id] { ObjKind::Node { children, .. } => children.clone(), _ => Vec::new() }
    }
    fn child_elems(&self, id: usize) -> Vec<usize> {
        let mut out = Vec::new();
        for c in self.child_all(id) {
            if let ObjKind::Node { kind: NodeKind::Element, .. } = &self.state.dom.nodes[c] { out.push(c); }
        }
        out
    }
    fn style_obj(&self, id: usize) -> JsVal {
        let mut m = BTreeMap::new();
        if let ObjKind::Node { attrs, .. } = &self.state.dom.nodes[id] {
            if let Some(s) = attrs.get("style") {
                for part in s.split(';') {
                    if let Some(i) = part.find(':') { m.insert(String::from(part[..i].trim()), JsVal::Str(String::from(part[i + 1..].trim()))); }
                }
            }
        }
        obj(ObjKind::Plain(m))
    }
    fn classlist_obj(&self, id: usize) -> JsVal {
        let mut m = BTreeMap::new();
        let cls = match &self.state.dom.nodes[id] { ObjKind::Node { attrs, .. } => attrs.get("class").cloned().unwrap_or_default(), _ => String::new() };
        m.insert(String::from("\u{1}classlist"), JsVal::Bool(true));
        m.insert(String::from("value"), JsVal::Str(cls));
        obj(ObjKind::Plain(m))
    }
    fn dataset_obj(&self, id: usize) -> JsVal {
        let mut m = BTreeMap::new();
        if let ObjKind::Node { attrs, .. } = &self.state.dom.nodes[id] {
            for (k, v) in attrs {
                if let Some(rest) = k.strip_prefix("data-") { m.insert(String::from(rest), JsVal::Str(v.clone())); }
            }
        }
        obj(ObjKind::Plain(m))
    }
    fn document_prop(&mut self, name: &str) -> JsVal {
        match name {
            "body" => self.wrap_node(3),
            "head" => self.wrap_node(2),
            "documentElement" => self.wrap_node(1),
            "title" => {
                let t = self.state.dom.text_content(2);
                let t = if t.trim().is_empty() { String::new() } else { t.trim().to_string() };
                JsVal::Str(t)
            }
            "hidden" => JsVal::Bool(false),
            "visibilityState" => JsVal::Str(String::from("visible")),
            "readyState" => JsVal::Str(String::from("complete")),
            "activeElement" => self.wrap_node(3),
            _ => JsVal::Undefined,
        }
    }
    fn window_prop(&mut self, name: &str) -> JsVal {
        match name {
            "document" => self.state.doc_obj.clone(),
            "location" => {
                let mut m = BTreeMap::new();
                m.insert(String::from("href"), JsVal::Str(String::from("https://localhost/")));
                m.insert(String::from("protocol"), JsVal::Str(String::from("https:")));
                m.insert(String::from("host"), JsVal::Str(String::from("localhost")));
                m.insert(String::from("pathname"), JsVal::Str(String::from("/")));
                m.insert(String::from("search"), JsVal::Str(String::new()));
                m.insert(String::from("hash"), JsVal::Str(String::new()));
                obj(ObjKind::Plain(m))
            }
            "localStorage" | "sessionStorage" => {
                let mut m = BTreeMap::new();
                m.insert(String::from("\u{1}storage"), JsVal::Bool(true));
                obj(ObjKind::Plain(m))
            }
            "innerWidth" => JsVal::Num(360.0),
            "innerHeight" => JsVal::Num(640.0),
            "devicePixelRatio" => JsVal::Num(1.0),
            "navigator" => {
                let mut m = BTreeMap::new();
                m.insert(String::from("userAgent"), JsVal::Str(String::from("Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36")));
                m.insert(String::from("language"), JsVal::Str(String::from("en-US")));
                m.insert(String::from("languages"), obj(ObjKind::Array(alloc::vec![JsVal::Str(String::from("en-US"))])));
                m.insert(String::from("onLine"), JsVal::Bool(true));
                m.insert(String::from("vibrate"), JsVal::Func(Rc::new(Func { name: String::from("vibrate"), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false })));
                obj(ObjKind::Plain(m))
            }
            _ => self.state.env.get(name).unwrap_or(JsVal::Undefined),
        }
    }
    fn node_method(&mut self, id: usize, name: &str, args: &[JsVal]) -> Result<JsVal, VmError> {
        match name {
            "appendChild" => {
                let c = args.get(0).and_then(node_id_of);
                if let Some(c) = c { self.state.dom.append_child(id, c); }
                Ok(args.get(0).cloned().unwrap_or(JsVal::Null))
            }
            "removeChild" => {
                let c = args.get(0).and_then(node_id_of);
                if let Some(c) = c { self.state.dom.remove_child(id, c); }
                Ok(args.get(0).cloned().unwrap_or(JsVal::Null))
            }
            "remove" => {
                let p = match &self.state.dom.nodes[id] { ObjKind::Node { parent, .. } => *parent, _ => usize::MAX };
                if p != usize::MAX { self.state.dom.remove_child(p, id); }
                Ok(JsVal::Undefined)
            }
            "insertBefore" => {
                let c = args.get(0).and_then(node_id_of);
                let before = args.get(1).and_then(node_id_of);
                if let Some(c) = c {
                    self.state.dom.append_child(id, c);
                    if let Some(b) = before {
                        if let ObjKind::Node { children, .. } = &mut self.state.dom.nodes[id] {
                            children.retain(|x| *x != c);
                            let pos = children.iter().position(|x| *x == b).unwrap_or(children.len());
                            children.insert(pos, c);
                        }
                    }
                }
                Ok(args.get(0).cloned().unwrap_or(JsVal::Null))
            }
            "setAttribute" => {
                let k = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let v = args.get(1).map(|v| v.to_str()).unwrap_or_default();
                if let ObjKind::Node { attrs, .. } = &mut self.state.dom.nodes[id] { attrs.insert(k, v); }
                Ok(JsVal::Undefined)
            }
            "getAttribute" => {
                let k = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let r = match &self.state.dom.nodes[id] { ObjKind::Node { attrs, .. } => attrs.get(&k).cloned(), _ => None };
                Ok(r.map(JsVal::Str).unwrap_or(JsVal::Null))
            }
            "removeAttribute" => {
                let k = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                if let ObjKind::Node { attrs, .. } = &mut self.state.dom.nodes[id] { attrs.remove(&k); }
                Ok(JsVal::Undefined)
            }
            "addEventListener" => {
                let ev = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let f = args.get(1).cloned().unwrap_or(JsVal::Undefined);
                self.state.dom.listeners.entry(id).or_insert_with(Vec::new).push((ev, f));
                Ok(JsVal::Undefined)
            }
            "removeEventListener" => Ok(JsVal::Undefined),
            "getElementById" | "querySelector" => {
                let sel = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let r = if name == "getElementById" { self.state.dom.find_by_id(&sel) } else { self.state.dom.query(id, &sel).into_iter().next() };
                Ok(r.map(|x| self.wrap_node(x)).unwrap_or(JsVal::Null))
            }
            "querySelectorAll" => {
                let sel = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let list = self.state.dom.query(id, &sel);
                Ok(obj(ObjKind::Array(list.into_iter().map(|x| self.wrap_node(x)).collect())))
            }
            "closest" => {
                let sel = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let mut cur = id;
                loop {
                    if self.state.dom.matches_selector(cur, &sel) { return Ok(self.wrap_node(cur)); }
                    let p = match &self.state.dom.nodes[cur] { ObjKind::Node { parent, .. } => *parent, _ => usize::MAX };
                    if p == usize::MAX || p == 0 { return Ok(JsVal::Null); }
                    cur = p;
                }
            }
            "contains" => {
                let other = args.get(0).and_then(node_id_of);
                let mut cur = other;
                while let Some(c) = cur {
                    if c == id { return Ok(JsVal::Bool(true)); }
                    cur = match &self.state.dom.nodes[c] { ObjKind::Node { parent, .. } => { let p = *parent; if p == usize::MAX || p == 0 { None } else { Some(p) } }, _ => None };
                }
                Ok(JsVal::Bool(false))
            }
            "click" => {
                let listeners = self.state.dom.listeners.get(&id).cloned().unwrap_or_default();
                for (ev, f) in listeners {
                    if ev == "click" {
                        let e = obj(ObjKind::Plain({
                            let mut m = BTreeMap::new();
                            m.insert(String::from("type"), JsVal::Str(String::from("click")));
                            m.insert(String::from("target"), self.wrap_node(id));
                            m.insert(String::from("preventDefault"), JsVal::Func(Rc::new(Func { name: String::from("preventDefault"), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false })));
                            m
                        }));
                        let _ = self.invoke(f, Some(self.wrap_node(id)), String::from("click"), alloc::vec![e]);
                    }
                }
                Ok(JsVal::Undefined)
            }
            "focus" | "blur" | "scrollIntoView" | "preventDefault" | "stopPropagation" => Ok(JsVal::Undefined),
            "getBoundingClientRect" => {
                let mut m = BTreeMap::new();
                for k in ["top", "left", "right", "bottom", "width", "height", "x", "y"] { m.insert(String::from(k), JsVal::Num(0.0)); }
                Ok(obj(ObjKind::Plain(m)))
            }
            "append" => {
                for a in args {
                    if let Some(c) = node_id_of(a) { self.state.dom.append_child(id, c); }
                    else if let JsVal::Str(s) = a {
                        let tn = self.state.dom.new_node(ObjKind::Node { kind: NodeKind::Text, tag: String::from("#text"), attrs: BTreeMap::new(), children: Vec::new(), parent: id, text: s.clone() });
                        self.state.dom.append_child(id, tn);
                    }
                }
                Ok(JsVal::Undefined)
            }
            _ => Ok(JsVal::Undefined),
        }
    }
    fn dispatch_document_call(&mut self, name: &str, args: &[JsVal]) -> Result<JsVal, VmError> {
        match name {
            "getElementById" => {
                let id = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                Ok(self.state.dom.find_by_id(&id).map(|x| self.wrap_node(x)).unwrap_or(JsVal::Null))
            }
            "querySelector" => {
                let sel = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                Ok(self.state.dom.query(0, &sel).into_iter().next().map(|x| self.wrap_node(x)).unwrap_or(JsVal::Null))
            }
            "querySelectorAll" => {
                let sel = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let list = self.state.dom.query(0, &sel);
                Ok(obj(ObjKind::Array(list.into_iter().map(|x| self.wrap_node(x)).collect())))
            }
            "createElement" => {
                let tag = args.get(0).map(|v| v.to_str()).unwrap_or_else(|| String::from("div")).to_ascii_lowercase();
                let n = self.state.dom.new_node(ObjKind::Node { kind: NodeKind::Element, tag, attrs: BTreeMap::new(), children: Vec::new(), parent: usize::MAX, text: String::new() });
                Ok(self.wrap_node(n))
            }
            "createTextNode" => {
                let t = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let n = self.state.dom.new_node(ObjKind::Node { kind: NodeKind::Text, tag: String::from("#text"), attrs: BTreeMap::new(), children: Vec::new(), parent: usize::MAX, text: t });
                Ok(self.wrap_node(n))
            }
            "createDocumentFragment" => Ok(self.wrap_node(3)),
            "addEventListener" => Ok(JsVal::Undefined),
            _ => Ok(JsVal::Undefined),
        }
    }
    fn dispatch_global_call(&mut self, name: &str, args: &[JsVal]) -> Result<JsVal, VmError> {
        match name {
            "setTimeout" | "setInterval" | "requestAnimationFrame" => {
                let f = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                let delay = if name == "requestAnimationFrame" { 16.0 } else { args.get(1).map(|v| v.to_num()).unwrap_or(0.0) };
                self.state.timers.push((self.state.now + delay, f));
                Ok(JsVal::Num(self.state.timers.len() as f64))
            }
            "clearTimeout" | "clearInterval" | "cancelAnimationFrame" => Ok(JsVal::Undefined),
            "alert" => { let m = args.get(0).map(|v| v.to_str()).unwrap_or_default(); self.vm.host.log("WebView", &format!("alert: {}", m)); Ok(JsVal::Undefined) }
            "confirm" => Ok(JsVal::Bool(true)),
            "prompt" => Ok(JsVal::Str(String::new())),
            "parseInt" => {
                let s = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let t = s.trim();
                let n = if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) { i64::from_str_radix(h, 16).unwrap_or(0) as f64 } else {
                    let mut end = 0; let b = t.as_bytes();
                    if end < b.len() && (b[end] == b'-' || b[end] == b'+') { end += 1; }
                    while end < b.len() && b[end].is_ascii_digit() { end += 1; }
                    t[..end].parse::<f64>().unwrap_or(f64::NAN)
                };
                Ok(JsVal::Num(n))
            }
            "parseFloat" => Ok(JsVal::Num(args.get(0).map(|v| v.to_str()).unwrap_or_default().trim().parse::<f64>().unwrap_or(f64::NAN))),
            "isNaN" => Ok(JsVal::Bool(args.get(0).map(|v| v.to_num().is_nan()).unwrap_or(true))),
            "encodeURIComponent" => {
                let s = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let mut o = String::new();
                for b in s.bytes() {
                    if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { o.push(b as char); } else { o.push_str(&format!("%{:02X}", b)); }
                }
                Ok(JsVal::Str(o))
            }
            "decodeURIComponent" => Ok(JsVal::Str(args.get(0).map(|v| v.to_str()).unwrap_or_default())),
            "String" => Ok(JsVal::Str(args.get(0).map(|v| v.to_str()).unwrap_or_default())),
            "Number" => Ok(JsVal::Num(args.get(0).map(|v| v.to_num()).unwrap_or(0.0))),
            "Boolean" => Ok(JsVal::Bool(args.get(0).map(|v| v.truthy()).unwrap_or(false))),
            "Object" => Ok(args.get(0).cloned().unwrap_or_else(|| obj(ObjKind::Plain(BTreeMap::new())))),
            "Array" => Ok(obj(ObjKind::Array(args.to_vec()))),
            _ => Ok(JsVal::Undefined),
        }
    }
}

fn same_ref(a: &JsVal, b: &JsVal) -> bool {
    match (a, b) {
        (JsVal::Obj(x), JsVal::Obj(y)) => Rc::ptr_eq(x, y),
        (JsVal::Func(x), JsVal::Func(y)) => Rc::ptr_eq(x, y),
        _ => false,
    }
}

fn jval_of(v: &JsVal) -> crate::jsbridge::JVal {
    use crate::jsbridge::JVal;
    match v {
        JsVal::Undefined | JsVal::Null => JVal::Null,
        JsVal::Bool(b) => JVal::Bool(*b),
        JsVal::Num(n) => JVal::Num(*n),
        JsVal::Str(s) => JVal::Str(s.clone()),
        JsVal::Obj(o) => match &o.borrow().kind {
            ObjKind::Array(a) => JVal::Arr(a.iter().map(jval_of).collect()),
            ObjKind::Plain(m) => JVal::Obj(m.iter().map(|(k, v)| (k.clone(), jval_of(v))).collect()),
            ObjKind::Node { kind, tag, attrs, text, children, .. } => {
                let mut m = Vec::new();
                m.push((String::from("tagName"), JVal::Str(tag.clone())));
                m.push((String::from("text"), JVal::Str(if *kind == NodeKind::Text { text.clone() } else { String::new() })));
                m.push((String::from("attrs"), JVal::Obj(attrs.iter().map(|(k, v)| (k.clone(), JVal::Str(v.clone()))).collect())));
                m.push((String::from("children"), JVal::Arr(children.iter().map(|_| JVal::Null).collect())));
                JVal::Obj(m)
            }
            _ => JVal::Obj(Vec::new()),
        },
        JsVal::Func(_) => JVal::Null,
    }
}

fn val_of(j: &crate::jsbridge::JVal) -> JsVal {
    use crate::jsbridge::JVal;
    match j {
        JVal::Null => JsVal::Null,
        JVal::Bool(b) => JsVal::Bool(*b),
        JVal::Num(n) => JsVal::Num(*n),
        JVal::Str(s) => JsVal::Str(s.clone()),
        JVal::Arr(a) => obj(ObjKind::Array(a.iter().map(val_of).collect())),
        JVal::Obj(m) => obj(ObjKind::Plain(m.iter().map(|(k, v)| (k.clone(), val_of(v))).collect())),
    }
}

// ---------------------------------------------------------------------------
// Public entry points
// ---------------------------------------------------------------------------

impl JsState {
    pub fn new() -> JsState {
        let env = Env::root();
        let doc_obj = obj(ObjKind::Native(String::from("document")));
        let window_obj = obj(ObjKind::Native(String::from("window")));
        env.declare("document", doc_obj.clone());
        env.declare("window", window_obj.clone());
        env.declare("self", window_obj.clone());
        env.declare("globalThis", window_obj.clone());
        env.declare("console", obj(ObjKind::Native(String::from("console"))));
        env.declare("JSON", obj(ObjKind::Native(String::from("JSON"))));
        env.declare("Math", obj(ObjKind::Native(String::from("Math"))));
        env.declare("document", doc_obj.clone());
        let helper = obj(ObjKind::Native(String::from("modhelper")));
        env.declare("__mod", helper.clone());
        env.declare("__modns", helper.clone());
        env.declare("__export", helper);
        env.declare("Promise", obj(ObjKind::Native(String::from("Promise"))));
        JsState { dom: Dom::new(), env, window_obj, doc_obj, timers: Vec::new(), now: 0.0, modules: BTreeMap::new(), last_resolved: None }
    }
}

/// Evaluate a script in an existing state. Returns the completion value as a
/// JVal (for JSON encoding by the caller).
fn after_exports_of(it: &Interp) -> usize {
    it.state.modules.values().map(|m| match m { JsVal::Obj(o) => match &o.borrow().kind { ObjKind::Plain(p) => p.len(), _ => 0 }, _ => 0 }).sum()
}
pub fn eval_script(vm: &mut Vm, state: &mut JsState, script: &str, bridges: &BTreeMap<String, Val>) -> JsVal {
    let mut toks = lex(script);
    // strip a leading `export ` / `import ` lines the simple parser cannot run
    let mut p = Parser { toks: core::mem::take(&mut toks), pos: 0 };
    let prog = p.program();
    // Diagnostic: a large module that leaves many tokens unconsumed or whose
    // last statements are empty means the parser desynchronized.
    let _unconsumed = p.toks.len().saturating_sub(p.pos);
    // Register bridge objects as globals.
    for (name, objref) in bridges {
        let v = JsVal::Obj(Rc::new(RefCell::new(Obj { kind: ObjKind::Bridge(*objref) })));
        state.env.declare(name, v);
    }
    let mut it = Interp { vm, state, depth: 0, steps: 0 };
    let before_exports: usize = it.state.modules.values().map(|m| match m { JsVal::Obj(o) => match &o.borrow().kind { ObjKind::Plain(p) => p.len(), _ => 0 }, _ => 0 }).sum();
    match it.run_program(&prog) {
        Ok(v) => {
            let _ = (before_exports, after_exports_of(&it));
            // Run queued timers (bounded).
            let mut guard = 0;
            while !it.state.timers.is_empty() && guard < 1000 {
                guard += 1;
                let (_, f) = it.state.timers.remove(0);
                let _ = it.invoke(f, None, String::new(), Vec::new());
            }
            v
        }
        Err(_) => JsVal::Undefined,
    }
}

/// Dispatch a method call on a document/window native object (used when the
/// evaluator calls `document.getElementById(...)` etc.).
pub fn call_native_method(vm: &mut Vm, state: &mut JsState, kind: &str, name: &str, args: &[JsVal]) -> JsVal {
    let mut it = Interp { vm, state, depth: 0, steps: 0 };
    let r = if kind == "document" { it.dispatch_document_call(name, args) } else { it.dispatch_global_call(name, args) };
    r.unwrap_or(JsVal::Undefined)
}

// ---------------------------------------------------------------------------
// VM native hooks (called from android.webkit.WebView in Kotlin)
// ---------------------------------------------------------------------------
//
// The Kotlin WebView keeps the serialized DOM state and the registered JS
// interfaces as parallel lists; each call constructs a fresh JsState, parses
// the HTML (if provided), evaluates the scripts in order, and returns the
// resulting document text plus a JSON description of the DOM and the pending
// page callbacks.

use alloc::collections::BTreeMap as BTreeMap2;

fn parse_bridge_list(vm: &Vm, names: Val, objs: Val) -> BTreeMap2<String, Val> {
    let mut out = BTreeMap2::new();
    let name_refs = match vm.obj(names.as_ref()) {
        Ok(o) => match &o.data { crate::vm::ObjData::Array(a) => a.clone(), _ => Vec::new() },
        Err(_) => Vec::new(),
    };
    let obj_refs = match vm.obj(objs.as_ref()) {
        Ok(o) => match &o.data { crate::vm::ObjData::Array(a) => a.clone(), _ => Vec::new() },
        Err(_) => Vec::new(),
    };
    for (i, nv) in name_refs.iter().enumerate() {
        if let Some(ov) = obj_refs.get(i) {
            if let Some(name) = vm.str_of(nv.as_ref()) {
                out.insert(String::from(name), *ov);
            }
        }
    }
    out
}

/// Native: parse HTML and run a list of scripts, returning a JSON object:
/// {"text": "...", "title": "...", "url": "...", "error": "..."}
pub fn native_webview_load(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // args: receiver, html, scripts (String[]), scriptSrcs (String[]), baseUrl,
    //       bridgeNames (String[]), bridgeObjs (Object[])
    let html = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let script_arr = match vm.obj(args.get(2).map(|v| v.as_ref()).unwrap_or(0)) {
        Ok(o) => match &o.data { crate::vm::ObjData::Array(a) => a.clone(), _ => Vec::new() },
        Err(_) => Vec::new(),
    };
    let src_arr = match vm.obj(args.get(3).map(|v| v.as_ref()).unwrap_or(0)) {
        Ok(o) => match &o.data { crate::vm::ObjData::Array(a) => a.clone(), _ => Vec::new() },
        Err(_) => Vec::new(),
    };
    let base = vm.str_of(args.get(4).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let bridges = parse_bridge_list(vm,
        args.get(5).copied().unwrap_or(Val::Ref(0)),
        args.get(6).copied().unwrap_or(Val::Ref(0)));

    let mut state = JsState::new();
    let mut scripts: Vec<(String, Option<String>)> = Vec::new();
    if !html.is_empty() {
        scripts = parse_html(&mut state.dom, &html);
    }
    // External scripts: resolve relative to the base URL and load from assets.
    // ES module scripts may import other modules (relative paths); recursively
    // load imported modules first into the shared global scope.
    let mut visited: Vec<String> = Vec::new();
    for sv in src_arr.iter() {
        let src = vm.str_of(sv.as_ref()).map(String::from).unwrap_or_default();
        let path = resolve_asset_path(&base, &src);
        load_module(vm, &mut state, &bridges, &path, &mut visited, 0);
    }
    // Explicit script list (from Kotlin) is executed in addition to inline
    // scripts in document order; dedupe is unnecessary for our pages.
    let mut explicit: Vec<String> = Vec::new();
    for sv in script_arr.iter() {
        if let Some(s) = vm.str_of(sv.as_ref()) { explicit.push(String::from(s)); }
    }
    // Execute in document order: inline scripts parsed from HTML first, then
    // explicit scripts (the Kotlin side passes external sources in order).
    let mut err_msg = String::new();
    for (body, _src) in scripts.iter() {
        if body.trim().is_empty() { continue; }
        let _ = eval_script(vm, &mut state, body, &bridges);
    }
    for s in explicit.iter() {
        let _ = eval_script(vm, &mut state, s, &bridges);
    }
    let _ = err_msg.drain(..);
    let text = state.dom.text_content(3);
    // Document title: the first <title> element in <head> (structural tags are
    // mapped to nodes 1/2/3; other head children live under node 2).
    let mut title = String::new();
    for id in state.dom.query(2, "title") {
        title = state.dom.text_content(id).trim().to_string();
        if !title.is_empty() { break; }
    }
    if title.is_empty() {
        for id in state.dom.query(0, "title") {
            title = state.dom.text_content(id).trim().to_string();
            if !title.is_empty() { break; }
        }
    }
    let mut out = String::from("{");
    out.push_str("\"text\":"); out.push_str(&crate::jsbridge::escape_json(&text));
    out.push_str(",\"title\":"); out.push_str(&crate::jsbridge::escape_json(&title));
    out.push_str(",\"html\":\"\"");
    out.push('}');
    let r = vm.alloc_string(&out);
    Ok(Val::Ref(r))
}

fn resolve_relative(mod_path: &str, spec: &str) -> String {
    if spec.starts_with("http://") || spec.starts_with("https://") || spec.starts_with("capacitor://") {
        return resolve_asset_path("", spec);
    }
    if spec.starts_with('/') { return format!("public{}", spec); }
    let dir = match mod_path.rfind('/') { Some(i) => &mod_path[..i], None => "" };
    let mut parts: Vec<&str> = Vec::new();
    for seg in dir.split('/').chain(spec.split('/')) {
        if seg.is_empty() || seg == "." { continue; }
        if seg == ".." { parts.pop(); } else { parts.push(seg); }
    }
    parts.join("/")
}

/// Extract import specifiers from module source (`import ... from 'x'` and
/// `import 'x'`). Handles multiline `import { ... } from '...'` blocks.
fn scan_imports(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = src.as_bytes();
    let mut i = 0;
    while i < b.len() {
        // Find the keyword "import" at a statement boundary.
        if b[i] == b'i' && i + 6 <= b.len() && &b[i..i + 6] == b"import" {
            let prev_ok = i == 0 || matches!(b[i - 1], b'\n' | b';' | b' ' | b'\t' | b'}');
            let after = i + 6;
            let next_ok = after < b.len() && (b[after].is_ascii_whitespace() || b[after] == b'{' || b[after] == b'*' || b[after] == b'\'' || b[after] == b'"');
            if prev_ok && next_ok {
                let mut j = after;
                while j < b.len() && b[j].is_ascii_whitespace() { j += 1; }
                if j < b.len() && b[j] != b'(' && b[j] != b'.' {
                    // Scan the import clause for a module specifier string.
                    let mut k = j;
                    let mut depth = 0i32;
                    let mut spec: Option<String> = None;
                    while k < b.len() {
                        let ch = b[k];
                        if ch == b'{' { depth += 1; k += 1; continue; }
                        if ch == b'}' { depth -= 1; k += 1; continue; }
                        if depth == 0 && (ch == b';' || ch == b'\n') { break; }
                        if ch == b'\'' || ch == b'"' {
                            let q = ch; k += 1;
                            let st = k;
                            while k < b.len() && b[k] != q { k += 1; }
                            let lit = &src[st..k];
                            if lit.starts_with("./") || lit.starts_with("../") || lit.starts_with('/') || lit.starts_with("http") {
                                spec = Some(String::from(lit));
                            }
                            k += 1;
                            if spec.is_some() { break; }
                        } else { k += 1; }
                    }
                    if let Some(sp) = spec { out.push(sp); }
                    i = k;
                    continue;
                }
            }
            i += 6;
            continue;
        }
        i += 1;
    }
    out
}

/// Rewrite ES module import/export syntax into calls to the module helper
/// functions (`__mod`, `__modns`, `__export`) so each module's exports are
/// linked into the shared global evaluation scope.
fn rewrite_module(path: &str, src: &str) -> String {
    let mut out = String::new();
    let b = src.as_bytes();
    let mut i = 0;
    let mut exports: Vec<(String, String)> = Vec::new();
    while i < b.len() {
        // Statement-level import/export at start of line or after ';'.
        let mut ls = i;
        while ls > 0 && b[ls - 1] == b' ' { ls -= 1; }
        let at_stmt = ls == 0 || matches!(b[ls - 1], b'\n' | b';' | b'}');
        let word_import = i + 6 <= b.len() && &b[i..i + 6] == b"import";
        let word_export = i + 6 <= b.len() && &b[i..i + 6] == b"export";
        if at_stmt && (word_import || word_export) {
            if i + 6 < b.len() && ((b[i + 6] as char).is_whitespace() || b[i + 6] == b'{' || b[i + 6] == b'*') {
                let kw_end = i + 6;
                let mut j = kw_end;
                while j < b.len() && b[j] == b' ' { j += 1; }
                if word_import {
                    if j < b.len() && b[j] != b'(' && b[j] != b'.' {
                        // Find end of import statement: the module specifier string.
                        let mut k = j;
                        let mut depth = 0i32;
                        let mut spec = String::new();
                        let mut spec_end = k;
                        while k < b.len() {
                            let ch = b[k];
                            if ch == b'{' { depth += 1; k += 1; continue; }
                            if ch == b'}' { depth -= 1; k += 1; continue; }
                            if depth == 0 && ch == b';' { break; }
                            if ch == b'\'' || ch == b'"' {
                                let q = ch; k += 1; let st = k;
                                while k < b.len() && b[k] != q { k += 1; }
                                let lit = &src[st..k];
                                if lit.starts_with("./") || lit.starts_with("../") || lit.starts_with('/') || lit.starts_with("http") {
                                    spec = String::from(lit); spec_end = k + 1; break;
                                }
                                k += 1;
                                continue;
                            }
                            k += 1;
                        }
                        if !spec.is_empty() {
                            let dep = resolve_relative(path, &spec);
                            let clause = &src[j..k];
                            let from_pos = clause.rfind("from").unwrap_or(clause.len());
                            let names = &clause[..from_pos];
                            let mut bindings = String::new();
                            // `* as ns`
                            if let Some(p) = names.find("* as") {
                                let rest = names[p + 4..].trim();
                                let ns: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$').collect();
                                if !ns.is_empty() {
                                    bindings.push_str(&format!("var {} = __modns(\"{}\");\n", ns, dep));
                                }
                            } else {
                                let brace = names.find('{');
                                if brace.is_some() {
                                    let inner = &names[brace.unwrap() + 1..];
                                    let inner = inner.split('}').next().unwrap_or("");
                                    for part in inner.split(',') {
                                        let part = part.trim();
                                        if part.is_empty() { continue; }
                                        let mut it = part.split_whitespace();
                                        let orig = it.next().unwrap_or("");
                                        let alias = match it.next() { Some("as") => it.next().unwrap_or(orig), _ => orig };
                                        if !orig.is_empty() {
                                            bindings.push_str(&format!("var {} = __mod(\"{}\", \"{}\");\n", alias, dep, orig));
                                        }
                                    }
                                }
                                // Default import before the brace
                                let pre = if let Some(bp) = brace { names[..bp].trim().trim_end_matches(',').trim() } else { "" };
                                if !pre.is_empty() && !pre.starts_with('*') {
                                    bindings.push_str(&format!("var {} = __mod(\"{}\", \"default\");\n", pre, dep));
                                }
                            }
                            out.push_str(&bindings);
                            i = spec_end;
                            while i < b.len() && (b[i] == b';' || b[i] == b' ' || b[i] == b'\n' || b[i] == b'\r') { i += 1; }
                            continue;
                        }
                    }
                } else {
                    // export
                    if j + 7 <= b.len() && &b[j..j + 7] == b"default" {
                        out.push_str(&format!("__export(\"{}\", \"default\", (", path));
                        i = j + 7;
                        while i < b.len() && b[i] == b' ' { i += 1; }
                        // Find the end of the default expression/declaration.
                        let mut k = i;
                        let mut depth = 0i32;
                        let mut in_str: u8 = 0;
                        while k < b.len() {
                            let ch = b[k];
                            if in_str != 0 { if ch == in_str && b[k - 1] != b'\\' { in_str = 0; } k += 1; continue; }
                            if ch == b'\'' || ch == b'"' || ch == b'`' { in_str = ch; k += 1; continue; }
                            if ch == b'{' || ch == b'(' || ch == b'[' { depth += 1; k += 1; continue; }
                            if ch == b'}' || ch == b')' || ch == b']' { depth -= 1; k += 1; continue; }
                            if depth == 0 && (ch == b';' || ch == b'\n') { break; }
                            k += 1;
                        }
                        out.push_str(&src[i..k]);
                        out.push_str("));\n");
                        i = k;
                        continue;
                    }
                    if j < b.len() && b[j] == b'{' {
                        let close = match src[j..].find('}') { Some(p) => j + p, None => b.len() };
                        let inner = &src[j + 1..close];
                        for part in inner.split(',') {
                            let part = part.trim();
                            if part.is_empty() { continue; }
                            let mut it = part.split_whitespace();
                            let local = it.next().unwrap_or("");
                            let exported = match it.next() { Some("as") => it.next().unwrap_or(local), _ => local };
                            if !local.is_empty() {
                                exports.push((String::from(exported), String::from(local)));
                            }
                        }
                        i = close + 1;
                        // optional `from '...'` re-export: skip
                        while i < b.len() && (b[i] == b' ' || b[i] == b';') { i += 1; }
                        if i + 4 <= b.len() && &b[i..i + 4] == b"from" {
                            while i < b.len() && b[i] != b';' && b[i] != b'\n' { i += 1; }
                        }
                        continue;
                    }
                    if j + 8 <= b.len() && &b[j..j + 8] == b"function" || j + 5 <= b.len() && &b[j..j + 5] == b"class"
                        || j + 5 <= b.len() && &b[j..j + 5] == b"const" || j + 3 <= b.len() && &b[j..j + 3] == b"let"
                        || j + 3 <= b.len() && &b[j..j + 3] == b"var" || j + 5 <= b.len() && &b[j..j + 5] == b"async" {
                        // `export function foo` / `export const x = ...`
                        let mut k = j;
                        if k + 5 <= b.len() && &b[k..k + 5] == b"async" { k += 5; while k < b.len() && b[k] == b' ' { k += 1; } }
                        while k < b.len() && b[k].is_ascii_alphabetic() { k += 1; }
                        while k < b.len() && b[k] == b' ' { k += 1; }
                        let name: String = if k < b.len() && b[k].is_ascii() { src[k..].chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$').collect() } else { String::new() };
                        if !name.is_empty() { exports.push((name.clone(), name)); }
                        // Strip the `export ` keyword; the declaration follows.
                        i = j;
                        continue;
                    }
                    // `export * from '...'` or other: skip to end of statement
                    while i < b.len() && b[i] != b';' && b[i] != b'\n' { i += 1; }
                    continue;
                }
            }
        }
        // Copy one UTF-8 char.
        let ch = src[i..].chars().next().unwrap_or('\u{fffd}');
        out.push(ch);
        i += ch.len_utf8();
    }
    let _ = (path, exports);
    out
}

fn export_script(path: &str, src: &str) -> String {
    let mut out = String::new();
    let b = src.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if i + 6 <= b.len() && &b[i..i + 6] == b"export" {
            let mut ls = i;
            while ls > 0 && b[ls - 1] == b' ' { ls -= 1; }
            let at_stmt = ls == 0 || matches!(b[ls - 1], b'\n' | b';' | b'}');
            if at_stmt && i + 6 < b.len() && (b[i + 6] == b' ' || b[i + 6] == b'{') {
                let mut j = i + 6;
                while j < b.len() && b[j] == b' ' { j += 1; }
                if j < b.len() && b[j] == b'{' {
                    if let Some(close_rel) = src[j..].find('}') {
                        let close = j + close_rel;
                        // Ignore re-exports `export {..} from '...'`
                        let after = src[close + 1..].trim_start();
                        if !after.starts_with("from") {
                            let inner = &src[j + 1..close];
                            for part in inner.split(',') {
                                let part = part.trim();
                                if part.is_empty() { continue; }
                                let mut it = part.split_whitespace();
                                let local = it.next().unwrap_or("");
                                let exported = match it.next() { Some("as") => it.next().unwrap_or(local), _ => local };
                                if !local.is_empty() {
                                    out.push_str(&format!("__export(\"{}\", \"{}\", {});\n", path, exported, local));
                                }
                            }
                        }
                        i = close + 1;
                        continue;
                    }
                } else if j + 8 <= b.len() && &b[j..j + 8] == b"function" || j + 5 <= b.len() && &b[j..j + 5] == b"const"
                    || j + 3 <= b.len() && &b[j..j + 3] == b"let" || j + 3 <= b.len() && &b[j..j + 3] == b"var"
                    || j + 5 <= b.len() && &b[j..j + 5] == b"async" || j + 5 <= b.len() && &b[j..j + 5] == b"class" {
                    let mut k = j;
                    if k + 5 <= b.len() && &b[k..k + 5] == b"async" { k += 5; while k < b.len() && b[k] == b' ' { k += 1; } }
                    while k < b.len() && b[k].is_ascii_alphabetic() { k += 1; }
                    while k < b.len() && b[k] == b' ' { k += 1; }
                    let name: String = src[k..].chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$').collect();
                    if !name.is_empty() { out.push_str(&format!("__export(\"{}\", \"{}\", {});\n", path, name, name)); }
                }
            }
        }
        let ch = src[i..].chars().next().unwrap_or('\u{fffd}');
        i += ch.len_utf8();
    }
    out
}

fn load_module(vm: &mut Vm, state: &mut JsState, bridges: &BTreeMap<String, Val>, path: &str, visited: &mut Vec<String>, depth: usize) {
    if depth > 8 || visited.iter().any(|p| p == path) { return; }
    visited.push(String::from(path));
    let data = match vm.host.asset_open(path) { Some(d) => d, None => { vm.host.log("JS", &alloc::format!("missing {}", path)); return; } };
    let body = match core::str::from_utf8(&data) { Ok(s) => String::from(s), Err(_) => return };
    for spec in scan_imports(&body) {
        let dep = resolve_relative(path, &spec);
        load_module(vm, state, bridges, &dep, visited, depth + 1);
    }
    let rewritten = rewrite_module(path, &body);
    let _ = eval_script(vm, state, &rewritten, bridges);
    // Register named exports (`export { a as b }`, `export function f`) as a
    // separate small script: the large-bundle parser may desynchronize before
    // reaching appended export calls.
    let exp_script = export_script(path, &body);
    if !exp_script.is_empty() { let _ = eval_script(vm, state, &exp_script, bridges); }
}

fn resolve_asset_path(base: &str, src: &str) -> String {
    if src.starts_with("http://") || src.starts_with("https://") || src.starts_with("capacitor://") {
        // Map to assets/public/<path>
        let rest = if let Some(i) = src.find("://") {
            let after = &src[i + 3..];
            after.find('/').map(|j| &after[j + 1..]).unwrap_or("")
        } else { "" };
        return format!("public/{}", rest);
    }
    if src.starts_with("file:///android_asset/") { return String::from(&src["file:///android_asset/".len()..]); }
    if src.starts_with('/') { return format!("public{}", src); }
    // Relative to the base path directory.
    let dir = if let Some(i) = base.rfind('/') {
        let p = &base[..i];
        if let Some(host_end) = p.find("://").and_then(|j| p[j + 3..].find('/').map(|k| j + 3 + k)) {
            &p[host_end + 1..]
        } else { "" }
    } else { "" };
    let mut parts: Vec<&str> = Vec::new();
    for seg in dir.split('/').chain(src.split('/')) {
        if seg.is_empty() || seg == "." { continue; }
        if seg == ".." { parts.pop(); } else { parts.push(seg); }
    }
    format!("public/{}", parts.join("/"))
}

/// Native: evaluate a JavaScript expression in a fresh DOM-less state and
/// return the result as JSON (used by WebView.evaluateJavascript).
pub fn native_webview_eval(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // args: receiver, html (current document), script, bridgeNames[], bridgeObjs[]
    let html = vm.str_of(args.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let script = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let bridges = parse_bridge_list(vm,
        args.get(3).copied().unwrap_or(Val::Ref(0)),
        args.get(4).copied().unwrap_or(Val::Ref(0)));
    let mut state = JsState::new();
    if !html.is_empty() { let _ = parse_html(&mut state.dom, &html); }
    let v = eval_script(vm, &mut state, &script, &bridges);
    let j = jval_of(&v);
    let s = crate::jsbridge::to_json(&j);
    let r = vm.alloc_string(&s);
    Ok(Val::Ref(r))
}




