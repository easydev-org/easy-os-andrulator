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
    /// A JS Symbol value (identity-based; `Symbol.for` interns by key).
    Sym(String),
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
    pub fn has_own(&self, name: &str) -> bool {
        self.0.borrow().vars.contains_key(name)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeKind {
    Element,
    Text,
    Document,
}

#[derive(Clone, Default)]
pub struct PropDesc {
    pub getter: Option<JsVal>,
    pub setter: Option<JsVal>,
    pub writable: bool,
    pub enumerable: bool,
    pub configurable: bool,
}

pub struct Obj {
    pub kind: ObjKind,
    /// Accessor descriptors (from Object.defineProperty get/set).
    pub desc: BTreeMap<String, PropDesc>,
    /// Named own properties on non-plain objects (arrays, functions, nodes...).
    pub props: BTreeMap<String, JsVal>,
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
            JsVal::Sym(_) => true,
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
            JsVal::Sym(_) => f64::NAN,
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
            JsVal::Sym(s) => format!("Symbol({})", s),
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
    JsVal::Obj(Rc::new(RefCell::new(Obj { kind: k, desc: BTreeMap::new(), props: BTreeMap::new() })))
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
fn pending_chain_val() -> JsVal {
    let mut m = BTreeMap::new();
    m.insert(String::from("__promise"), JsVal::Bool(true));
    m.insert(String::from("__pending"), JsVal::Bool(true));
    m.insert(String::from("__thens"), obj(ObjKind::Array(Vec::new())));
    obj(ObjKind::Plain(m))
}
fn promise_is_pending(v: &JsVal) -> bool {
    if let JsVal::Obj(o) = v {
        if let ObjKind::Plain(m) = &o.borrow().kind {
            return matches!(m.get("__pending"), Some(JsVal::Bool(true)));
        }
    }
    false
}
fn rejected_val(v: JsVal) -> JsVal {
    let mut m = BTreeMap::new();
    m.insert(String::from("__promise"), JsVal::Bool(true));
    m.insert(String::from("__rejected"), JsVal::Bool(true));
    m.insert(String::from("__value"), v);
    obj(ObjKind::Plain(m))
}
fn promise_rejected(v: &JsVal) -> bool {
    if let JsVal::Obj(o) = v {
        if let ObjKind::Plain(m) = &o.borrow().kind {
            return matches!(m.get("__rejected"), Some(JsVal::Bool(true)));
        }
    }
    false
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
    /// Template literal: parts (n+1 strings) and expression sources (n).
    Template(Vec<String>, Vec<String>),
    Ident(String),
    Punct(String),
    Regex(String, String),
    Eof,
}

/// Scan a template literal starting at the opening backtick; returns
/// (string parts, expression sources, index after the closing backtick).
/// Handles nested template literals and nested `${}` recursively.
fn scan_template(src: &str, start: usize) -> (Vec<String>, Vec<String>, usize) {
    let b = src.as_bytes();
    let mut parts: Vec<String> = Vec::new();
    let mut exprs: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut i = start + 1;
    while i < b.len() && b[i] != b'`' {
        if b[i] == b'\\' && i + 1 < b.len() {
            i += 1;
            match b[i] as char {
                'n' => cur.push('\n'), 't' => cur.push('\t'), 'r' => cur.push('\r'),
                o => cur.push(o),
            }
            i += 1;
        } else if b[i] == b'$' && i + 1 < b.len() && b[i + 1] == b'{' {
            parts.push(core::mem::take(&mut cur));
            i += 2;
            let estart = i;
            let mut depth = 1i32;
            let mut in_str: u8 = 0;
            while i < b.len() && depth > 0 {
                let ch = b[i];
                if in_str != 0 {
                    if ch == b'\\' && i + 1 < b.len() { i += 2; continue; }
                    if ch == in_str { in_str = 0; }
                    i += 1; continue;
                }
                if ch == b'`' {
                    // nested template literal: skip it entirely (with its own ${})
                    let (_, _, ni) = scan_template(src, i);
                    i = ni;
                    continue;
                }
                if ch == b'"' || ch == b'\'' { in_str = ch; i += 1; continue; }
                if ch == b'/' && i + 1 < b.len() && b[i + 1] != b'/' && b[i + 1] != b'*' {
                    // Regex literal inside ${}: skip to the closing '/' so
                    // quote chars in the pattern (e.g. /"/g) don't start strings.
                    let mut p = i;
                    while p > 0 && matches!(b[p - 1], b' ' | b'\t' | b'\n' | b'\r') { p -= 1; }
                    let prev = if p == 0 { 0u8 } else { b[p - 1] };
                    let allows = matches!(prev, 0 | b'(' | b'[' | b'{' | b',' | b':' | b';' | b'=' | b'!' | b'&' | b'|' | b'?' | b'+' | b'-' | b'*' | b'%' | b'^' | b'~' | b'<' | b'>');
                    if allows {
                        let mut k = i + 1; let mut cls = false;
                        while k < b.len() {
                            let c2 = b[k];
                            if c2 == b'\\' && k + 1 < b.len() { k += 2; continue; }
                            if c2 == b'\n' { break; }
                            if c2 == b'[' { cls = true; } else if c2 == b']' { cls = false; } else if c2 == b'/' && !cls { k += 1; while k < b.len() && (b[k] as char).is_ascii_alphabetic() { k += 1; } i = k; break; }
                            k += 1;
                        }
                        if k < b.len() && b[k.min(b.len()-1)] == b'/' { continue; }
                        i = k; continue;
                    }
                }
                if ch == b'{' { depth += 1; }
                else if ch == b'}' { depth -= 1; if depth == 0 { break; } }
                i += 1;
            }
            exprs.push(String::from(&src[estart..i]));
            if i < b.len() && b[i] == b'}' { i += 1; }
        } else {
            let ch = src[i..].chars().next().unwrap_or('\u{fffd}');
            cur.push(ch);
            i += ch.len_utf8();
        }
    }
    if i < b.len() { i += 1; }
    parts.push(cur);
    (parts, exprs, i)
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
        if c == '`' {
            let (parts, exprs, next_i) = scan_template(src, i);
            out.push(Tok::Template(parts, exprs));
            i = next_i;
            continue;
        }
        if c == '"' || c == '\'' {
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
            if prev_allows_regex && i + 1 < b.len() {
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
        if three == "===" || three == "!==" || three == "..." || three == ">>>" || three == "<<=" || three == ">>=" || three == "**=" {
            out.push(Tok::Punct(three.to_string())); i += 3; continue;
        }
        if two == "?." && i + 2 < b.len() && (b[i + 2] as char).is_ascii_digit() {
            out.push(Tok::Punct(String::from("?"))); i += 1; continue;
        }
        if ["==", "!=", "<=", ">=", "&&", "||", "++", "--", "+=", "-=", "*=", "/=", "=>", "??", "<<", ">>", "&=", "|=", "^=", "**", "?."].contains(&two) {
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
    Destructure(Vec<(String, String)>, Option<Expr>),
    FuncDecl(String, Vec<String>, Vec<Stmt>),
    ClassDecl(String, Option<String>, Vec<ClassMember>),
    Expr(Expr),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    For(Box<Stmt>, Option<Expr>, Option<Expr>, Vec<Stmt>),
    ForIn(String, Expr, Vec<Stmt>, bool),
    DoWhile(Vec<Stmt>, Expr),
    Switch(Expr, Vec<(Vec<Expr>, Vec<Stmt>)>, Option<Vec<Stmt>>),
    Try(Vec<Stmt>, Option<(String, Vec<Stmt>)>, Option<Vec<Stmt>>),
    Return(Option<Expr>),
    Throw(Expr),
    Block(Vec<Stmt>),
    Break(Option<String>),
    Continue(Option<String>),
    Labeled(String, Box<Stmt>),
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
    OptMember(Box<Expr>, String),
    OptCall(Box<Expr>, Vec<Expr>),
    Index(Box<Expr>, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    New(Box<Expr>, Vec<Expr>),
    Assign(Box<Expr>, String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
    Unary(String, Box<Expr>),
    Postfix(String, Box<Expr>),
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    Array(Vec<Expr>),
    Template(Vec<String>, Vec<String>),
    Regex(String, String),
    Object(Vec<(String, Expr)>),
    Func(Vec<String>, Vec<Stmt>),
    AsyncFunc(Vec<String>, Vec<Stmt>),
    Arrow(Vec<String>, Vec<Stmt>, bool),
    ClassExpr(String, Option<String>, Vec<ClassMember>),
    Import(Box<Expr>),
    ImportMeta,
    Spread(Box<Expr>),
    Seq(Vec<Expr>),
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
            // superclass: identifier, possibly dotted member path.
            if let Tok::Ident(_) = self.peek() {
                let mut path = self.ident_name();
                while self.eat_punct(".") { path.push('.'); path.push_str(&self.ident_name()); }
                sup = Some(path);
            }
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
            let mut getset_kind = "";
            if (self.is_ident("get") || self.is_ident("set")) && matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_))) {
                // getter/setter accessor
                is_getset = true;
                getset_kind = if self.is_ident("get") { "get" } else { "set" };
                self.pos += 1;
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
                let stored = if is_async { format!("\u{1}async\u{1}{}", mname) } else if is_getset { format!("\u{1}{}\u{1}{}", getset_kind, mname) } else { mname.clone() };
                members.push(ClassMember::Method(stored, params, body, is_static));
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
                let _ = is_decl;
                return Stmt::ForIn(vname, obj, body, is_of);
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
            let label = self.ident_name();
            self.pos += 1; // ':'
            let inner = self.stmt();
            return Stmt::Labeled(label, Box::new(inner));
        }
        if self.eat_ident("return") {
            if self.is_punct(";") || self.is_punct("}") { self.eat_punct(";"); return Stmt::Return(None); }
            let e = self.expr();
            self.eat_punct(";");
            return Stmt::Return(Some(e));
        }
        if self.eat_ident("throw") {
            let e = self.expr();
            self.eat_punct(";");
            return Stmt::Throw(e);
        }
        if self.eat_ident("break") {
            let mut lbl = None;
            if let Tok::Ident(n) = self.peek().clone() { if !self.is_punct(";") { self.pos += 1; lbl = Some(n); } }
            self.eat_punct(";");
            return Stmt::Break(lbl);
        }
        if self.eat_ident("continue") {
            let mut lbl = None;
            if let Tok::Ident(n) = self.peek().clone() { self.pos += 1; lbl = Some(n); }
            self.eat_punct(";");
            return Stmt::Continue(lbl);
        }
        if self.is_punct("{") { return Stmt::Block(self.block()); }
        let e = self.expr();
        self.eat_punct(";");
        Stmt::Expr(e)
    }
    /// Parse a destructuring pattern (`[a,b]`, `{a, b: c, ...rest}`) into
    /// (bindingName, accessKey) pairs. Nested patterns are flattened with
    /// dot-joined keys; enough for React-style hooks destructuring.
    fn encode_simple_default(&mut self) -> Option<String> {
        let e = self.assign();
        Some(match e {
            Expr::Num(n) => format!("n:{}", n),
            Expr::Str(s) => format!("s:{}", s),
            Expr::Bool(b) => format!("b:{}", if b {"1"} else {"0"}),
            Expr::Null => String::from("null"),
            Expr::Undefined => String::from("undefined"),
            Expr::Object(items) if items.is_empty() => String::from("obj"),
            Expr::Array(items) if items.is_empty() => String::from("arr"),
            _ => return None,
        })
    }
    fn binding_pattern(&mut self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        if self.eat_punct("[") {
            let mut idx = 0usize;
            while !self.is_punct("]") && *self.peek() != Tok::Eof {
                if self.eat_punct(",") { idx += 1; continue; }
                if self.eat_punct("...") {
                    let name = self.ident_name();
                    if !name.is_empty() { out.push((name, String::from("..."))); }
                } else if self.is_punct("[") || self.is_punct("{") {
                    let sub = self.binding_pattern();
                    for (n, k) in sub { out.push((n, format!("{}.{}", idx, k))); }
                } else {
                    let name = self.ident_name();
                    let mut key = idx.to_string();
                    if self.eat_punct("=") { if let Some(d) = self.encode_simple_default() { key = format!("{}\u{2}{}", key, d); } }
                    if !name.is_empty() { out.push((name, key)); }
                }
                idx += 1;
                if !self.eat_punct(",") { break; }
            }
            self.expect_punct("]");
        } else if self.eat_punct("{") {
            while !self.is_punct("}") && *self.peek() != Tok::Eof {
                if self.eat_punct(",") { continue; }
                if self.eat_punct("...") {
                    let name = self.ident_name();
                    if !name.is_empty() { out.push((name, String::from("..."))); }
                } else {
                    let key = match self.peek().clone() { Tok::Ident(x) => { self.pos += 1; x } Tok::Str(x) => { self.pos += 1; x } Tok::Num(n) => { self.pos += 1; format!("{}", n) } _ => { self.pos += 1; String::new() } };
                    if self.eat_punct(":") {
                        if self.is_punct("[") || self.is_punct("{") {
                            let sub = self.binding_pattern();
                            for (n, k) in sub { out.push((n, format!("{}.{}", key, k))); }
                        } else {
                            let name = self.ident_name();
                            let mut k = key.clone();
                            if self.eat_punct("=") { if let Some(d) = self.encode_simple_default() { k = format!("{}\u{2}{}", key, d); } }
                            if !name.is_empty() { out.push((name, k)); }
                        }
                    } else {
                        let mut k = key.clone();
                        if self.eat_punct("=") { if let Some(d) = self.encode_simple_default() { k = format!("{}\u{2}{}", key, d); } }
                        if !key.is_empty() { out.push((key.clone(), k)); }
                    }
                }
                if !self.eat_punct(",") { break; }
            }
            self.expect_punct("}");
        } else {
            let name = self.ident_name();
            let mut key = String::new();
            if self.eat_punct("=") { if let Some(d) = self.encode_simple_default() { key = format!("\u{2}{}", d); } }
            if !name.is_empty() { out.push((name, key)); }
        }
        out
    }
    fn var_decl(&mut self) -> Stmt {
        // One or more declarators: `const a = 1, b = 2, c;` (with destructuring)
        let mut decls: Vec<Stmt> = Vec::new();
        loop {
            if self.is_punct("[") || self.is_punct("{") {
                let names = self.binding_pattern();
                let init = if self.eat_punct("=") { Some(self.assign()) } else { None };
                decls.push(Stmt::Destructure(names, init));
            } else {
                let name = self.ident_name();
                let init = if self.eat_punct("=") { Some(self.assign()) } else { None };
                decls.push(Stmt::Var(name, init));
            }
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
            if self.eat_punct("...") {
                // Rest parameter: gather remaining args into an array.
                let mut n = self.ident_name();
                if n.is_empty() { n = String::from("_"); }
                out.push(format!("\u{1}rest\u{1}{}", n));
            } else if self.is_punct("[") || self.is_punct("{") {
                // Destructuring parameter: encode pattern for invoke-time binding.
                let names = self.binding_pattern();
                if self.eat_punct("=") { let _ = self.assign(); }
                let enc: Vec<String> = names.iter().map(|(n, k)| format!("{}\u{3}{}", k, n)).collect();
                out.push(format!("\u{1}pat\u{1}{}", enc.join(",")));
            } else {
                let mut n = self.ident_name();
                if self.eat_punct("=") {
                    if let Some(d) = self.encode_simple_default() { n = format!("\u{1}def\u{1}{}\u{1}{}", d, n); }
                }
                if n.is_empty() { n = String::from("_"); }
                out.push(n);
            }
            if !self.eat_punct(",") { break; }
        }
        self.expect_punct(")");
        out
    }
    fn expr(&mut self) -> Expr {
        let first = self.assign();
        if self.is_punct(",") {
            let mut items = alloc::vec![first];
            while self.eat_punct(",") { items.push(self.assign()); }
            return Expr::Seq(items);
        }
        first
    }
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
                if self.eat_punct("...") {
                    let mut n = self.ident_name();
                    if n.is_empty() { n = String::from("_"); }
                    params.push(format!("\u{1}rest\u{1}{}", n));
                } else if self.is_punct("[") || self.is_punct("{") {
                    let names = self.binding_pattern();
                    if self.eat_punct("=") { let _ = self.assign(); }
                    let enc: Vec<String> = names.iter().map(|(n, k)| format!("{}\u{3}{}", k, n)).collect();
                    params.push(format!("\u{1}pat\u{1}{}", enc.join(",")));
                } else if let Tok::Ident(n) = self.peek().clone() {
                    self.pos += 1;
                    let mut pn = n;
                    if self.eat_punct("=") { if let Some(d) = self.encode_simple_default() { pn = format!("\u{1}def\u{1}{}\u{1}{}", d, pn); } }
                    params.push(pn);
                } else { break; }
                if !self.eat_punct(",") { break; }
            }
            if !self.eat_punct(")") || !self.eat_punct("=>") { self.pos = save; return None; }
        } else { return None; }
        let body = if self.is_punct("{") { self.block() } else { alloc::vec![Stmt::Return(Some(self.assign()))] };
        Some(Expr::Arrow(params, body, is_async))
    }
    fn assign(&mut self) -> Expr {
        if let Some(f) = self.try_arrow() { return f; }
        let lhs = self.ternary();
        if let Tok::Punct(p) = self.peek().clone() {
            if ["=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>=", ">>>=", "**="].contains(&p.as_str()) {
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
        let mut l = self.bitor();
        while self.is_punct("&&") { self.pos += 1; let r = self.bitor(); l = Expr::Binary(String::from("&&"), Box::new(l), Box::new(r)); }
        l
    }
    fn bitor(&mut self) -> Expr {
        let mut l = self.bitxor();
        while self.is_punct("|") { self.pos += 1; let r = self.bitxor(); l = Expr::Binary(String::from("|"), Box::new(l), Box::new(r)); }
        l
    }
    fn bitxor(&mut self) -> Expr {
        let mut l = self.bitand();
        while self.is_punct("^") { self.pos += 1; let r = self.bitand(); l = Expr::Binary(String::from("^"), Box::new(l), Box::new(r)); }
        l
    }
    fn bitand(&mut self) -> Expr {
        let mut l = self.equality();
        while self.is_punct("&") { self.pos += 1; let r = self.equality(); l = Expr::Binary(String::from("&"), Box::new(l), Box::new(r)); }
        l
    }
    fn shift(&mut self) -> Expr {
        let mut l = self.additive();
        loop {
            let op = match self.peek() { Tok::Punct(p) if ["<<", ">>", ">>>"].contains(&p.as_str()) => p.clone(), _ => break };
            self.pos += 1;
            let r = self.additive();
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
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
        let mut l = self.shift();
        loop {
            let op = match self.peek() {
                Tok::Punct(p) if ["<", ">", "<=", ">="].contains(&p.as_str()) => p.clone(),
                Tok::Ident(k) if k == "instanceof" || k == "in" => k.clone(),
                _ => break,
            };
            self.pos += 1;
            let r = self.shift();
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
            if ["!", "-", "+", "++", "--", "~"].contains(&p.as_str()) {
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
            } else if self.eat_punct("?.") {
                if self.eat_punct("(") {
                    let mut args = Vec::new();
                    while !self.is_punct(")") && *self.peek() != Tok::Eof {
                        if self.eat_punct("...") { let a = self.assign(); args.push(Expr::Spread(Box::new(a))); }
                        else { args.push(self.assign()); }
                        if !self.eat_punct(",") { break; }
                    }
                    self.expect_punct(")");
                    e = Expr::OptCall(Box::new(e), args);
                } else if self.eat_punct("[") {
                    let idx = self.expr();
                    self.expect_punct("]");
                    e = Expr::OptMember(Box::new(e), String::from("[]"));
                    let _ = idx;
                } else {
                    let name = self.ident_name();
                    e = Expr::OptMember(Box::new(e), name);
                }
            } else if self.eat_punct("[") {
                let idx = self.expr();
                self.expect_punct("]");
                e = Expr::Index(Box::new(e), Box::new(idx));
            } else if self.eat_punct("(") {
                let mut args = Vec::new();
                while !self.is_punct(")") && *self.peek() != Tok::Eof {
                    if self.eat_punct("...") { let a = self.assign(); args.push(Expr::Spread(Box::new(a))); }
                    else { args.push(self.assign()); }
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
            Tok::Template(parts, exprs) => Expr::Template(parts, exprs),
            Tok::Ident(s) => match s.as_str() {
                "true" => Expr::Bool(true),
                "false" => Expr::Bool(false),
                "null" => Expr::Null,
                "undefined" => Expr::Undefined,
                "this" => Expr::This,
                "import" => {
                    if self.eat_punct("(") {
                        let arg = self.assign();
                        self.expect_punct(")");
                        Expr::Import(Box::new(arg))
                    } else if self.eat_punct(".") {
                        let _ = self.ident_name();
                        Expr::ImportMeta
                    } else { Expr::Ident(s) }
                }
                "class" => {
                    let st = self.parse_class();
                    if let Stmt::ClassDecl(name, sup, members) = st { Expr::ClassExpr(name, sup, members) } else { Expr::Undefined }
                }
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
                    if self.eat_punct("...") { let e = self.assign(); items.push(Expr::Spread(Box::new(e))); }
                    else { items.push(self.assign()); }
                    if !self.eat_punct(",") { break; }
                }
                self.expect_punct("]");
                Expr::Array(items)
            }
            Tok::Punct(p) if p == "{" => {
                let mut items = Vec::new();
                while !self.is_punct("}") && *self.peek() != Tok::Eof {
                    if self.eat_punct(",") { continue; }
                    // Spread `...expr`: record as a special item merged at eval.
                    if self.eat_punct("...") { let e = self.assign(); items.push((String::from("\u{1}spread"), e)); if !self.eat_punct(",") { break; } continue; }
                    // getter/setter: `get name() {}` / `set name(v) {}`
                    if (self.is_ident("get") || self.is_ident("set")) && matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_)) | Some(Tok::Str(_))) {
                        let kind = self.ident_name();
                        let k = self.ident_name();
                        let params = self.params();
                        let body = self.block();
                        // Represent accessor as a function stored under the property name.
                        items.push((k, Expr::Func(params, body)));
                        let _ = kind;
                        if !self.eat_punct(",") { break; }
                        continue;
                    }
                    // async method: `async name() {}`
                    let mut is_async_m = false;
                    if self.is_ident("async") && matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_))) {
                        is_async_m = true; self.pos += 1;
                    }
                    let k = if self.is_punct("[") {
                        // computed key: skip to matching ']'
                        let mut d = 0; let mut nm = String::new();
                        loop {
                            match self.next() {
                                Tok::Punct(p) if p == "[" => d += 1,
                                Tok::Punct(p) if p == "]" => { d -= 1; if d == 0 { break; } }
                                Tok::Eof => break,
                                t => if d == 1 { nm = match t { Tok::Ident(x) => x, Tok::Str(x) => x, Tok::Num(n) => format!("{}", n), _ => String::new() }; },
                            }
                        }
                        nm
                    } else {
                        match self.next() { Tok::Ident(s) => s, Tok::Str(s) => s, Tok::Num(n) => format!("{}", n), Tok::Punct(p) if p == "}" => break, _ => break }
                    };
                    let v = if self.eat_punct(":") {
                        self.assign()
                    } else if self.is_punct("(") {
                        // shorthand method: `name(params) { body }`
                        let params = self.params();
                        let body = self.block();
                        if is_async_m { Expr::AsyncFunc(params, body) } else { Expr::Func(params, body) }
                    } else {
                        Expr::Ident(k.clone())
                    };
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

enum Flow { Normal(JsVal), Return(JsVal), Break(Option<String>), Continue(Option<String>) }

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
    /// Web storage (localStorage/sessionStorage) backing map.
    pub storage: BTreeMap<String, String>,
    /// Per-function `prototype` objects (keyed by Func Rc pointer).
    pub func_protos: BTreeMap<usize, JsVal>,
    /// document.cookie string.
    pub cookies: String,
    /// Bound functions: wrapper Func pointer -> (target, this_val, bound_args).
    pub bound_funcs: BTreeMap<usize, (JsVal, JsVal, Vec<JsVal>)>,
    /// Native namespace methods captured with their receiver object
    /// (`var assign = Object.assign; assign(...)`).
    pub native_receivers: BTreeMap<usize, JsVal>,
    /// Canonical wrapper objects for DOM node ids so that
    /// `document.getElementById("x") === root` holds (React relies on
    /// `container === stateNode`).
    pub node_refs: RefCell<BTreeMap<usize, JsVal>>,
    /// Class constructor metadata keyed by the constructor Func pointer.
    pub class_defs: BTreeMap<usize, ClassDef>,
    /// Static members of classes keyed by constructor Func pointer.
    pub class_statics: BTreeMap<usize, BTreeMap<String, JsVal>>,
    /// Properties assigned on the `window` object (window.__x = ...).
    pub window_props: BTreeMap<String, JsVal>,
    /// Asset path of the module currently evaluating (import.meta.url, import()).
    pub current_module: Option<String>,
    /// Modules already loaded/evaluated (prevents re-evaluation on cycles and dynamic imports).
    pub loaded_modules: Vec<String>,
    /// Last module asset path loaded (fallback base for dynamic import() from callbacks).
    pub last_module_path: Option<String>,
    /// window.addEventListener listeners: (type, callback).
    pub window_listeners: Vec<(String, JsVal)>,
    /// Interned Symbol.for() values keyed by description.
    pub symbol_intern: BTreeMap<String, JsVal>,
    /// Counter for unique Symbol(desc) identities.
    pub symbol_seq: u64,
    /// Promise .then/.catch callbacks deferred while a module body is still
    /// evaluating (microtask semantics): (ok, err, next, value, rejected).
    pub pending_thens: Vec<(JsVal, JsVal, JsVal, JsVal, bool)>,
}

#[derive(Clone)]
pub struct ClassDef {
    pub super_ctor: Option<JsVal>,
    pub fields: Vec<(String, Option<Expr>)>,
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
    /// Set by run_program when the last statement executed was an explicit return.
    pub last_returned: bool,
    /// JS thrown value for the in-flight VmError::Fatal(JS_THROW marker).
    pub pending_throw: Option<JsVal>,
    /// Function name call stack (diagnostics).
    pub call_stack: Vec<String>,
    /// Label attached to the loop/switch about to execute (for labeled break/continue).
    pub loop_label: Option<String>,
    /// Asset path of the module currently executing (for import.meta.url / import()).
    pub current_module: Option<String>,
}

impl<'a, 'h> Interp<'a, 'h> {
    fn wrap_node(&self, id: usize) -> JsVal {
        if let Some(v) = self.state.node_refs.borrow().get(&id) { return v.clone(); }
        let v = obj(ObjKind::Node { kind: NodeKind::Element, tag: String::from("\u{1}ref"), attrs: BTreeMap::new(), children: Vec::new(), parent: usize::MAX, text: format!("\u{1}node{}", id) });
        self.state.node_refs.borrow_mut().insert(id, v.clone());
        v
    }
    fn hoist_vars(stmts: &[Stmt], env: &Env) {
        for s in stmts { Self::hoist_stmt(s, env); }
    }
    fn hoist_stmt(s: &Stmt, env: &Env) {
        match s {
            Stmt::Var(name, _) => { if !env.has_own(name) { env.declare(name, JsVal::Undefined); } }
            Stmt::Block(b) => Self::hoist_vars(b, env),
            Stmt::If(_, t, e) => { Self::hoist_vars(t, env); Self::hoist_vars(e, env); }
            Stmt::While(_, b) | Stmt::DoWhile(b, _) | Stmt::ForIn(_, _, b, _) => Self::hoist_vars(b, env),
            Stmt::For(init, _, _, b) => { Self::hoist_stmt(init, env); Self::hoist_vars(b, env); }
            Stmt::Switch(_, cases, d) => {
                for (_, b) in cases { Self::hoist_vars(b, env); }
                if let Some(b) = d { Self::hoist_vars(b, env); }
            }
            Stmt::Try(b, c, f) => {
                Self::hoist_vars(b, env);
                if let Some((_, cb)) = c { Self::hoist_vars(cb, env); }
                if let Some(fb) = f { Self::hoist_vars(fb, env); }
            }
            Stmt::Labeled(_, inner) => Self::hoist_stmt(inner, env),
            _ => {}
        }
    }
    fn run_program(&mut self, stmts: &[Stmt]) -> Result<JsVal, VmError> {
        let mut last = JsVal::Undefined;
        let top = self.depth == 0;
        let mut idx = 0usize;
        self.last_returned = false;
        for s in stmts {
            match self.exec(s)? {
                Flow::Normal(v) => { last = v; self.last_returned = false; }
                Flow::Return(v) => {
                    self.last_returned = true;
                    if top { last = v; }
                    else { return Ok(v); }
                }
                Flow::Break(_) | Flow::Continue(_) => { if !top { break; } }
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
            Stmt::Destructure(names, init) => {
                let v = match init { Some(e) => self.eval(e)?, None => JsVal::Undefined };
                for (name, key) in names {
                    let mut cur = v.clone();
                    if key == "..." {
                        // rest: keep the source value
                    } else if !key.is_empty() {
                        // Optional default encoded as key\x02<default>.
                        let mut kit = key.splitn(2, '\u{2}');
                        let path = kit.next().unwrap_or("");
                        let def = kit.next();
                        for part in path.split('.') {
                            cur = self.get_prop(&cur, part).unwrap_or(JsVal::Undefined);
                        }
                        if cur.is_nullish() {
                            if let Some(d) = def { cur = self.decode_default(d); }
                        }
                    }
                    self.state.env.declare(name, cur);
                }
                Ok(Flow::Normal(JsVal::Undefined))
            }
            Stmt::FuncDecl(name, params, body) => {
                let (plain, is_async) = if let Some(rest) = name.strip_prefix("\u{1}async\u{1}") { (String::from(rest), true) } else { (name.clone(), false) };
                let f = JsVal::Func(Rc::new(Func { name: plain.clone(), params: params.clone(), body: body.clone(), env: self.state.env.clone(), is_async }));
                self.state.env.declare(&plain, f);
                Ok(Flow::Normal(JsVal::Undefined))
            }
            Stmt::ClassDecl(name, sup, members) => {
                let cv = self.make_class(name, sup.clone(), members.clone())?;
                if !name.is_empty() { self.state.env.declare(name, cv.clone()); }
                Ok(Flow::Normal(cv))
            }
            Stmt::Expr(e) => Ok(Flow::Normal(self.eval(e)?)),
            Stmt::If(c, t, e) => {
                if self.eval(c)?.truthy() { self.run_block(t) } else { self.run_block(e) }
            }
            Stmt::While(c, body) => {
                let mut iters = 0;
                loop {
                    if !self.eval(c)?.truthy() { break; }
                    iters += 1; if iters > 5_000 { break; }
                    match self.run_block(body)? {
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Break(lbl) => { if lbl.is_none() { break; } return Ok(Flow::Break(lbl)); }
                        Flow::Continue(lbl) => { if !self.label_matches(&lbl) { return Ok(Flow::Continue(lbl)); } }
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
                        Flow::Break(lbl) => { if lbl.is_none() { break; } return Ok(Flow::Break(lbl)); }
                        Flow::Continue(lbl) => { if !self.label_matches(&lbl) { return Ok(Flow::Continue(lbl)); } }
                        _ => {}
                    }
                    if let Some(i) = inc { self.eval(i)?; }
                }
                Ok(Flow::Normal(JsVal::Undefined))
            }
            Stmt::ForIn(vname, obj_expr, body, is_of) => {
                let ov = self.eval(obj_expr)?;
                let mut keys: Vec<JsVal> = Vec::new();
                if *is_of {
                    match &ov {
                        JsVal::Obj(o) => match &o.borrow().kind {
                            ObjKind::Array(a) => { for v in a { keys.push(v.clone()); } }
                            ObjKind::Plain(m) => {
                                // Map/Set iterables
                                if let Some(JsVal::Obj(so)) = m.get("__items") {
                                    if let ObjKind::Array(a) = &so.borrow().kind { for v in a { keys.push(v.clone()); } }
                                } else if let Some(JsVal::Obj(mo)) = m.get("__entries") {
                                    if let ObjKind::Array(a) = &mo.borrow().kind { for v in a { keys.push(v.clone()); } }
                                } else { for k in m.keys() { keys.push(JsVal::Str(k.clone())); } }
                            }
                            ObjKind::Node { children, .. } => {
                                let ids = children.clone();
                                for c in ids { keys.push(self.wrap_node(c)); }
                            }
                            _ => {}
                        },
                        JsVal::Str(s) => { for c in s.chars() { keys.push(JsVal::Str(c.to_string())); } }
                        _ => {}
                    }
                } else {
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
                }
                let mut iters = 0;
                for k in keys {
                    iters += 1; if iters > 5_000 { break; }
                    self.state.env.set(vname, k);
                    match self.run_block(body)? {
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Break(lbl) => { if lbl.is_none() { break; } return Ok(Flow::Break(lbl)); }
                        Flow::Continue(lbl) => { if !self.label_matches(&lbl) { return Ok(Flow::Continue(lbl)); } }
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
                        Flow::Break(lbl) => { if lbl.is_none() { break; } return Ok(Flow::Break(lbl)); }
                        Flow::Continue(lbl) => { if !self.label_matches(&lbl) { return Ok(Flow::Continue(lbl)); } }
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
                            Flow::Normal(_) => {}
                            Flow::Return(v) => return Ok(Flow::Return(v)),
                            Flow::Break(lbl) => { if lbl.is_none() { return Ok(Flow::Normal(JsVal::Undefined)); } return Ok(Flow::Break(lbl)); }
                            Flow::Continue(lbl) => return Ok(Flow::Continue(lbl)),
                        }
                    }
                    if let Some(db) = default_body {
                        match self.run_block(db)? {
                            Flow::Normal(_) => {}
                            Flow::Return(v) => return Ok(Flow::Return(v)),
                            Flow::Break(lbl) => { if lbl.is_none() { return Ok(Flow::Normal(JsVal::Undefined)); } return Ok(Flow::Break(lbl)); }
                            Flow::Continue(lbl) => return Ok(Flow::Continue(lbl)),
                        }
                    }
                } else if let Some(db) = default_body {
                    match self.run_block(db)? {
                        Flow::Normal(_) => {}
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Break(lbl) => { if self.label_matches(&lbl) { return Ok(Flow::Normal(JsVal::Undefined)); } return Ok(Flow::Break(lbl)); }
                        Flow::Continue(lbl) => return Ok(Flow::Continue(lbl)),
                    }
                }
                Ok(Flow::Normal(JsVal::Undefined))
            }
            Stmt::Try(body, catch, fin) => {
                let r = self.run_block(body);
                let out = match r {
                    Ok(f) => Ok(f),
                    Err(e) => {
                        if let Some((cname, cbody)) = catch {
                            let ev = if let Some(v) = self.pending_throw.take() { v } else {
                                let mut m = BTreeMap::new();
                                let msg = match &e { VmError::Fatal(m) => m.clone(), VmError::Throw(r) => format!("Error(ref {})", r) };
                                m.insert(String::from("message"), JsVal::Str(msg));
                                m.insert(String::from("name"), JsVal::Str(String::from("Error")));
                                obj(ObjKind::Plain(m))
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
            Stmt::Throw(e) => {
                let v = self.eval(e)?;
                self.pending_throw = Some(v);
                Err(VmError::Fatal(String::from("js-throw")))
            }
            Stmt::Block(b) => self.run_block(b),
            Stmt::Break(lbl) => Ok(Flow::Break(lbl.clone())),
            Stmt::Continue(lbl) => Ok(Flow::Continue(lbl.clone())),
            Stmt::Labeled(label, inner) => {
                let prev = self.loop_label.replace(label.clone());
                let r = self.exec(inner);
                self.loop_label = prev;
                match r? {
                    Flow::Break(Some(l)) if &l == label => Ok(Flow::Normal(JsVal::Undefined)),
                    Flow::Break(None) => Ok(Flow::Normal(JsVal::Undefined)),
                    other => Ok(other),
                }
            }
        }
    }
    fn label_matches(&self, lbl: &Option<String>) -> bool {
        match lbl { None => true, Some(l) => self.loop_label.as_deref() == Some(l.as_str()) }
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
    /// Iterable-to-Vec helper used by spread (`[...x]`, `f(...x)`), Array.from, etc.
    fn iter_values(&mut self, v: &JsVal) -> Vec<JsVal> {
        match v {
            JsVal::Obj(o) => match &o.borrow().kind {
                ObjKind::Array(a) => a.clone(),
                ObjKind::Plain(m) => {
                    if let Some(JsVal::Obj(mo)) = m.get("__entries") {
                        if let ObjKind::Array(a) = &mo.borrow().kind { return a.clone(); }
                    }
                    if let Some(JsVal::Obj(so)) = m.get("__items") {
                        if let ObjKind::Array(a) = &so.borrow().kind { return a.clone(); }
                    }
                    // Map/Set/array-like: prefer explicit iterator result if present
                    if let Some(JsVal::Obj(it)) = m.get("__iter") { if let ObjKind::Array(a) = &it.borrow().kind { return a.clone(); } }
                    Vec::new()
                }
                ObjKind::Node { children, .. } => children.iter().map(|c| self.wrap_node(*c)).collect(),
                _ => Vec::new(),
            },
            JsVal::Str(s) => s.chars().map(|c| JsVal::Str(c.to_string())).collect(),
            _ => Vec::new(),
        }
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
            Expr::Spread(inner) => self.eval(inner),
            Expr::Seq(items) => {
                let mut last = JsVal::Undefined;
                for i in items { last = self.eval(i)?; }
                Ok(last)
            }
            Expr::Template(parts, exprs) => {
                let mut out = String::new();
                for (i, part) in parts.iter().enumerate() {
                    out.push_str(part);
                    if let Some(src) = exprs.get(i) {
                        let mut toks = lex(src);
                        let mut p = Parser { toks: core::mem::take(&mut toks), pos: 0 };
                        let e = p.expr();
                        let v = self.eval(&e)?;
                        out.push_str(&v.to_str());
                    }
                }
                Ok(JsVal::Str(out))
            }
            Expr::Array(items) => {
                let mut a = Vec::new();
                for i in items {
                    if let Expr::Spread(inner) = i {
                        let v = self.eval(inner)?;
                        for x in self.iter_values(&v) { a.push(x); }
                    } else { a.push(self.eval(i)?); }
                }
                Ok(obj(ObjKind::Array(a)))
            }
            Expr::Object(items) => {
                let mut m = BTreeMap::new();
                for (k, v) in items {
                    if k == "\u{1}spread" {
                        let vv = self.eval(v)?;
                        if let JsVal::Obj(o) = &vv {
                            if let ObjKind::Plain(sp) = &o.borrow().kind {
                                for (sk, sv) in sp { m.insert(sk.clone(), sv.clone()); }
                            }
                        }
                    } else {
                        let vv = self.eval(v)?;
                        m.insert(k.clone(), vv);
                    }
                }
                        Ok(obj(ObjKind::Plain(m)))
            }
            Expr::ClassExpr(name, sup, members) => self.make_class(name, sup.clone(), members.clone()),
            Expr::ImportMeta => {
                let url = self.state.current_module.clone().map(|p| format!("https://localhost/{}", p.trim_start_matches("public/"))).unwrap_or_else(|| String::from("https://localhost/"));
                let mut m = BTreeMap::new();
                m.insert(String::from("url"), JsVal::Str(url));
                Ok(obj(ObjKind::Plain(m)))
            }
            Expr::Import(spec) => {
                let s = self.eval(spec)?.to_str();
                let base = self.state.current_module.clone().or_else(|| self.state.last_module_path.clone()).unwrap_or_else(|| String::from("public/index.html"));
                let dep = if s.starts_with("./") || s.starts_with("../") { resolve_relative(&base, &s) } else if s.starts_with('/') { format!("public{}", s) } else { resolve_relative(&base, &format!("./{}", s)) };
                // Load the chunk module synchronously into the module table.
                if !self.state.modules.contains_key(&dep) {
                    let mut visited = Vec::new();
                    load_module(self.vm, self.state, &BTreeMap::new(), &dep, &mut visited, 0);
                }
                let ns = self.state.modules.get(&dep).cloned().unwrap_or_else(|| obj(ObjKind::Plain(BTreeMap::new())));
                Ok(promise_val(ns))
            }
            Expr::Func(params, body) => Ok(JsVal::Func(Rc::new(Func { name: String::from("anonymous"), params: params.clone(), body: body.clone(), env: self.state.env.clone(), is_async: false }))),
            Expr::Arrow(params, body, is_async) => Ok(JsVal::Func(Rc::new(Func { name: String::from("\u{1}arrow\u{1}"), params: params.clone(), body: body.clone(), env: self.state.env.clone(), is_async: *is_async }))),
            Expr::AsyncFunc(params, body) => Ok(JsVal::Func(Rc::new(Func { name: String::from("anonymous"), params: params.clone(), body: body.clone(), env: self.state.env.clone(), is_async: true }))),
            Expr::Member(base, name) => {
                let b = self.eval(base)?;
                self.get_prop(&b, name)
            }
            Expr::OptMember(base, name) => {
                let b = self.eval(base)?;
                if b.is_nullish() { return Ok(JsVal::Undefined); }
                self.get_prop(&b, name)
            }
            Expr::OptCall(callee, args) => {
                let f = self.eval(callee)?;
                if f.is_nullish() { return Ok(JsVal::Undefined); }
                let mut vals = Vec::new();
                for a in args {
                    if let Expr::Spread(inner) = a {
                        let v = self.eval(inner)?;
                        for x in self.iter_values(&v) { vals.push(x); }
                    } else { vals.push(self.eval(a)?); }
                }
                // Optional call preserves receiver for method calls: `obj.m?.()`.
                let recv = match &**callee { Expr::Member(b, _) | Expr::OptMember(b, _) => self.eval(b).ok(), _ => None };
                self.invoke(f, recv, String::new(), vals)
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
                    JsVal::Str(sv) => {
                        // String indexing: `"abc"[0]` -> "a" (React builds event
                        // names with `name[0].toUpperCase() + name.slice(1)`).
                        let n = i.to_num();
                        if n >= 0.0 {
                            if let Some(ch) = sv.chars().nth(n as usize) { return Ok(JsVal::Str(ch.to_string())); }
                        }
                        return Ok(JsVal::Undefined);
                    }
                    _ => {}
                }
                self.get_prop(&b, &i.to_str())
            }
            Expr::Assign(lhs, op, rhs) => {
                let r = self.eval(rhs)?;
                let v = if op == "=" { r } else {
                    let cur = self.eval(lhs)?;
                    let bop = &op[..op.len() - 1];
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
                    "~" => Ok(JsVal::Num((!(self.eval(inner)?.to_num() as i64)) as f64)),
                    "typeof" => {
                        if let Expr::Ident(n) = &**inner {
                            if self.state.env.get(n).is_none() && matches!(n.as_str(), "queueMicrotask" | "setTimeout" | "setInterval" | "clearTimeout" | "clearInterval" | "requestAnimationFrame" | "cancelAnimationFrame" | "setImmediate" | "requestIdleCallback" | "parseInt" | "parseFloat" | "isNaN" | "encodeURIComponent" | "decodeURIComponent" | "alert" | "confirm" | "prompt") {
                                return Ok(JsVal::Str(String::from("function")));
                            }
                        }
                        let v = self.eval(inner)?;
                        let t = match v { JsVal::Undefined => "undefined", JsVal::Null => "object", JsVal::Bool(_) => "boolean", JsVal::Num(_) => "number", JsVal::Str(_) => "string", JsVal::Sym(_) => "symbol", JsVal::Sym(_) => "symbol", JsVal::Func(_) => "function", JsVal::Obj(_) => "object" };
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
                for a in args {
                    if let Expr::Spread(inner) = a {
                        let v = self.eval(inner)?;
                        for x in self.iter_values(&v) { vals.push(x); }
                    } else { vals.push(self.eval(a)?); }
                }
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
                        let opts = vals.get(1).cloned().unwrap_or(JsVal::Undefined);
                        let mut m = BTreeMap::new();
                        m.insert(String::from("type"), JsVal::Str(ty));
                        m.insert(String::from("detail"), vals.get(1).cloned().unwrap_or(JsVal::Undefined));
                        if let JsVal::Obj(o) = opts { if let ObjKind::Plain(om) = &o.borrow().kind {
                            if let Some(d) = om.get("detail") { m.insert(String::from("detail"), d.clone()); }
                            if let Some(c) = om.get("cancelable") { m.insert(String::from("cancelable"), c.clone()); }
                            if let Some(b) = om.get("bubbles") { m.insert(String::from("bubbles"), b.clone()); }
                        } }
                        m.insert(String::from("defaultPrevented"), JsVal::Bool(false));
                        m.insert(String::from("cancelable"), m.get("cancelable").cloned().unwrap_or(JsVal::Bool(false)));
                        m.insert(String::from("preventDefault"), JsVal::Func(Rc::new(Func { name: String::from("\u{1}ev\u{1}preventDefault"), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false })));
                        m.insert(String::from("stopPropagation"), JsVal::Func(Rc::new(Func { name: String::from("\u{1}ev\u{1}stopPropagation"), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false })));
                        m.insert(String::from("\u{1}event"), JsVal::Bool(true));
                        Ok(obj(ObjKind::Plain(m)))
                    }
                    "URL" => {
                        let rel = vals.get(0).map(|v| v.to_str()).unwrap_or_default();
                        let base = vals.get(1).map(|v| v.to_str()).unwrap_or_else(|| String::from("https://localhost/"));
                        let href = if rel.starts_with("http://") || rel.starts_with("https://") { rel.clone() }
                            else if rel.starts_with('/') { format!("{}{}", base.trim_end_matches('/').split("://").take(1).collect::<String>(), rel) }
                            else { format!("{}/{}", base.trim_end_matches('/'), rel.trim_start_matches("./")) };
                        let mut m = BTreeMap::new();
                        m.insert(String::from("href"), JsVal::Str(href.clone()));
                        m.insert(String::from("protocol"), JsVal::Str(String::from("https:")));
                        m.insert(String::from("host"), JsVal::Str(String::from("localhost")));
                        m.insert(String::from("pathname"), JsVal::Str(href.split("://").nth(1).and_then(|x| x.find('/').map(|i| x[i..].to_string())).unwrap_or_else(|| String::from("/"))));
                        m.insert(String::from("toString"), JsVal::Func(Rc::new(Func { name: String::from("toString"), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false })));
                        return Ok(obj(ObjKind::Plain(m)));
                    }
                    "MessageChannel" => {
                        let onmessage = obj(ObjKind::Plain(BTreeMap::new()));
                        let port1 = obj(ObjKind::Plain({
                            let mut m = BTreeMap::new();
                            m.insert(String::from("onmessage"), JsVal::Null);
                            m.insert(String::from("__port1"), onmessage.clone());
                            m
                        }));
                        let port2 = obj(ObjKind::Plain({
                            let mut m = BTreeMap::new();
                            m.insert(String::from("__port_of"), port1.clone());
                            m
                        }));
                        let mut m = BTreeMap::new();
                        m.insert(String::from("port1"), port1);
                        m.insert(String::from("port2"), port2);
                        return Ok(obj(ObjKind::Plain(m)));
                    }
                    "MutationObserver" => {
                        let cb = vals.get(0).cloned().unwrap_or(JsVal::Undefined);
                        let m = obj(ObjKind::Plain({
                            let mut m = BTreeMap::new();
                            m.insert(String::from("__mo"), JsVal::Bool(true));
                            m.insert(String::from("cb"), cb);
                            m
                        }));
                        return Ok(m);
                    }
                    "Proxy" => {
                        let target = vals.get(0).cloned().unwrap_or_else(|| obj(ObjKind::Plain(BTreeMap::new())));
                        let handler = vals.get(1).cloned().unwrap_or_else(|| obj(ObjKind::Plain(BTreeMap::new())));
                        let mut m = BTreeMap::new();
                        m.insert(String::from("__proxy_target"), target);
                        m.insert(String::from("__proxy_handler"), handler);
                        return Ok(obj(ObjKind::Plain(m)));
                    }
                    "Map" | "WeakMap" => {
                        let mut m = BTreeMap::new();
                        m.insert(String::from("__map"), JsVal::Bool(true));
                        m.insert(String::from("__entries"), obj(ObjKind::Array(Vec::new())));
                        m.insert(String::from("size"), JsVal::Num(0.0));
                        let map = obj(ObjKind::Plain(m));
                        // Iterable constructor argument: [[k,v], ...] or another Map.
                        if let Some(init) = vals.get(0).cloned() {
                            self.init_map_set(&map, &init, true)?;
                        }
                        return Ok(map);
                    }
                    "Set" | "WeakSet" => {
                        let mut m = BTreeMap::new();
                        m.insert(String::from("__set"), JsVal::Bool(true));
                        m.insert(String::from("__items"), obj(ObjKind::Array(Vec::new())));
                        m.insert(String::from("size"), JsVal::Num(0.0));
                        let set = obj(ObjKind::Plain(m));
                        if let Some(init) = vals.get(0).cloned() {
                            self.init_map_set(&set, &init, false)?;
                        }
                        return Ok(set);
                    }
                    "Array" => Ok(obj(ObjKind::Array(Vec::new()))),
                    _ => {
                        // User-defined class: `new C(args)`.
                        let ctor_val = match &**callee { Expr::Ident(n) => self.state.env.get(n), Expr::Member(b, m) => { let bv = self.eval(b)?; self.get_prop(&bv, m).ok() }, _ => None };
                        if let Some(JsVal::Obj(co)) = ctor_val {
                            let methods = if let ObjKind::Plain(pm) = &co.borrow().kind { pm.clone() } else { BTreeMap::new() };
                            if matches!(methods.get("__class"), Some(JsVal::Bool(true))) {
                                let inst = obj(ObjKind::Plain(BTreeMap::new()));
                                let proto_props: BTreeMap<String, JsVal> = match methods.get("prototype") {
                                    Some(JsVal::Obj(po)) => match &po.borrow().kind { ObjKind::Plain(pm) => pm.clone(), _ => BTreeMap::new() },
                                    _ => BTreeMap::new(),
                                };
                                if let JsVal::Obj(io) = &inst {
                                    if let ObjKind::Plain(ref mut im) = io.borrow_mut().kind {
                                        for (k, v) in &proto_props { im.insert(k.clone(), v.clone()); }
                                        for (k, v) in &methods {
                                            if k != "__class" && k != "__super" && k != "constructor" && k != "prototype" { im.insert(k.clone(), v.clone()); }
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
                        // Function / class used as a constructor: `new F(args)`.
                        let ctor_val = match &**callee { Expr::Ident(n) => self.state.env.get(n), Expr::Member(b, m) => { let bv = self.eval(b)?; self.get_prop(&bv, m).ok() }, _ => None };
                        if let Some(JsVal::Func(f)) = ctor_val {
                            let key = Rc::as_ptr(&f) as usize;
                            let proto = self.state.func_protos.get(&key).cloned().unwrap_or_else(|| obj(ObjKind::Plain(BTreeMap::new())));
                            let inst = obj(ObjKind::Plain(BTreeMap::new()));
                            if let JsVal::Obj(io) = &inst {
                                if let ObjKind::Plain(ref mut im) = io.borrow_mut().kind { im.insert(String::from("__proto__"), proto.clone()); }
                            }
                            if let Some(def) = self.state.class_defs.get(&key).cloned() {
                                // Super constructor chain first (unless the subclass
                                // constructor explicitly calls super()).
                                if let Some(JsVal::Func(sf)) = &def.super_ctor {
                                    let skey = Rc::as_ptr(sf) as usize;
                                    if let Some(sdef) = self.state.class_defs.get(&skey).cloned() {
                                        self.init_class_fields(&inst, &sdef)?;
                                        let sargs = if f.body.is_empty() { vals.clone() } else { Vec::new() };
                                        let _ = self.invoke(JsVal::Func(sf.clone()), Some(inst.clone()), String::from("constructor"), sargs)?;
                                    }
                                }
                                self.init_class_fields(&inst, &def)?;
                            }
                            let rv = self.invoke(JsVal::Func(f.clone()), Some(inst.clone()), String::from("constructor"), vals)?;
                            if self.last_returned && matches!(rv, JsVal::Obj(_) | JsVal::Func(_)) { return Ok(rv); }
                            return Ok(inst);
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
            "**" => Ok(JsVal::Num(crate::mathutil::pow(l.to_num(), r.to_num()))),
            "instanceof" => {
                // Walk the prototype chain of the left-hand object.
                let mut cur = if let JsVal::Obj(o) = &l {
                    let b = o.borrow();
                    match &b.kind { ObjKind::Plain(m) => m.get("__proto__").cloned(), _ => None }
                } else { None };
                let target = if let JsVal::Func(rf) = &r {
                    let k = Rc::as_ptr(rf) as usize;
                    self.state.func_protos.get(&k).cloned()
                } else { None };
                let mut guard = 0;
                while let Some(v) = cur {
                    guard += 1; if guard > 32 { break; }
                    if let Some(JsVal::Obj(t)) = &target {
                        if let JsVal::Obj(c) = &v {
                            if Rc::ptr_eq(c, t) { return Ok(JsVal::Bool(true)); }
                        }
                    }
                    cur = if let JsVal::Obj(o) = &v {
                        let b = o.borrow();
                        match &b.kind { ObjKind::Plain(m) => m.get("__proto__").cloned(), _ => None }
                    } else { None };
                }
                Ok(JsVal::Bool(false))
            }
            "in" => {
                let key = l.to_str();
                if let JsVal::Obj(o) = &r {
                    let b = o.borrow();
                    if let ObjKind::Plain(m) = &b.kind {
                        let mut cur = Some(JsVal::Obj(o.clone()));
                        let mut guard = 0;
                        while let Some(JsVal::Obj(co)) = cur {
                            guard += 1; if guard > 32 { break; }
                            let bb = co.borrow();
                            if let ObjKind::Plain(mm) = &bb.kind {
                                if mm.contains_key(&key) { return Ok(JsVal::Bool(true)); }
                                cur = mm.get("__proto__").cloned();
                            } else { break; }
                        }
                    }
                }
                Ok(JsVal::Bool(false))
            }
            "&" => Ok(JsVal::Num(((l.to_num() as i64) & (r.to_num() as i64)) as f64)),
            "|" => Ok(JsVal::Num(((l.to_num() as i64) | (r.to_num() as i64)) as f64)),
            "^" => Ok(JsVal::Num(((l.to_num() as i64) ^ (r.to_num() as i64)) as f64)),
            "<<" => Ok(JsVal::Num(((l.to_num() as i64) << ((r.to_num() as u32) & 63)) as f64)),
            ">>" => Ok(JsVal::Num(((l.to_num() as i64) >> ((r.to_num() as u32) & 63)) as f64)),
            ">>>" => Ok(JsVal::Num((((l.to_num() as i64) as u32) >> ((r.to_num() as u32) & 31)) as f64)),
            "==" | "===" => {
                let eq = match (&l, &r) {
                    (JsVal::Sym(a), JsVal::Sym(b)) => a == b,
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
                    (JsVal::Sym(a), JsVal::Sym(b)) => a == b,
                    (JsVal::Str(a), JsVal::Str(b)) => a == b,
                    (JsVal::Num(a), JsVal::Num(b)) => a == b,
                    (JsVal::Bool(a), JsVal::Bool(b)) => a == b,
                    (JsVal::Null, JsVal::Null) | (JsVal::Undefined, JsVal::Undefined) => true,
                    (JsVal::Null, JsVal::Undefined) | (JsVal::Undefined, JsVal::Null) => op == "!=",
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
            Expr::Member(base, m) | Expr::OptMember(base, m) => {
                let optional = matches!(callee, Expr::OptMember(_, _));
                if matches!(&**base, Expr::Ident(n) if n == "super") {
                    let this_val = self.state.env.get("this");
                    let super_ctor: Option<JsVal> = self.state.env.get("__class_ctor").and_then(|cv| match cv {
                        JsVal::Func(cf) => { let k = Rc::as_ptr(&cf) as usize; self.state.class_defs.get(&k).and_then(|d| d.super_ctor.clone()) }
                        _ => None,
                    });
                    let mut method = JsVal::Undefined;
                    if let Some(JsVal::Func(sf)) = &super_ctor {
                        let k = Rc::as_ptr(sf) as usize;
                        if let Some(JsVal::Obj(po)) = self.state.func_protos.get(&k) {
                            method = self.get_prop(&JsVal::Obj(po.clone()), m)?;
                        }
                    }
                    let mut vals = Vec::new();
                    for a in args {
                        if let Expr::Spread(inner) = a {
                            let v = self.eval(inner)?;
                            if let JsVal::Obj(o) = &v { if let ObjKind::Array(arr) = &o.borrow().kind { for x in arr { vals.push(x.clone()); } } }
                        } else { vals.push(self.eval(a)?); }
                    }
                    return self.invoke(method, this_val, m.clone(), vals);
                }
                let b = self.eval(base)?;
                if optional && b.is_nullish() { return Ok(JsVal::Undefined); }
                name = m.clone();
                recv = Some(b.clone());
                func = self.get_prop(&b, m)?;
            }
            Expr::Ident(n) => {
                name = n.clone();
                let fv = self.state.env.get(n).unwrap_or(JsVal::Undefined);
                let is_native_ns = matches!(&fv, JsVal::Obj(o) if matches!(&o.borrow().kind, ObjKind::Native(k) if matches!(k.as_str(), "Symbol" | "Array" | "Object" | "Promise" | "Proxy" | "Math" | "JSON" | "URL" | "Map" | "Set" | "WeakMap" | "WeakSet")));
                if matches!(fv, JsVal::Undefined) || is_native_ns {
                    // Global builtin function (String/Number/parseInt/Symbol/...).
                    let f = Func { name: format!("\u{1}glob\u{1}{}", n), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                    func = JsVal::Func(Rc::new(f));
                } else { func = fv; }
                if n == "super" {
                    // Call the parent class constructor with the current `this`.
                    let this_val = self.state.env.get("this");
                    let super_ctor: Option<JsVal> = if let Some(JsVal::Func(cf)) = self.state.env.get("__class_ctor") {
                        let key = Rc::as_ptr(&cf) as usize;
                        self.state.class_defs.get(&key).and_then(|d| d.super_ctor.clone())
                    } else { None };
                    let mut vals = Vec::new();
                    for a in args {
                        if let Expr::Spread(inner) = a {
                            let v = self.eval(inner)?;
                            if let JsVal::Obj(o) = &v { if let ObjKind::Array(arr) = &o.borrow().kind { for x in arr { vals.push(x.clone()); } } }
                        } else { vals.push(self.eval(a)?); }
                    }
                    if let (Some(JsVal::Func(sf)), Some(inst)) = (super_ctor, this_val) {
                        // Initialize the superclass fields before running its ctor.
                        let skey = Rc::as_ptr(&sf) as usize;
                        if let Some(sdef) = self.state.class_defs.get(&skey).cloned() {
                            let _ = self.init_class_fields(&inst, &sdef);
                        }
                        return self.invoke(JsVal::Func(sf), Some(inst), String::from("constructor"), vals);
                    }
                    return Ok(JsVal::Undefined);
                }
            }
            Expr::Index(base, idx) => {
                // Computed method call: `obj[key](...)` must preserve the
                // receiver for `this` (e.g. i18n prototype forwarding
                // `this[p]=(...v)=>this.store[p](...v)`).
                let b = self.eval(base)?;
                let i = self.eval(idx)?;
                name = i.to_str();
                recv = Some(b.clone());
                func = self.get_prop(&b, &name)?;
            }
            other => { func = self.eval(other)?; }
        }
        if let JsVal::Obj(co) = &func {
            let apply_info: Option<(JsVal, JsVal)> = if let ObjKind::Plain(m) = &co.borrow().kind {
                match (m.get("__proxy_target").cloned(), m.get("__proxy_handler").cloned()) {
                    (Some(t), Some(JsVal::Obj(h))) => {
                        let applyf = if let ObjKind::Plain(hm) = &h.borrow().kind { hm.get("apply").cloned() } else { None };
                        applyf.map(|f| (t, f))
                    }
                    _ => None,
                }
            } else { None };
            if let Some((target, applyf)) = apply_info {
                let mut vals = Vec::new();
                for a in args {
                    if let Expr::Spread(inner) = a {
                        let v = self.eval(inner)?;
                        for x in self.iter_values(&v) { vals.push(x); }
                    } else { vals.push(self.eval(a)?); }
                }
                let mut hv = BTreeMap::new();
                hv.insert(String::from("__proxy_target"), target.clone());
                hv.insert(String::from("__proxy_handler"), obj(ObjKind::Plain(BTreeMap::new())));
                let _ = hv;
                return self.invoke(applyf, Some(JsVal::Obj(co.clone())), String::from("apply"), alloc::vec![target, recv.unwrap_or(JsVal::Undefined), obj(ObjKind::Array(vals))]);
            }
        }
        let mut vals = Vec::new();
        for a in args {
            if let Expr::Spread(inner) = a {
                let v = self.eval(inner)?;
                if let JsVal::Obj(o) = &v { if let ObjKind::Array(arr) = &o.borrow().kind { for x in arr { vals.push(x.clone()); } } }
            } else { vals.push(self.eval(a)?); }
        }
        self.invoke(func, recv, name, vals)
    }
    fn decode_default(&self, d: &str) -> JsVal {
        if d == "obj" { return obj(ObjKind::Plain(BTreeMap::new())); }
        if d == "arr" { return obj(ObjKind::Array(Vec::new())); }
        if d == "null" { return JsVal::Null; }
        if d == "undefined" { return JsVal::Undefined; }
        if let Some(rest) = d.strip_prefix("n:") { return JsVal::Num(rest.parse::<f64>().unwrap_or(0.0)); }
        if let Some(rest) = d.strip_prefix("s:") { return JsVal::Str(String::from(rest)); }
        if let Some(rest) = d.strip_prefix("b:") { return JsVal::Bool(rest == "1"); }
        JsVal::Undefined
    }
    fn invoke(&mut self, func: JsVal, recv: Option<JsVal>, name: String, args: Vec<JsVal>) -> Result<JsVal, VmError> {
        match func {
            JsVal::Func(f) => {
                if self.depth > 512 { return Ok(JsVal::Undefined); }

                if let Some(rest) = f.name.strip_prefix("\u{1}coll\u{1}") {
                    let mut it = rest.splitn(2, '\u{1}');
                    let kind = it.next().unwrap_or("");
                    let nm = it.next().unwrap_or("");
                    let coll = recv.clone().unwrap_or(JsVal::Undefined);
                    let is_map = kind == "m";
                    return self.coll_method(&coll, is_map, nm, &args);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}node\u{1}") {
                    let nm = String::from(m);
                    if let Some(r) = &recv {
                        if let Some(id) = node_id_of(r) { return self.node_method(id, &nm, &args); }
                    }
                    return Ok(JsVal::Undefined);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}port\u{1}") {
                    let _ = m;
                    if let Some(JsVal::Obj(port0)) = &recv {
                        let target = if let ObjKind::Plain(pm) = &port0.borrow().kind { pm.get("__port_of").cloned() } else { None };
                        if let Some(JsVal::Obj(t)) = target {
                            let handler = if let ObjKind::Plain(tm) = &t.borrow().kind { tm.get("onmessage").cloned() } else { None };
                            if let Some(h) = handler {
                                if !matches!(h, JsVal::Null | JsVal::Undefined) {
                                    self.state.timers.push((self.state.now, h));
                                }
                            }
                        }
                    }
                    return Ok(JsVal::Undefined);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}objp\u{1}") {
                    let nm = String::from(m);
                    if nm == "hasOwnProperty" {
                        let k = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                        if let Some(JsVal::Obj(o)) = &recv {
                            let b = o.borrow();
                            return Ok(JsVal::Bool(match &b.kind { ObjKind::Plain(m) => m.contains_key(&k) || b.desc.contains_key(&k), _ => false }));
                        }
                    }
                    if nm == "toString" { return Ok(JsVal::Str(String::from("[object Object]"))); }
                    if nm == "valueOf" { return Ok(recv.unwrap_or(JsVal::Undefined)); }
                    return Ok(JsVal::Undefined);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}ev\u{1}") {
                    if let Some(JsVal::Obj(o)) = &recv {
                        if m == "preventDefault" {
                            if let ObjKind::Plain(ref mut pm) = o.borrow_mut().kind { pm.insert(String::from("defaultPrevented"), JsVal::Bool(true)); }
                        }
                    }
                    return Ok(JsVal::Undefined);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}win\u{1}") {
                    return self.dispatch_window_call(m, &args);
                }
                if f.name == "toString" && recv.is_some() {
                    if let Some(JsVal::Obj(o)) = &recv {
                        if let ObjKind::Plain(pm) = &o.borrow().kind { if let Some(h) = pm.get("href") { return Ok(h.clone()); } }
                    }
                }
                if f.name.starts_with("\u{1}bound\u{1}") {
                    let key = Rc::as_ptr(&f) as usize;
                    if let Some((target, this, bound)) = self.state.bound_funcs.get(&key).cloned() {
                        let mut all = bound;
                        all.extend(args.iter().cloned());
                        let recv2 = if matches!(this, JsVal::Undefined | JsVal::Null) { None } else { Some(this) };
                        return self.invoke(target, recv2, String::new(), all);
                    }
                    return Ok(JsVal::Undefined);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}fn\u{1}") {
                    let nm = String::from(m);
                    if let Some(target) = &recv {
                        match nm.as_str() {
                            "call" => {
                                let this = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                                let rest: Vec<JsVal> = args.iter().skip(1).cloned().collect();
                                return self.invoke(target.clone(), if matches!(this, JsVal::Undefined | JsVal::Null) { None } else { Some(this) }, String::new(), rest);
                            }
                            "apply" => {
                                let this = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                                let mut rest: Vec<JsVal> = Vec::new();
                                if let Some(JsVal::Obj(ao)) = args.get(1) {
                                    if let ObjKind::Array(arr) = &ao.borrow().kind { rest = arr.clone(); }
                                }
                                return self.invoke(target.clone(), if matches!(this, JsVal::Undefined | JsVal::Null) { None } else { Some(this) }, String::new(), rest);
                            }
                            "bind" => {
                                let this = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                                let bound: Vec<JsVal> = args.iter().skip(1).cloned().collect();
                                let bf = Rc::new(Func { name: format!("\u{1}bound\u{1}{}", match target { JsVal::Func(tf) => tf.name.clone(), _ => String::new() }), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false });
                                let key = Rc::as_ptr(&bf) as usize;
                                self.state.bound_funcs.insert(key, (target.clone(), this, bound));
                                return Ok(JsVal::Func(bf));
                            }
                            _ => {}
                        }
                    }
                    return Ok(JsVal::Undefined);
                }
                if f.name.starts_with("\u{1}mo\u{1}") {
                    return Ok(JsVal::Undefined);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}nat\u{1}") {
                    let nm = String::from(m);
                    let rec = recv.clone().or_else(|| self.state.native_receivers.get(&(Rc::as_ptr(&f) as usize)).cloned());
                    if let Some(JsVal::Obj(no)) = &rec {
                        let kind = match &no.borrow().kind { ObjKind::Native(n) => n.clone(), _ => String::new() };
                        return self.invoke(obj(ObjKind::Native(kind)), None, nm, args);
                    }
                    return Ok(JsVal::Undefined);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}glob\u{1}") {
                    let nm = String::from(m);
                    return self.dispatch_global_call(&nm, &args);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}str\u{1}") {
                    let nm = String::from(m);
                    if let Some(JsVal::Str(sv)) = &recv {
                        return Ok(self.string_method(sv.clone(), &nm, &args));
                    }
                    return Ok(JsVal::Undefined);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}arr\u{1}") {
                    let nm = String::from(m);
                    if let Some(JsVal::Obj(ao)) = &recv {
                        return self.array_method(ao.clone(), &nm, &args);
                    }
                    return Ok(JsVal::Undefined);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}num\u{1}") {
                    let nm = String::from(m);
                    let n = match &recv { Some(v) => v.to_num(), None => 0.0 };
                    return Ok(self.number_method(n, &nm, &args));
                }
                if let Some(m) = f.name.strip_prefix("\u{1}doc\u{1}") {
                    let nm = String::from(m);
                    return self.dispatch_document_call(&nm, &args);
                }
                if let Some(m) = f.name.strip_prefix("\u{1}win\u{1}") {
                    let nm = String::from(m);
                    return self.dispatch_global_call(&nm, &args);
                }
                if f.name == "__promise_then" || f.name == "__promise_catch" || f.name == "__promise_finally" {
                    let recv_v = recv.clone().unwrap_or(JsVal::Undefined);
                    let rejected = promise_rejected(&recv_v);
                    let val = is_promise(&recv_v).unwrap_or(JsVal::Undefined);
                    // Microtask semantics: a `.then` registered while a module
                    // is still evaluating must not run until that module's
                    // exports are registered (e.g. main's `import(...).then`
                    // rendering a lazy chunk that imports from main).
                    if self.state.current_module.is_some() {
                        let next = pending_chain_val();
                        let ok = if f.name == "__promise_then" { args.get(0).cloned().unwrap_or(JsVal::Undefined) } else { args.get(0).cloned().unwrap_or(JsVal::Undefined) };
                        let err = if f.name == "__promise_then" { args.get(1).cloned().unwrap_or(JsVal::Undefined) } else if f.name == "__promise_catch" { args.get(0).cloned().unwrap_or(JsVal::Undefined) } else { args.get(0).cloned().unwrap_or(JsVal::Undefined) };
                        self.state.pending_thens.push((ok, err, next.clone(), val.clone(), rejected));
                        return Ok(next);
                    }
                    if f.name == "__promise_finally" {
                        let cb = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                        let _ = self.invoke(cb, None, String::new(), Vec::new());
                        return Ok(recv_v);
                    }
                    if rejected {
                        if f.name == "__promise_catch" {
                            let cb = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                            match self.invoke(cb, None, String::new(), alloc::vec![val]) {
                                Ok(r) => { if is_promise(&r).is_some() { return Ok(r); } return Ok(promise_val(r)); }
                                Err(_) => return Ok(rejected_val(self.pending_throw.take().unwrap_or(JsVal::Str(String::from("rejected"))))),
                            }
                        }
                        // then(): optional rejection handler as 2nd arg.
                        if let Some(cb) = args.get(1).cloned() {
                            if !matches!(cb, JsVal::Undefined | JsVal::Null) {
                                match self.invoke(cb, None, String::new(), alloc::vec![val]) {
                                    Ok(r) => { if is_promise(&r).is_some() { return Ok(r); } return Ok(promise_val(r)); }
                                    Err(_) => return Ok(rejected_val(self.pending_throw.take().unwrap_or(JsVal::Str(String::from("rejected"))))),
                                }
                            }
                        }
                        return Ok(recv_v);
                    }
                    if f.name == "__promise_catch" {
                        // Fulfilled promise: catch() passes through untouched.
                        return Ok(recv_v);
                    }
                    let cb = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                    if matches!(cb, JsVal::Undefined | JsVal::Null) { return Ok(promise_val(val)); }
                    match self.invoke(cb, None, String::new(), alloc::vec![val]) {
                        Ok(r) => {
                            // Promise assimilation: a then-callback returning a
                            // promise resolves to that promise's value.
                            if is_promise(&r).is_some() { return Ok(r); }
                            return Ok(promise_val(r));
                        }
                        Err(_) => return Ok(rejected_val(self.pending_throw.take().unwrap_or(JsVal::Str(String::from("rejected"))))),
                    }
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
                let is_arrow = f.name.starts_with("\u{1}arrow\u{1}");
                if !is_arrow {
                    if let Some(r) = &recv { env.declare("this", r.clone()); } else { env.declare("this", self.state.window_obj.clone()); }
                }
                {
                    let fkey = Rc::as_ptr(&f) as usize;
                    if self.state.class_defs.contains_key(&fkey) {
                        env.declare("__class_ctor", JsVal::Func(f.clone()));
                    }
                }
                for (i, p) in f.params.iter().enumerate() {
                    if let Some(rname) = p.strip_prefix("\u{1}rest\u{1}") {
                        let rest: Vec<JsVal> = args.iter().skip(i).cloned().collect();
                        env.declare(rname, obj(ObjKind::Array(rest)));
                        continue;
                    }
                    if let Some(pat) = p.strip_prefix("\u{1}pat\u{1}") {
                        let base = args.get(i).cloned().unwrap_or(JsVal::Undefined);
                        for item in pat.split(',') {
                            let mut it = item.splitn(2, '\u{3}');
                            let key_raw = it.next().unwrap_or("");
                            let name = it.next().unwrap_or("");
                            if name.is_empty() { continue; }
                            if key_raw == "..." { env.declare(name, base.clone()); continue; }
                            let mut kit = key_raw.splitn(2, "\u{2}");
                            let key = kit.next().unwrap_or("");
                            let def = kit.next();
                            let mut cur = base.clone();
                            for part in key.split('.') {
                                cur = self.get_prop(&cur, part).unwrap_or(JsVal::Undefined);
                            }
                            if cur.is_nullish() {
                                if let Some(d) = def { cur = self.decode_default(d); }
                            }
                            env.declare(name, cur);
                        }
                    } else if let Some(rest) = p.strip_prefix("\u{1}def\u{1}") {
                        let mut it = rest.splitn(2, '\u{1}');
                        let def = it.next().unwrap_or("");
                        let name = it.next().unwrap_or("");
                        let mut v = args.get(i).cloned().unwrap_or(JsVal::Undefined);
                        if v.is_nullish() { v = self.decode_default(def); }
                        env.declare(name, v);
                    } else {
                        env.declare(p, args.get(i).cloned().unwrap_or(JsVal::Undefined));
                    }
                }
                env.declare("arguments", obj(ObjKind::Array(args.clone())));
                // Function-scoped `var` declarations are hoisted so assignments
                // inside blocks bind to the function's local scope.
                Self::hoist_vars(&f.body, &env);
                let prev = self.state.env.clone();
                self.state.env = env;
                self.depth += 1;
                self.call_stack.push(f.name.clone());
                let r = self.run_program(&f.body);
                self.call_stack.pop();
                self.depth -= 1;
                self.state.env = prev;
                let out = match r {
                    Ok(v) => v,
                    Err(e) => {
                        if f.is_async {
                            let ev = self.pending_throw.take().unwrap_or_else(|| match &e { VmError::Fatal(m) => JsVal::Str(m.clone()), VmError::Throw(r) => JsVal::Str(format!("Error(ref {})", r)) });
                            return Ok(rejected_val(ev));
                        }
                        return Err(e);
                    }
                };
                // JS completion semantics: a function that finishes without an
                // explicit `return` yields undefined (not the last expression value).
                let out = if self.last_returned { out } else { JsVal::Undefined };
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
                        for a in &args {
                            let t = if let JsVal::Obj(o) = a {
                                if let ObjKind::Plain(m) = &o.borrow().kind {
                                    if let Some(msg) = m.get("message") { msg.to_str() } else { a.to_str() }
                                } else { a.to_str() }
                            } else { a.to_str() };
                            parts.push(t);
                        }
                        let msg = parts.join(" ");
                        self.vm.host.log("WebView", &msg);
                    }
                    return Ok(JsVal::Undefined);
                }
                if kind_tag == "JSON" {
                    match name.as_str() {
                        "stringify" => {
                            let v = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                            let is_fn = matches!(v, JsVal::Func(_) | JsVal::Sym(_)) || matches!(&v, JsVal::Obj(o) if matches!(o.borrow().kind, ObjKind::Native(_)));
                            if is_fn { return Ok(JsVal::Undefined); }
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
                if kind_tag == "navigator" || kind_tag == "location" {
                    return Ok(JsVal::Undefined);
                }
                if kind_tag == "storage" {
                    match name.as_str() {
                        "getItem" => {
                            let k = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                            return Ok(self.state.storage.get(&k).map(|s| JsVal::Str(s.clone())).unwrap_or(JsVal::Null));
                        }
                        "setItem" => {
                            let k = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                            let v = args.get(1).map(|v| v.to_str()).unwrap_or_default();
                            self.state.storage.insert(k, v);
                            return Ok(JsVal::Undefined);
                        }
                        "removeItem" => {
                            let k = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                            self.state.storage.remove(&k);
                            return Ok(JsVal::Undefined);
                        }
                        "clear" => { self.state.storage.clear(); return Ok(JsVal::Undefined); }
                        "key" => {
                            let i = args.get(0).map(|v| v.to_num() as usize).unwrap_or(0);
                            let k = self.state.storage.keys().nth(i).cloned();
                            return Ok(k.map(JsVal::Str).unwrap_or(JsVal::Null));
                        }
                        _ => return Ok(JsVal::Undefined),
                    }
                }
                if kind_tag == "Array" {
                    match name.as_str() {
                        "isArray" => {
                            let v = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                            let is = matches!(&v, JsVal::Obj(o) if matches!(o.borrow().kind, ObjKind::Array(_)));
                            return Ok(JsVal::Bool(is));
                        }
                        "from" => {
                            let src = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                            let mut out = Vec::new();
                            match &src {
                                JsVal::Obj(o) => match &o.borrow().kind {
                                    ObjKind::Array(a) => { out = a.clone(); }
                                    ObjKind::Plain(m) => { if let Some(JsVal::Num(n)) = m.get("length") { for i in 0..(*n as usize) { out.push(self.get_prop(&src, &i.to_string()).unwrap_or(JsVal::Undefined)); } } }
                                    _ => {}
                                },
                                JsVal::Str(sv) => { for c in sv.chars() { out.push(JsVal::Str(c.to_string())); } }
                                _ => {}
                            }
                            if let Some(mapf) = args.get(1).cloned() {
                                if !matches!(mapf, JsVal::Undefined | JsVal::Null) {
                                    let mut mapped = Vec::new();
                                    for (i, v) in out.into_iter().enumerate() { mapped.push(self.invoke(mapf.clone(), None, String::new(), alloc::vec![v, JsVal::Num(i as f64)]).unwrap_or(JsVal::Undefined)); }
                                    out = mapped;
                                }
                            }
                            return Ok(obj(ObjKind::Array(out)));
                        }
                        "of" => return Ok(obj(ObjKind::Array(args.clone()))),
                        _ => return Ok(JsVal::Undefined),
                    }
                }
                if kind_tag == "Proxy" {
                    if name == "revocable" {
                        let target = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                        let handler = args.get(1).cloned().unwrap_or(JsVal::Undefined);
                        let mut m = BTreeMap::new();
                        m.insert(String::from("__proxy_target"), target);
                        m.insert(String::from("__proxy_handler"), handler);
                        let proxy = obj(ObjKind::Plain(m));
                        let mut res = BTreeMap::new();
                        res.insert(String::from("proxy"), proxy);
                        res.insert(String::from("revoke"), JsVal::Func(Rc::new(Func { name: String::from("__noop"), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false })));
                        return Ok(obj(ObjKind::Plain(res)));
                    }
                    return Ok(JsVal::Undefined);
                }
                if kind_tag == "Symbol" {
                    return Ok(match name.as_str() {
                        "for" => {
                            let key = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                            if let Some(v) = self.state.symbol_intern.get(&key) { return Ok(v.clone()); }
                            let v = JsVal::Sym(key.clone());
                            self.state.symbol_intern.insert(key, v.clone());
                            return Ok(v);
                        }
                        "keyFor" => JsVal::Undefined,
                        _ => JsVal::Undefined,
                    });
                }
                if kind_tag == "objproto" {
                    if name == "hasOwnProperty" {
                        let k = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                        if let Some(JsVal::Obj(o)) = &recv {
                            let b = o.borrow();
                            return Ok(JsVal::Bool(match &b.kind { ObjKind::Plain(m) => m.contains_key(&k) || b.desc.contains_key(&k), _ => false }));
                        }
                        return Ok(JsVal::Bool(false));
                    }
                    if name == "toString" { return Ok(JsVal::Str(String::from("[object Object]"))); }
                    if name == "valueOf" { return Ok(recv.unwrap_or(JsVal::Undefined)); }
                    return Ok(JsVal::Undefined);
                }
                if kind_tag == "Object" {
                    match name.as_str() {
                        "keys" => {
                            let mut out = Vec::new();
                            if let Some(JsVal::Obj(o)) = args.get(0) {
                                match &o.borrow().kind {
                                    ObjKind::Plain(m) => { for k in m.keys() { out.push(JsVal::Str(k.clone())); } }
                                    ObjKind::Array(a) => { for i in 0..a.len() { out.push(JsVal::Str(i.to_string())); } }
                                    _ => {}
                                }
                            }
                            return Ok(obj(ObjKind::Array(out)));
                        }
                        "values" => {
                            let mut out = Vec::new();
                            if let Some(JsVal::Obj(o)) = args.get(0) {
                                match &o.borrow().kind {
                                    ObjKind::Plain(m) => { for v in m.values() { out.push(v.clone()); } }
                                    ObjKind::Array(a) => { for v in a { out.push(v.clone()); } }
                                    _ => {}
                                }
                            }
                            return Ok(obj(ObjKind::Array(out)));
                        }
                        "entries" => {
                            let mut out = Vec::new();
                            if let Some(JsVal::Obj(o)) = args.get(0) {
                                if let ObjKind::Plain(m) = &o.borrow().kind {
                                    for (k, v) in m { out.push(obj(ObjKind::Array(alloc::vec![JsVal::Str(k.clone()), v.clone()]))); }
                                }
                            }
                            return Ok(obj(ObjKind::Array(out)));
                        }
                        "assign" => {
                            if let Some(JsVal::Obj(t)) = args.get(0) {
                                // Copy all enumerable props from every source (in order).
                                for src in args.iter().skip(1) {
                                    let props: Vec<(String, JsVal)> = match src {
                                        JsVal::Obj(so) => match &so.borrow().kind { ObjKind::Plain(m) => m.iter().map(|(k, v)| (k.clone(), v.clone())).collect(), _ => Vec::new() },
                                        _ => Vec::new(),
                                    };
                                    if let ObjKind::Plain(ref mut tm) = t.borrow_mut().kind {
                                        for (k, v) in props { if k != "__proto__" && k != "__proto_null" { tm.insert(k, v); } }
                                    }
                                }
                            }
                            return Ok(args.get(0).cloned().unwrap_or(JsVal::Undefined));
                        }
                        "create" => {
                            let mut m = BTreeMap::new();
                            if let Some(JsVal::Obj(po)) = args.get(0) {
                                if let ObjKind::Plain(pm) = &po.borrow().kind {
                                    m.insert(String::from("__proto__"), args.get(0).cloned().unwrap_or(JsVal::Null));
                                    let _ = pm;
                                }
                            } else { m.insert(String::from("__proto__"), JsVal::Null); }
                            let mut o = obj(ObjKind::Plain(m.clone()));
                            if let Some(JsVal::Obj(do_)) = args.get(1) {
                                let props: Vec<(String, JsVal)> = match &do_.borrow().kind { ObjKind::Plain(pm) => pm.iter().map(|(k, v)| (k.clone(), v.clone())).collect(), _ => Vec::new() };
                                for (k, d) in props {
                                    if let JsVal::Obj(dd) = d { self.define_property_desc(&o, &k, &dd); }
                                }
                            }
                            let _ = &mut m;
                            return Ok(o);
                        }
                        "freeze" | "seal" | "preventExtensions" => return Ok(args.get(0).cloned().unwrap_or(JsVal::Undefined)),
                        "isFrozen" | "isSealed" => return Ok(JsVal::Bool(false)),
                        "getPrototypeOf" => {
                            if let Some(JsVal::Obj(o)) = args.get(0) {
                                if let ObjKind::Plain(m) = &o.borrow().kind {
                                    if let Some(p) = m.get("__proto__") { return Ok(p.clone()); }
                                    if m.get("__proto_null").is_some() { return Ok(JsVal::Null); }
                                }
                            }
                            return Ok(obj(ObjKind::Native(String::from("objproto"))));
                        }
                        "getOwnPropertyNames" => {
                            let mut out = Vec::new();
                            if let Some(JsVal::Obj(o)) = args.get(0) {
                                match &o.borrow().kind {
                                    ObjKind::Plain(m) => { for k in m.keys() { if k != "__proto__" && k != "__proto_null" && k != "__promise" && k != "__value" { out.push(JsVal::Str(k.clone())); } } }
                                    ObjKind::Array(a) => { for i in 0..a.len() { out.push(JsVal::Str(i.to_string())); } }
                                    _ => {}
                                }
                            }
                            return Ok(obj(ObjKind::Array(out)));
                        }
                        "getOwnPropertySymbols" => return Ok(obj(ObjKind::Array(Vec::new()))),
                        "getOwnPropertyDescriptor" => {
                            if let (Some(JsVal::Obj(o)), Some(kv)) = (args.get(0), args.get(1)) {
                                let k = kv.to_str();
                                let (val, is_accessor) = {
                                    let b = o.borrow();
                                    let v = match &b.kind { ObjKind::Plain(m) => m.get(&k).cloned(), _ => None };
                                    (v, b.desc.get(&k).cloned())
                                };
                                if let Some(d) = is_accessor {
                                    let mut dm = BTreeMap::new();
                                    dm.insert(String::from("configurable"), JsVal::Bool(d.configurable));
                                    dm.insert(String::from("enumerable"), JsVal::Bool(d.enumerable));
                                    if let Some(g) = d.getter { dm.insert(String::from("get"), g); }
                                    if let Some(st) = d.setter { dm.insert(String::from("set"), st); }
                                    return Ok(obj(ObjKind::Plain(dm)));
                                }
                                if let Some(v) = val {
                                    let mut dm = BTreeMap::new();
                                    dm.insert(String::from("value"), v);
                                    dm.insert(String::from("writable"), JsVal::Bool(true));
                                    dm.insert(String::from("enumerable"), JsVal::Bool(true));
                                    dm.insert(String::from("configurable"), JsVal::Bool(true));
                                    return Ok(obj(ObjKind::Plain(dm)));
                                }
                            }
                            return Ok(JsVal::Undefined);
                        }
                        "getOwnPropertyDescriptors" => {
                            let mut out = BTreeMap::new();
                            if let Some(JsVal::Obj(o)) = args.get(0) {
                                let keys: Vec<String> = match &o.borrow().kind { ObjKind::Plain(m) => m.keys().cloned().collect(), _ => Vec::new() };
                                for k in keys {
                                    if k == "__proto__" || k == "__original" { continue; }
                                    if let Some(d) = self.own_descriptor(args.get(0).unwrap(), &k) { out.insert(k, d); }
                                }
                            }
                            return Ok(obj(ObjKind::Plain(out)));
                        }
                        "defineProperty" => {
                            if let (Some(JsVal::Obj(o)), Some(kv), Some(JsVal::Obj(dd))) = (args.get(0), args.get(1), args.get(2)) {
                                let k = kv.to_str();
                                self.define_property_desc(&args.get(0).cloned().unwrap(), &k, &dd);
                                let _ = o;
                            }
                            return Ok(args.get(0).cloned().unwrap_or(JsVal::Undefined));
                        }
                        "defineProperties" => {
                            if let (Some(JsVal::Obj(o)), Some(JsVal::Obj(dd))) = (args.get(0), args.get(1)) {
                                let props: Vec<(String, JsVal)> = match &dd.borrow().kind { ObjKind::Plain(m) => m.iter().map(|(k, v)| (k.clone(), v.clone())).collect(), _ => Vec::new() };
                                let target = args.get(0).cloned().unwrap();
                                for (k, d) in props {
                                    if let JsVal::Obj(dobj) = d { self.define_property_desc(&target, &k, &dobj); }
                                }
                                let _ = o;
                            }
                            return Ok(args.get(0).cloned().unwrap_or(JsVal::Undefined));
                        }
                        "setPrototypeOf" => {
                            if let (Some(JsVal::Obj(o)), Some(proto)) = (args.get(0), args.get(1)) {
                                if let ObjKind::Plain(ref mut m) = o.borrow_mut().kind { m.insert(String::from("__proto__"), proto.clone()); }
                            }
                            return Ok(args.get(0).cloned().unwrap_or(JsVal::Undefined));
                        }
                        "fromEntries" => {
                            let mut m = BTreeMap::new();
                            if let Some(JsVal::Obj(o)) = args.get(0) {
                                if let ObjKind::Array(a) = &o.borrow().kind {
                                    for e in a {
                                        if let JsVal::Obj(eo) = e {
                                            if let ObjKind::Array(pair) = &eo.borrow().kind {
                                                if pair.len() >= 2 { m.insert(pair[0].to_str(), pair[1].clone()); }
                                            }
                                        }
                                    }
                                }
                            }
                            return Ok(obj(ObjKind::Plain(m)));
                        }
                        "hasOwn" => {
                            if let (Some(JsVal::Obj(o)), Some(k)) = (args.get(0), args.get(1)) {
                                return Ok(JsVal::Bool(self.own_descriptor(&args.get(0).cloned().unwrap(), &k.to_str()).is_some()));
                            }
                            return Ok(JsVal::Bool(false));
                        }
                        "is" => {
                            let a = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                            let b = args.get(1).cloned().unwrap_or(JsVal::Undefined);
                            return Ok(JsVal::Bool(self.binop("===", a, b)?.truthy()));
                        }
                        _ => return Ok(JsVal::Undefined),
                    }
                }
                if kind_tag == "Date" {
                    match name.as_str() {
                        "now" => return Ok(JsVal::Num(self.state.now)),
                        "parse" => {
                            let s = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                            // Minimal ISO date parse: YYYY-MM-DD[THH:MM:SS]
                            let n = parse_iso_date(&s).unwrap_or(f64::NAN);
                            return Ok(JsVal::Num(n));
                        }
                        "UTC" => {
                            let y = args.get(0).map(|v| v.to_num()).unwrap_or(1970.0);
                            let m = args.get(1).map(|v| v.to_num()).unwrap_or(0.0);
                            let d = args.get(2).map(|v| v.to_num()).unwrap_or(1.0);
                            return Ok(JsVal::Num(days_from_civil(y as i64, m as i64 + 1, d as i64) as f64 * 86400000.0));
                        }
                        _ => return Ok(JsVal::Undefined),
                    }
                }
                if kind_tag == "performance" {
                    match name.as_str() {
                        "now" => return Ok(JsVal::Num(self.state.now)),
                        _ => return Ok(JsVal::Undefined),
                    }
                }
                if kind_tag == "document" {
                    return self.dispatch_document_call(&name, &args);
                }
                if kind_tag == "window" {
                    return self.dispatch_global_call(&name, &args);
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
                    match name.as_str() {
                        "clz32" => return Ok(JsVal::Num((n as u32).leading_zeros() as f64)),
                        "imul" => { let a = n as i32; let b = args.get(1).map(|v| v.to_num() as i32).unwrap_or(0); return Ok(JsVal::Num(a.wrapping_mul(b) as f64)); }
                        "sign" => return Ok(JsVal::Num(if n > 0.0 { 1.0 } else if n < 0.0 { -1.0 } else { 0.0 })),
                        "trunc" => return Ok(JsVal::Num(if n < 0.0 { crate::mathutil::ceil(n) } else { crate::mathutil::floor(n) })),
                        "log" => return Ok(JsVal::Num(crate::mathutil::ln(n))),
                        _ => {}
                    }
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
                // Plain object with a function property: dispatch through
                // `invoke` so the method gets its own var-hoisted scope, `this`
                // binding, async handling and completion semantics.
                let method = if let ObjKind::Plain(m) = &o.borrow().kind {
                    match m.get(&name) { Some(JsVal::Func(f)) => Some(JsVal::Func(f.clone())), _ => None }
                } else { None };
                if let Some(mf) = method {
                    return self.invoke(mf, Some(JsVal::Obj(o.clone())), name.clone(), args.clone());
                }
                Ok(JsVal::Undefined)
            }
            _ => Ok(JsVal::Undefined),
        }
    }
    fn get_prop(&mut self, base: &JsVal, name: &str) -> Result<JsVal, VmError> {
        if let JsVal::Func(f) = base {
            if name == "prototype" {
                let key = Rc::as_ptr(&f) as usize;
                if let Some(p) = self.state.func_protos.get(&key) { return Ok(p.clone()); }
                let p = obj(ObjKind::Plain(BTreeMap::new()));
                self.state.func_protos.insert(key, p.clone());
                return Ok(p);
            }
            if name == "name" { return Ok(JsVal::Str(f.name.clone())); }
            if name == "length" { return Ok(JsVal::Num(f.params.len() as f64)); }
            {
                let key = Rc::as_ptr(&f) as usize;
                if let Some(st) = self.state.class_statics.get(&key) {
                    if let Some(v) = st.get(name) { return Ok(v.clone()); }
                }
            }
            if matches!(name, "call" | "apply" | "bind") {
                let bf = Func { name: format!("\u{1}fn\u{1}{}", name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                return Ok(JsVal::Func(Rc::new(bf)));
            }
            return Ok(JsVal::Undefined);
        }
        match base {
            JsVal::Str(s) => {
                match name {
                    "length" => Ok(JsVal::Num(s.chars().count() as f64)),
                    _ if name.parse::<usize>().is_ok() => {
                        let n = name.parse::<usize>().unwrap_or(0);
                        Ok(s.chars().nth(n).map(|c| JsVal::Str(c.to_string())).unwrap_or(JsVal::Undefined))
                    }
                    _ => {
                        let f = Func { name: format!("\u{1}str\u{1}{}", name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                        Ok(JsVal::Func(Rc::new(f)))
                    }
                }
            }
            JsVal::Num(_) => {
                let f = Func { name: format!("\u{1}num\u{1}{}", name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                Ok(JsVal::Func(Rc::new(f)))
            }
            JsVal::Obj(o) => {
                if let Some(id) = node_id_of(base) {
                    if let Some(v) = o.borrow().props.get(name) { return Ok(v.clone()); }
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
                    if name == "nodeType" {
                        let is_text = matches!(&self.state.dom.nodes[id], ObjKind::Node { kind: NodeKind::Text, .. });
                        return Ok(JsVal::Num(if is_text { 3.0 } else { 1.0 }));
                    }
                    if name == "tagName" || name == "nodeName" {
                        let t = match &self.state.dom.nodes[id] { ObjKind::Node { tag, .. } => tag.to_ascii_uppercase(), _ => String::new() };
                        return Ok(JsVal::Str(t));
                    }
                    if name == "ownerDocument" { return Ok(self.state.doc_obj.clone()); }
                    if name == "nodeValue" || name == "data" {
                        let t = match &self.state.dom.nodes[id] { ObjKind::Node { kind: NodeKind::Text, text, .. } => text.clone(), _ => String::new() };
                        return Ok(JsVal::Str(t));
                    }
                    // attributes
                    let attrs_val = match &self.state.dom.nodes[id] {
                        ObjKind::Node { attrs, .. } => attrs.get(name).cloned(),
                        _ => None,
                    };
                    if let Some(v) = attrs_val {
                        match name {
                            "checked" | "hidden" | "disabled" | "selected" => {
                                if v == "checked" || v == "true" || v == "1" || v == "selected" { return Ok(JsVal::Bool(true)); }
                                return Ok(JsVal::Str(v));
                            }
                            _ => return Ok(JsVal::Str(v)),
                        }
                    }
                    if name == "checked" || name == "hidden" || name == "disabled" || name == "selected" { return Ok(JsVal::Bool(false)); }
                    // Known DOM methods return a callable marker dispatched by
                    // `invoke` to node_method; unknown properties must be
                    // undefined so feature detection (React's `_reactListening`
                    // flag, `style`, etc.) behaves like a real DOM node.
                    let is_method = matches!(name,
                        "addEventListener" | "removeEventListener" | "dispatchEvent" |
                        "appendChild" | "removeChild" | "insertBefore" | "replaceChild" |
                        "setAttribute" | "getAttribute" | "removeAttribute" | "hasAttribute" |
                        "setAttributeNS" | "getAttributeNS" | "removeAttributeNS" | "hasAttributeNS" |
                        "getElementById" | "querySelector" | "querySelectorAll" |
                        "getElementsByTagName" | "getElementsByClassName" |
                        "closest" | "contains" | "click" | "focus" | "blur" | "scrollIntoView" |
                        "getBoundingClientRect" | "append" | "prepend" | "remove" | "replaceWith" |
                        "replaceChildren" | "cloneNode" | "getRootNode" | "normalize" | "matches" |
                        "insertAdjacentHTML" | "insertAdjacentElement" | "setPointerCapture" |
                        "releasePointerCapture" | "hasPointerCapture" | "scrollTo" | "scrollBy" |
                        "getContext" | "toDataURL" | "getClientRects" | "setSelectionRange" |
                        "select" | "reset" | "submit" | "requestFullscreen" | "animate");
                    if is_method {
                        let f = Func { name: format!("\u{1}node\u{1}{}", name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                        return Ok(JsVal::Func(Rc::new(f)));
                    }
                    return Ok(JsVal::Undefined);
                }
                if let Some(v) = is_promise(base) {
                    if name == "then" || name == "catch" || name == "finally" {
                        let fname = if name == "catch" { "__promise_catch" } else if name == "finally" { "__promise_finally" } else { "__promise_then" };
                        let f = Func { name: String::from(fname), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                        let _ = v;
                        return Ok(JsVal::Func(Rc::new(f)));
                    }
                    return Ok(JsVal::Undefined);
                }
                if let ObjKind::Native(n) = &o.borrow().kind {
                    let n = n.clone();
                    if n == "Object" && name == "prototype" {
                        return Ok(obj(ObjKind::Native(String::from("objproto"))));
                    }
                    if n == "Symbol" && name == "toStringTag" { return Ok(JsVal::Sym(String::from("Symbol.toStringTag"))); }
                    if n == "Symbol" && name == "iterator" { return Ok(JsVal::Sym(String::from("Symbol.iterator"))); }
                    if n == "Symbol" && name == "toPrimitive" { return Ok(JsVal::Sym(String::from("Symbol.toPrimitive"))); }
                    if n == "Symbol" && name == "asyncIterator" { return Ok(JsVal::Sym(String::from("Symbol.asyncIterator"))); }
                }
                match &o.borrow().kind {
                    ObjKind::Array(a) => {
                        if name == "length" { return Ok(JsVal::Num(a.len() as f64)); }
                        if let Ok(n) = name.parse::<usize>() { return Ok(a.get(n).cloned().unwrap_or(JsVal::Undefined)); }
                        let (pv, getter) = { let b = o.borrow(); (b.props.get(name).cloned(), b.desc.get(name).and_then(|d| d.getter.clone())) };
                        if let Some(v) = pv { return Ok(v); }
                        if let Some(g) = getter { return self.invoke(g, Some(base.clone()), String::from(name), Vec::new()); }
                        let f = Func { name: format!("\u{1}arr\u{1}{}", name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                        Ok(JsVal::Func(Rc::new(f)))
                    }
                    ObjKind::Plain(m) => {
                        if m.contains_key("__map") || m.contains_key("__set") {
                            let is_map = m.contains_key("__map");
                            let coll = base.clone();
                            if name == "size" {
                                let n = if is_map {
                                    match m.get("__entries") { Some(JsVal::Obj(eo)) => match &eo.borrow().kind { ObjKind::Array(a) => a.len(), _ => 0 }, _ => 0 }
                                } else {
                                    match m.get("__items") { Some(JsVal::Obj(so)) => match &so.borrow().kind { ObjKind::Array(a) => a.len(), _ => 0 }, _ => 0 }
                                };
                                return Ok(JsVal::Num(n as f64));
                            }
                            let mk = |nm: &str| { let f = Func { name: format!("\u{1}coll\u{1}{}\u{1}{}", if is_map {"m"} else {"s"}, nm), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false }; JsVal::Func(Rc::new(f)) };
                            return Ok(mk(name));
                        }
                        if let Some(tgt) = m.get("__proxy_target").cloned() {
                            if let Some(JsVal::Obj(ho)) = m.get("__proxy_handler").cloned() {
                                let getf = if let ObjKind::Plain(hm) = &ho.borrow().kind { hm.get("get").cloned() } else { None };
                                if let Some(gf) = getf {
                                    if let Ok(r) = self.invoke(gf, Some(JsVal::Obj(ho)), String::from("get"), alloc::vec![tgt.clone(), JsVal::Str(String::from(name))]) {
                                        if !matches!(r, JsVal::Undefined) { return Ok(r); }
                                    }
                                }
                            }
                            return self.get_prop(&tgt, name);
                        }
                        if let Some(v) = m.get(name) { return Ok(v.clone()); }
                        if name == "hasOwnProperty" || name == "toString" || name == "valueOf" {
                            let f = Func { name: format!("\u{1}objp\u{1}{}", name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                            return Ok(JsVal::Func(Rc::new(f)));
                        }
                        let getter = { drop(m); let b = o.borrow(); b.desc.get(name).and_then(|d| d.getter.clone()) };
                        if let Some(g) = getter {
                            return self.invoke(g, Some(base.clone()), String::from(name), Vec::new());
                        }
                        // Re-check after drop
                        if let ObjKind::Plain(m2) = &o.borrow().kind {
                            if let Some(v) = m2.get(name) { return Ok(v.clone()); }
                        }
                        if m.contains_key("__port_of") && name == "postMessage" {
                            let f = Func { name: String::from("\u{1}port\u{1}postMessage"), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                            return Ok(JsVal::Func(Rc::new(f)));
                        }
                        if matches!(m.get("__mo"), Some(JsVal::Bool(true))) && matches!(name, "observe" | "disconnect" | "takeRecords") {
                            let f = Func { name: format!("\u{1}mo\u{1}{}", name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                            return Ok(JsVal::Func(Rc::new(f)));
                        }
                        let mut proto = m.get("__proto__").cloned();
                        let mut guard = 0;
                        while let Some(JsVal::Obj(po)) = proto {
                            guard += 1; if guard > 32 { break; }
                            let (found, next) = {
                                let b = po.borrow();
                                match &b.kind {
                                    ObjKind::Plain(pm) => (pm.get(name).cloned(), pm.get("__proto__").cloned()),
                                    _ => (None, None),
                                }
                            };
                            if let Some(v) = found { return Ok(v); }
                            proto = next;
                        }
                        Ok(JsVal::Undefined)
                    }
                    ObjKind::Node { kind, tag, attrs, text, children, .. } => {
                        let kind = *kind; let tag = tag.clone(); let attrs = attrs.clone(); let text = text.clone(); let children = children.clone();
                        let _ = (tag, children);
                        if let Some(v) = o.borrow().props.get(name) { return Ok(v.clone()); }
                        if kind == NodeKind::Text && (name == "textContent" || name == "data" || name == "nodeValue") { return Ok(JsVal::Str(text)); }
                        if let Some(v) = attrs.get(name) { return Ok(JsVal::Str(v.clone())); }
                        if name == "value" { return Ok(JsVal::Str(String::new())); }
                        Ok(JsVal::Undefined)
                    }
                    ObjKind::Native(n) => {
                        let n = n.clone();
                        if n == "storage" && name == "length" { return Ok(JsVal::Num(self.state.storage.len() as f64)); }
                        if n == "navigator" || n == "location" { return Ok(self.window_prop(name)); }
                        if n == "document" {
                            let v = self.document_prop(name);
                            if !matches!(v, JsVal::Undefined) { return Ok(v); }
                            let f = Func { name: format!("\u{1}doc\u{1}{}", name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                            return Ok(JsVal::Func(Rc::new(f)));
                        }
                        if n == "window" {
                            let v = self.window_prop(name);
                            if !matches!(v, JsVal::Undefined) { return Ok(v); }
                            // Known window methods keep returning callable markers;
                            // unknown properties (e.g. CapacitorCustomPlatform) must
                            // be undefined so feature detection works.
                            if matches!(name, "addEventListener" | "removeEventListener" | "dispatchEvent" | "fetch" | "setTimeout" | "clearTimeout" | "setInterval" | "clearInterval" | "requestAnimationFrame" | "cancelAnimationFrame" | "requestIdleCallback" | "cancelIdleCallback" | "getComputedStyle" | "matchMedia" | "atob" | "btoa" | "scrollTo" | "scrollBy" | "open" | "close" | "focus" | "blur" | "postMessage" | "getSelection" | "queueMicrotask") {
                                let f = Func { name: format!("\u{1}win\u{1}{}", name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                                return Ok(JsVal::Func(Rc::new(f)));
                            }
                            return Ok(JsVal::Undefined);
                        }
                        if n == "modhelper" {
                            // `__export`, `__mod`, `__modns` are callable globals:
                            // return a function value that invokes the helper.
                            let f = Func { name: String::from(name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                            return Ok(JsVal::Func(Rc::new(f)));
                        }
                        if n == "objproto" {
                            let f = Func { name: format!("\u{1}objp\u{1}{}", name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false };
                            return Ok(JsVal::Func(Rc::new(f)));
                        }
                        // Static methods on builtin namespaces (Math.*, JSON.*,
                        // Promise.*, Object.*, console.*): return a marker function
                        // dispatched by `invoke` with the namespace receiver.
                        let f = Rc::new(Func { name: format!("\u{1}nat\u{1}{}", name), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false });
                        self.state.native_receivers.insert(Rc::as_ptr(&f) as usize, base.clone());
                        return Ok(JsVal::Func(f));
                    }
                    ObjKind::Bridge(_) => Ok(JsVal::Undefined),
                }
            }
            _ => Ok(JsVal::Undefined),
        }
    }
    fn set_prop(&mut self, base: &JsVal, name: &str, v: JsVal) -> Result<(), VmError> {
        if let JsVal::Obj(o) = base {
            let setter = { let b = o.borrow(); b.desc.get(name).and_then(|d| d.setter.clone()) };
            if let Some(st) = setter {
                let _ = self.invoke(st, Some(base.clone()), String::from(name), alloc::vec![v]);
                return Ok(());
            }
            if matches!(&o.borrow().kind, ObjKind::Native(n) if n == "document") && name == "cookie" {
                self.state.cookies = v.to_str();
                return Ok(());
            }
            if matches!(&o.borrow().kind, ObjKind::Native(n) if n == "window") {
                self.state.window_props.insert(String::from(name), v);
                return Ok(());
            }
        }
        if let JsVal::Func(f) = base {
            let key = Rc::as_ptr(&f) as usize;
            if name == "prototype" {
                self.state.func_protos.insert(key, v);
            } else {
                self.state.class_statics.entry(key).or_insert_with(BTreeMap::new).insert(String::from(name), v);
            }
            return Ok(());
        }
        if let JsVal::Obj(o) = base {
            if let ObjKind::Plain(m) = &o.borrow().kind {
                if let Some(tgt) = m.get("__proxy_target").cloned() {
                    if let Some(JsVal::Obj(ho)) = m.get("__proxy_handler").cloned() {
                        let setf = if let ObjKind::Plain(hm) = &ho.borrow().kind { hm.get("set").cloned() } else { None };
                        if let Some(sf) = setf {
                            let _ = self.invoke(sf, Some(JsVal::Obj(ho)), String::from("set"), alloc::vec![tgt.clone(), JsVal::Str(String::from(name)), v.clone()]);
                            return Ok(());
                        }
                    }
                    return self.set_prop(&tgt, name, v);
                }
            }
        }
        if let Some(id) = node_id_of(base) {
            match name {
                "textContent" | "innerText" => {
                    let t = v.to_str();
                    let kids = self.child_all(id);
                    for k in kids { self.state.dom.remove_child(id, k); }
                    if !t.is_empty() {
                        let tn = self.state.dom.new_node(ObjKind::Node { kind: NodeKind::Text, tag: String::from("#text"), attrs: BTreeMap::new(), children: Vec::new(), parent: id, text: t });
                        self.state.dom.append_child(id, tn);
                    }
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
                "nodeValue" | "data" => {
                    let vv = v.to_str();
                    if let ObjKind::Node { kind, text, .. } = &mut self.state.dom.nodes[id] {
                        if *kind == NodeKind::Text { *text = vv; }
                    }
                    return Ok(());
                }
                _ => {
                    // Direct JS property assignment on a DOM node object
                    // (React stores fibers/props as expando properties such as
                    // `node.__reactFiber$...`). Keep the value (not a string
                    // attribute) so event target lookup finds the fiber.
                    if let JsVal::Obj(o) = base { o.borrow_mut().props.insert(String::from(name), v); }
                    return Ok(());
                }
            }
        }
        if let JsVal::Obj(o) = base {
            let is_array = matches!(&o.borrow().kind, ObjKind::Array(_));
            if is_array {
                if let Ok(n) = name.parse::<usize>() {
                    if let ObjKind::Array(ref mut a) = o.borrow_mut().kind { if n < a.len() { a[n] = v; } else { while a.len() <= n { a.push(JsVal::Undefined); } a[n] = v; } }
                    return Ok(());
                }
                o.borrow_mut().props.insert(String::from(name), v);
                return Ok(());
            }
            let mut b = o.borrow_mut();
            if let ObjKind::Plain(ref mut m) = b.kind { m.insert(String::from(name), v); return Ok(()); }
            b.props.insert(String::from(name), v);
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
            "cookie" => JsVal::Str(self.state.cookies.clone()),
            "nodeType" => JsVal::Num(9.0),
            "nodeName" => JsVal::Str(String::from("#document")),
            "ownerDocument" => JsVal::Null,
            "defaultView" => self.state.window_obj.clone(),
            "activeElement" => self.wrap_node(3),
            _ => JsVal::Undefined,
        }
    }
    fn window_prop(&mut self, name: &str) -> JsVal {
        if let Some(v) = self.state.window_props.get(name) { return v.clone(); }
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
            "localStorage" | "sessionStorage" => obj(ObjKind::Native(String::from("storage"))),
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
    /// Resolve/reject a pending promise: record its state and run queued
    /// `.then/.catch/.finally` continuations.
    fn settle_promise(&mut self, prom: &JsVal, ok: bool, val: JsVal) {
        let recs: Vec<JsVal> = if let JsVal::Obj(o) = prom {
            let mut b = o.borrow_mut();
            if let ObjKind::Plain(ref mut m) = b.kind {
                if !matches!(m.get("__pending"), Some(JsVal::Bool(true))) { return; }
                m.remove("__pending");
                m.remove("__dep");
                m.insert(String::from("__value"), val.clone());
                if !ok { m.insert(String::from("__rejected"), JsVal::Bool(true)); }
                if let Some(JsVal::Obj(ta)) = m.get("__thens").cloned() {
                    if let ObjKind::Array(a) = &ta.borrow().kind { a.clone() } else { Vec::new() }
                } else { Vec::new() }
            } else { Vec::new() }
        } else { Vec::new() };
        for rec in recs {
            if let JsVal::Obj(ro) = &rec {
                if let ObjKind::Plain(rm) = &ro.borrow().kind {
                    if rm.contains_key("__forward") {
                        let next = rm.get("next").cloned().unwrap_or(JsVal::Undefined);
                        self.settle_promise(&next, ok, val.clone());
                        continue;
                    }
                    let cb = if ok { rm.get("ok").cloned() } else { rm.get("err").cloned() }.unwrap_or(JsVal::Undefined);
                    let next = rm.get("next").cloned().unwrap_or(JsVal::Undefined);
                    self.apply_then(ok, val.clone(), cb, next);
                }
            }
        }
    }
    /// Execute one `.then` continuation: invoke `cb` (or pass through) and
    /// settle `next`.
    fn apply_then(&mut self, ok: bool, val: JsVal, cb: JsVal, next: JsVal) {
            let is_cb = matches!(cb, JsVal::Func(_));
            if is_cb {
                match self.invoke(cb, None, String::new(), alloc::vec![val.clone()]) {
                    Ok(r) => {
                        if promise_is_pending(&r) {
                            if let JsVal::Obj(ro) = &r {
                                let mut fwd = BTreeMap::new();
                                fwd.insert(String::from("ok"), JsVal::Undefined);
                                fwd.insert(String::from("err"), JsVal::Undefined);
                                fwd.insert(String::from("next"), next.clone());
                                fwd.insert(String::from("__forward"), JsVal::Bool(ok));
                                if let ObjKind::Plain(ref mut m) = ro.borrow_mut().kind {
                                    if let Some(JsVal::Obj(ta)) = m.get("__thens").cloned() {
                                        if let ObjKind::Array(ref mut a) = ta.borrow_mut().kind { a.push(obj(ObjKind::Plain(fwd))); }
                                    }
                                }
                            } else { self.settle_promise(&next, true, r); }
                        } else {
                            let rv = is_promise(&r).unwrap_or(r);
                            self.settle_promise(&next, true, rv);
                        }
                    }
                    Err(ee) => {
                        let ev = self.pending_throw.take().unwrap_or(JsVal::Str(String::from("rejected")));
                        let _ = ee;
                        self.settle_promise(&next, false, ev);
                    }
                }
            } else if !ok && matches!(cb, JsVal::Undefined) {
                self.settle_promise(&next, false, val.clone());
            } else {
                self.settle_promise(&next, ok, val.clone());
            }
    }
    /// Drain promise callbacks deferred during module evaluation.
    fn drain_pending_thens(&mut self) {
        let mut guard = 0usize;
        while !self.state.pending_thens.is_empty() {
            guard += 1; if guard > 500 { break; }
            let (ok, err, next, val, rejected) = self.state.pending_thens.remove(0);
            let cb = if rejected { err } else { ok };
            if rejected && matches!(cb, JsVal::Undefined) {
                // pass rejection down
                // emulate rejection pass-through to next
                self.settle_promise(&next, false, val);
            } else {
                self.apply_then(!rejected, val, cb, next);
            }
        }
    }
    fn coll_method(&mut self, coll: &JsVal, is_map: bool, name: &str, args: &[JsVal]) -> Result<JsVal, VmError> {
        let entries: Vec<JsVal> = if is_map {
            match coll { JsVal::Obj(o) => match &o.borrow().kind { ObjKind::Plain(m) => match m.get("__entries") { Some(JsVal::Obj(eo)) => match &eo.borrow().kind { ObjKind::Array(a) => a.clone(), _ => Vec::new() }, _ => Vec::new() }, _ => Vec::new() }, _ => Vec::new() }
        } else {
            match coll { JsVal::Obj(o) => match &o.borrow().kind { ObjKind::Plain(m) => match m.get("__items") { Some(JsVal::Obj(so)) => match &so.borrow().kind { ObjKind::Array(a) => a.clone(), _ => Vec::new() }, _ => Vec::new() }, _ => Vec::new() }, _ => Vec::new() }
        };
        if is_map {
            match name {
                "set" => { let k = args.get(0).cloned().unwrap_or(JsVal::Undefined); let v = args.get(1).cloned().unwrap_or(JsVal::Undefined); self.map_set(coll, &k, v); return Ok(coll.clone()); }
                "get" => {
                    let k = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                    if let Some(i) = Self::map_find(&entries, &k) {
                        if let JsVal::Obj(eo) = &entries[i] { if let ObjKind::Array(a) = &eo.borrow().kind { return Ok(a.get(1).cloned().unwrap_or(JsVal::Undefined)); } }
                    }
                    return Ok(JsVal::Undefined);
                }
                "has" => {
                    let k = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                    return Ok(JsVal::Bool(Self::map_find(&entries, &k).is_some()));
                }
                "delete" => {
                    let k = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                    if let Some(i) = Self::map_find(&entries, &k) {
                        if let JsVal::Obj(o) = coll { if let ObjKind::Plain(ref mut m) = o.borrow_mut().kind { if let Some(JsVal::Obj(eo)) = m.get("__entries").cloned() { if let ObjKind::Array(ref mut a) = eo.borrow_mut().kind { a.remove(i); m.insert(String::from("size"), JsVal::Num(a.len() as f64)); } } } }
                        return Ok(JsVal::Bool(true));
                    }
                    return Ok(JsVal::Bool(false));
                }
                "clear" => {
                    if let JsVal::Obj(o) = coll { if let ObjKind::Plain(ref mut m) = o.borrow_mut().kind { if let Some(JsVal::Obj(eo)) = m.get("__entries").cloned() { if let ObjKind::Array(ref mut a) = eo.borrow_mut().kind { a.clear(); m.insert(String::from("size"), JsVal::Num(0.0)); } } } }
                    return Ok(JsVal::Undefined);
                }
                "keys" => return Ok(obj(ObjKind::Array(entries.iter().filter_map(|p| match p { JsVal::Obj(o) => match &o.borrow().kind { ObjKind::Array(a) => a.get(0).cloned(), _ => None }, _ => None }).collect()))),
                "values" => return Ok(obj(ObjKind::Array(entries.iter().filter_map(|p| match p { JsVal::Obj(o) => match &o.borrow().kind { ObjKind::Array(a) => a.get(1).cloned(), _ => None }, _ => None }).collect()))),
                "entries" => return Ok(obj(ObjKind::Array(entries.clone()))),
                "forEach" => {
                    let f = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                    for p in entries { if let JsVal::Obj(o) = &p { if let ObjKind::Array(a) = &o.borrow().kind { let _ = self.invoke(f.clone(), None, String::new(), alloc::vec![a.get(1).cloned().unwrap_or(JsVal::Undefined), a.get(0).cloned().unwrap_or(JsVal::Undefined), coll.clone()]); } } }
                    return Ok(JsVal::Undefined);
                }
                _ => return Ok(JsVal::Undefined),
            }
        }
        match name {
            "add" => { let v = args.get(0).cloned().unwrap_or(JsVal::Undefined); self.set_add(coll, &v); return Ok(coll.clone()); }
            "has" => { let v = args.get(0).cloned().unwrap_or(JsVal::Undefined); return Ok(JsVal::Bool(entries.iter().any(|x| val_key_eq(x, &v)))); }
            "delete" => {
                let v = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                if let Some(i) = entries.iter().position(|x| val_key_eq(x, &v)) {
                    if let JsVal::Obj(o) = coll { if let ObjKind::Plain(ref mut m) = o.borrow_mut().kind { if let Some(JsVal::Obj(so)) = m.get("__items").cloned() { if let ObjKind::Array(ref mut a) = so.borrow_mut().kind { a.remove(i); m.insert(String::from("size"), JsVal::Num(a.len() as f64)); } } } }
                    return Ok(JsVal::Bool(true));
                }
                return Ok(JsVal::Bool(false));
            }
            "clear" => {
                if let JsVal::Obj(o) = coll { if let ObjKind::Plain(ref mut m) = o.borrow_mut().kind { if let Some(JsVal::Obj(so)) = m.get("__items").cloned() { if let ObjKind::Array(ref mut a) = so.borrow_mut().kind { a.clear(); m.insert(String::from("size"), JsVal::Num(0.0)); } } } }
                return Ok(JsVal::Undefined);
            }
            "values" | "keys" => return Ok(obj(ObjKind::Array(entries.clone()))),
            "entries" => return Ok(obj(ObjKind::Array(entries.iter().map(|v| obj(ObjKind::Array(alloc::vec![v.clone(), v.clone()]))).collect()))),
            "forEach" => {
                let f = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                for v in entries { let _ = self.invoke(f.clone(), None, String::new(), alloc::vec![v.clone(), v, coll.clone()]); }
                return Ok(JsVal::Undefined);
            }
            _ => return Ok(JsVal::Undefined),
        }
    }
    /// Populate a Map/WeakMap (`is_map=true`) or Set/WeakSet from an iterable.
    fn init_map_set(&mut self, coll: &JsVal, init: &JsVal, is_map: bool) -> Result<(), VmError> {
        let mut items: Vec<JsVal> = Vec::new();
        match init {
            JsVal::Obj(o) => match &o.borrow().kind {
                ObjKind::Array(a) => items = a.clone(),
                ObjKind::Plain(m) => {
                    if let Some(JsVal::Obj(eo)) = m.get("__entries") {
                        if let ObjKind::Array(a) = &eo.borrow().kind { for pair in a { items.push(pair.clone()); } }
                    } else if let Some(JsVal::Obj(so)) = m.get("__items") {
                        if let ObjKind::Array(a) = &so.borrow().kind { items = a.clone(); }
                    }
                }
                _ => {}
            },
            _ => {}
        }
        for item in items {
            if is_map {
                let pair = match &item { JsVal::Obj(o) => match &o.borrow().kind { ObjKind::Array(a) => a.clone(), _ => Vec::new() }, _ => Vec::new() };
                let k = pair.get(0).cloned().unwrap_or(JsVal::Undefined);
                let v = pair.get(1).cloned().unwrap_or(JsVal::Undefined);
                self.map_set(coll, &k, v);
            } else {
                self.set_add(coll, &item);
            }
        }
        Ok(())
    }
    fn map_find(entries: &[JsVal], k: &JsVal) -> Option<usize> {
        for (i, pair) in entries.iter().enumerate() {
            if let JsVal::Obj(o) = pair {
                if let ObjKind::Array(a) = &o.borrow().kind {
                    if a.get(0).map(|x| val_key_eq(x, k)).unwrap_or(false) { return Some(i); }
                }
            }
        }
        None
    }
    fn map_set(&mut self, coll: &JsVal, k: &JsVal, v: JsVal) -> JsVal {
        if let JsVal::Obj(o) = coll {
            let entries: Vec<JsVal> = match &o.borrow().kind {
                ObjKind::Plain(m) => match m.get("__entries") { Some(JsVal::Obj(eo)) => match &eo.borrow().kind { ObjKind::Array(a) => a.clone(), _ => Vec::new() }, _ => Vec::new() },
                _ => Vec::new(),
            };
            if let Some(idx) = Self::map_find(&entries, k) {
                if let JsVal::Obj(eo) = &entries[idx] {
                    if let ObjKind::Array(ref mut a) = eo.borrow_mut().kind {
                        if a.len() > 1 { a[1] = v; }
                    }
                }
            } else {
                let pair = obj(ObjKind::Array(alloc::vec![k.clone(), v]));
                if let ObjKind::Plain(ref mut m) = o.borrow_mut().kind {
                    if let Some(JsVal::Obj(eo)) = m.get("__entries").cloned() {
                        if let ObjKind::Array(ref mut a) = eo.borrow_mut().kind { a.push(pair); m.insert(String::from("size"), JsVal::Num(a.len() as f64)); }
                    }
                }
            }
        }
        coll.clone()
    }
    fn set_add(&mut self, coll: &JsVal, v: &JsVal) -> JsVal {
        if let JsVal::Obj(o) = coll {
            let items: Vec<JsVal> = match &o.borrow().kind {
                ObjKind::Plain(m) => match m.get("__items") { Some(JsVal::Obj(so)) => match &so.borrow().kind { ObjKind::Array(a) => a.clone(), _ => Vec::new() }, _ => Vec::new() },
                _ => Vec::new(),
            };
            if !items.iter().any(|x| val_key_eq(x, v)) {
                if let ObjKind::Plain(ref mut m) = o.borrow_mut().kind {
                    if let Some(JsVal::Obj(so)) = m.get("__items").cloned() {
                        if let ObjKind::Array(ref mut a) = so.borrow_mut().kind { a.push(v.clone()); m.insert(String::from("size"), JsVal::Num(a.len() as f64)); }
                    }
                }
            }
        }
        coll.clone()
    }
    /// Fire a click event at the given DOM node, bubbling up the ancestor chain
    /// (React 19 delegates listeners at the root container, so bubbling is
    /// required for handlers attached to inner elements to fire).
    fn fire_click(&mut self, id: usize) -> Result<(), VmError> {
        let mut cur = id;
        let mut guard = 0;
        loop {
            guard += 1; if guard > 64 { break; }
            let listeners = self.state.dom.listeners.get(&cur).cloned().unwrap_or_default();
            if !listeners.is_empty() {
                let target = self.wrap_node(id);
                let current = self.wrap_node(cur);
                for (ev, f) in listeners {
                    if ev == "click" {
                        let e = obj(ObjKind::Plain({
                            let mut m = BTreeMap::new();
                            m.insert(String::from("type"), JsVal::Str(String::from("click")));
                            m.insert(String::from("target"), target.clone());
                            m.insert(String::from("currentTarget"), current.clone());
                            m.insert(String::from("bubbles"), JsVal::Bool(true));
                            m.insert(String::from("button"), JsVal::Num(0.0));
                            m.insert(String::from("defaultPrevented"), JsVal::Bool(false));
                            m.insert(String::from("preventDefault"), JsVal::Func(Rc::new(Func { name: String::from("\u{1}ev\u{1}preventDefault"), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false })));
                            m.insert(String::from("stopPropagation"), JsVal::Func(Rc::new(Func { name: String::from("\u{1}ev\u{1}stopPropagation"), params: Vec::new(), body: Vec::new(), env: self.state.env.clone(), is_async: false })));
                            m
                        }));
                        let rr = self.invoke(f, Some(current.clone()), String::from("click"), alloc::vec![e]);
                    }
                }
            }
            let p = match &self.state.dom.nodes[cur] { ObjKind::Node { parent, .. } => *parent, _ => usize::MAX };
            if p == usize::MAX || p == 0 { break; }
            cur = p;
        }
        Ok(())
    }
    fn node_method(&mut self, id: usize, name: &str, args: &[JsVal]) -> Result<JsVal, VmError> {
        match name {
            "getRootNode" => {
                // The document root is the Document node, not <html>/<body>.
                let mut cur = id;
                loop {
                    if cur == 1 || cur == 2 || cur == 3 { return Ok(self.state.doc_obj.clone()); }
                    let p = match &self.state.dom.nodes[cur] { ObjKind::Node { parent, .. } => *parent, _ => usize::MAX };
                    if p == usize::MAX || p == 0 { break; }
                    cur = p;
                }
                return Ok(self.wrap_node(cur));
            }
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
                self.fire_click(id)?;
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
    fn string_method(&mut self, s: String, name: &str, args: &[JsVal]) -> JsVal {
        let a0 = args.get(0).cloned().unwrap_or(JsVal::Undefined);
        match name {
            "padStart" | "padEnd" => {
                let len = a0.to_num().max(0.0) as usize;
                let pad = args.get(1).map(|v| v.to_str()).unwrap_or_else(|| String::from(" "));
                let cur_len = s.chars().count();
                if cur_len >= len || pad.is_empty() { return JsVal::Str(s); }
                let need = len - cur_len;
                let mut fill = String::new();
                while fill.chars().count() < need { fill.push_str(&pad); }
                let fill: String = fill.chars().take(need).collect();
                JsVal::Str(if name == "padStart" { format!("{}{}", fill, s) } else { format!("{}{}", s, fill) })
            }
            "slice" => {
                let chars: Vec<char> = s.chars().collect();
                let n = chars.len() as i64;
                let mut st = a0.to_num() as i64; if st < 0 { st = (n + st).max(0); }
                let mut en = args.get(1).map(|v| v.to_num() as i64).unwrap_or(n); if en < 0 { en = (n + en).max(0); }
                let st = st.clamp(0, n) as usize; let en = en.clamp(0, n) as usize;
                if st >= en { return JsVal::Str(String::new()); }
                JsVal::Str(chars[st..en].iter().collect())
            }
            "substring" => {
                let chars: Vec<char> = s.chars().collect();
                let n = chars.len() as i64;
                let mut st = a0.to_num() as i64; let mut en = args.get(1).map(|v| v.to_num() as i64).unwrap_or(n);
                st = st.clamp(0, n); en = en.clamp(0, n);
                if st > en { core::mem::swap(&mut st, &mut en); }
                JsVal::Str(chars[st as usize..en as usize].iter().collect())
            }
            "substr" => {
                let chars: Vec<char> = s.chars().collect();
                let n = chars.len() as i64;
                let mut st = a0.to_num() as i64; if st < 0 { st = (n + st).max(0); }
                let len = args.get(1).map(|v| v.to_num() as i64).unwrap_or(n - st);
                let st = st.clamp(0, n) as usize;
                let en = (st as i64 + len.max(0)).clamp(0, n) as usize;
                JsVal::Str(chars[st..en].iter().collect())
            }
            "split" => {
                let sep = a0.to_str();
                let mut out = Vec::new();
                if sep.is_empty() { for c in s.chars() { out.push(JsVal::Str(c.to_string())); } }
                else { for p in s.split(&sep) { out.push(JsVal::Str(String::from(p))); } }
                obj(ObjKind::Array(out))
            }
            "replace" | "replaceAll" => {
                let from = a0.to_str();
                let to = args.get(1).map(|v| v.to_str()).unwrap_or_default();
                if from.is_empty() { return JsVal::Str(s); }
                JsVal::Str(if name == "replaceAll" { s.replace(&from, &to) } else { s.replacen(&from, &to, 1) })
            }
            "toLowerCase" => JsVal::Str(s.to_ascii_lowercase()),
            "toUpperCase" => JsVal::Str(s.to_ascii_uppercase()),
            "trim" => JsVal::Str(String::from(s.trim())),
            "trimStart" => JsVal::Str(String::from(s.trim_start())),
            "trimEnd" => JsVal::Str(String::from(s.trim_end())),
            "startsWith" => JsVal::Bool(s.starts_with(&a0.to_str())),
            "endsWith" => JsVal::Bool(s.ends_with(&a0.to_str())),
            "includes" => JsVal::Bool(s.contains(&a0.to_str())),
            "indexOf" => JsVal::Num(s.find(&a0.to_str()).map(|i| i as f64).unwrap_or(-1.0)),
            "lastIndexOf" => JsVal::Num(s.rfind(&a0.to_str()).map(|i| i as f64).unwrap_or(-1.0)),
            "charAt" => { let i = a0.to_num() as usize; JsVal::Str(s.chars().nth(i).map(|c| c.to_string()).unwrap_or_default()) }
            "charCodeAt" => { let i = a0.to_num() as usize; JsVal::Num(s.chars().nth(i).map(|c| c as u32 as f64).unwrap_or(f64::NAN)) }
            "repeat" => { let n = a0.to_num().max(0.0) as usize; let mut o = String::new(); for _ in 0..n.min(100000) { o.push_str(&s); } JsVal::Str(o) }
            "concat" => { let mut o = s; for a in args { o.push_str(&a.to_str()); } JsVal::Str(o) }
            "at" => { let i = a0.to_num() as i64; let chars: Vec<char> = s.chars().collect(); let n = chars.len() as i64; let idx = if i < 0 { n + i } else { i }; if idx >= 0 && idx < n { JsVal::Str(chars[idx as usize].to_string()) } else { JsVal::Undefined } }
            "toString" | "valueOf" => JsVal::Str(s),
            "localeCompare" => { let o = a0.to_str(); JsVal::Num(if s < o { -1.0 } else if s > o { 1.0 } else { 0.0 }) }
            "normalize" => JsVal::Str(s),
            "match" => JsVal::Null,
            "search" => JsVal::Num(-1.0),
            _ => JsVal::Undefined,
        }
    }
    fn array_method(&mut self, ao: Rc<RefCell<Obj>>, name: &str, args: &[JsVal]) -> Result<JsVal, VmError> {
        let a: Vec<JsVal> = match &ao.borrow().kind { ObjKind::Array(v) => v.clone(), _ => Vec::new() };
        match name {
            "push" => { let mut newv = a; for x in args { newv.push(x.clone()); } if let ObjKind::Array(ref mut v) = ao.borrow_mut().kind { *v = newv; } Ok(JsVal::Num(match &ao.borrow().kind { ObjKind::Array(v) => v.len() as f64, _ => 0.0 })) }
            "pop" => { let mut newv = a; let r = newv.pop().unwrap_or(JsVal::Undefined); if let ObjKind::Array(ref mut v) = ao.borrow_mut().kind { *v = newv; } Ok(r) }
            "shift" => { let mut newv = a; let r = if newv.is_empty() { JsVal::Undefined } else { newv.remove(0) }; if let ObjKind::Array(ref mut v) = ao.borrow_mut().kind { *v = newv; } Ok(r) }
            "unshift" => { let mut newv = args.to_vec(); newv.extend(a); if let ObjKind::Array(ref mut v) = ao.borrow_mut().kind { *v = newv; } Ok(JsVal::Num(match &ao.borrow().kind { ObjKind::Array(v) => v.len() as f64, _ => 0.0 })) }
            "join" => { let sep = args.get(0).map(|v| v.to_str()).unwrap_or_else(|| String::from(",")); let mut o = String::new(); for (i, x) in a.iter().enumerate() { if i > 0 { o.push_str(&sep); } if !x.is_nullish() { o.push_str(&x.to_str()); } } Ok(JsVal::Str(o)) }
            "slice" => {
                let n = a.len() as i64;
                let mut st = args.get(0).map(|v| v.to_num() as i64).unwrap_or(0); if st < 0 { st = (n + st).max(0); }
                let mut en = args.get(1).map(|v| v.to_num() as i64).unwrap_or(n); if en < 0 { en = (n + en).max(0); }
                let st = st.clamp(0, n) as usize; let en = en.clamp(0, n) as usize;
                Ok(obj(ObjKind::Array(if st < en { a[st..en].to_vec() } else { Vec::new() })))
            }
            "splice" => {
                let n = a.len() as i64;
                let mut st = args.get(0).map(|v| v.to_num() as i64).unwrap_or(0); if st < 0 { st = (n + st).max(0); }
                let st = st.clamp(0, n) as usize;
                let dc = args.get(1).map(|v| v.to_num().max(0.0) as usize).unwrap_or(n as usize - st).min(a.len() - st);
                let removed: Vec<JsVal> = a[st..st + dc].to_vec();
                let mut newv = a.clone(); newv.splice(st..st + dc, args.iter().skip(2).cloned());
                if let ObjKind::Array(ref mut v) = ao.borrow_mut().kind { *v = newv; }
                Ok(obj(ObjKind::Array(removed)))
            }
            "indexOf" => { let x = args.get(0).cloned().unwrap_or(JsVal::Undefined); for (i, v) in a.iter().enumerate() { if self.binop("===", v.clone(), x.clone())?.truthy() { return Ok(JsVal::Num(i as f64)); } } Ok(JsVal::Num(-1.0)) }
            "lastIndexOf" => { let x = args.get(0).cloned().unwrap_or(JsVal::Undefined); for i in (0..a.len()).rev() { if self.binop("===", a[i].clone(), x.clone())?.truthy() { return Ok(JsVal::Num(i as f64)); } } Ok(JsVal::Num(-1.0)) }
            "includes" => { let x = args.get(0).cloned().unwrap_or(JsVal::Undefined); for v in &a { if self.binop("===", v.clone(), x.clone())?.truthy() { return Ok(JsVal::Bool(true)); } } Ok(JsVal::Bool(false)) }
            "map" => { let f = args.get(0).cloned().unwrap_or(JsVal::Undefined); let mut out = Vec::new(); for (i, v) in a.iter().enumerate() { out.push(self.invoke(f.clone(), None, String::new(), alloc::vec![v.clone(), JsVal::Num(i as f64), obj(ObjKind::Array(a.clone()))])?); } Ok(obj(ObjKind::Array(out))) }
            "filter" => { let f = args.get(0).cloned().unwrap_or(JsVal::Undefined); let mut out = Vec::new(); for (i, v) in a.iter().enumerate() { if self.invoke(f.clone(), None, String::new(), alloc::vec![v.clone(), JsVal::Num(i as f64), obj(ObjKind::Array(a.clone()))])?.truthy() { out.push(v.clone()); } } Ok(obj(ObjKind::Array(out))) }
            "forEach" => { let f = args.get(0).cloned().unwrap_or(JsVal::Undefined); for (i, v) in a.iter().enumerate() { let _ = self.invoke(f.clone(), None, String::new(), alloc::vec![v.clone(), JsVal::Num(i as f64), obj(ObjKind::Array(a.clone()))])?; } Ok(JsVal::Undefined) }
            "find" => { let f = args.get(0).cloned().unwrap_or(JsVal::Undefined); for (i, v) in a.iter().enumerate() { if self.invoke(f.clone(), None, String::new(), alloc::vec![v.clone(), JsVal::Num(i as f64), obj(ObjKind::Array(a.clone()))])?.truthy() { return Ok(v.clone()); } } Ok(JsVal::Undefined) }
            "findIndex" => { let f = args.get(0).cloned().unwrap_or(JsVal::Undefined); for (i, v) in a.iter().enumerate() { if self.invoke(f.clone(), None, String::new(), alloc::vec![v.clone(), JsVal::Num(i as f64), obj(ObjKind::Array(a.clone()))])?.truthy() { return Ok(JsVal::Num(i as f64)); } } Ok(JsVal::Num(-1.0)) }
            "some" => { let f = args.get(0).cloned().unwrap_or(JsVal::Undefined); for (i, v) in a.iter().enumerate() { if self.invoke(f.clone(), None, String::new(), alloc::vec![v.clone(), JsVal::Num(i as f64), obj(ObjKind::Array(a.clone()))])?.truthy() { return Ok(JsVal::Bool(true)); } } Ok(JsVal::Bool(false)) }
            "every" => { let f = args.get(0).cloned().unwrap_or(JsVal::Undefined); for (i, v) in a.iter().enumerate() { if !self.invoke(f.clone(), None, String::new(), alloc::vec![v.clone(), JsVal::Num(i as f64), obj(ObjKind::Array(a.clone()))])?.truthy() { return Ok(JsVal::Bool(false)); } } Ok(JsVal::Bool(true)) }
            "reduce" => { let f = args.get(0).cloned().unwrap_or(JsVal::Undefined); let mut acc = args.get(1).cloned().unwrap_or(JsVal::Undefined); let start = if args.len() > 1 { 0 } else { 1 }; if args.len() <= 1 && !a.is_empty() { acc = a[0].clone(); } for (i, v) in a.iter().enumerate().skip(start) { acc = self.invoke(f.clone(), None, String::new(), alloc::vec![acc, v.clone(), JsVal::Num(i as f64), obj(ObjKind::Array(a.clone()))])?; } Ok(acc) }
            "sort" => {
                let f = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                let mut newv = a;
                // simple insertion sort using comparator or default string compare
                let n = newv.len();
                for i in 1..n {
                    let mut j = i;
                    while j > 0 {
                        let ord = if matches!(f, JsVal::Func(_)) {
                            self.invoke(f.clone(), None, String::new(), alloc::vec![newv[j - 1].clone(), newv[j].clone()])?.to_num()
                        } else {
                            let x = newv[j - 1].to_str(); let y = newv[j].to_str();
                            if x < y { -1.0 } else if x > y { 1.0 } else { 0.0 }
                        };
                        if ord > 0.0 { newv.swap(j - 1, j); j -= 1; } else { break; }
                    }
                }
                if let ObjKind::Array(ref mut v) = ao.borrow_mut().kind { *v = newv.clone(); }
                Ok(obj(ObjKind::Array(newv)))
            }
            "reverse" => { let mut newv = a; newv.reverse(); if let ObjKind::Array(ref mut v) = ao.borrow_mut().kind { *v = newv.clone(); } Ok(obj(ObjKind::Array(newv))) }
            "concat" => { let mut out = a; for x in args { if let JsVal::Obj(o) = x { if let ObjKind::Array(v) = &o.borrow().kind { out.extend(v.clone()); continue; } } out.push(x.clone()); } Ok(obj(ObjKind::Array(out))) }
            "flat" => { let depth = args.get(0).map(|v| v.to_num() as i32).unwrap_or(1); fn flatten(v: &[JsVal], d: i32, out: &mut Vec<JsVal>) { for x in v { if d > 0 { if let JsVal::Obj(o) = x { if let ObjKind::Array(a) = &o.borrow().kind { flatten(a, d - 1, out); continue; } } } out.push(x.clone()); } } let mut out = Vec::new(); flatten(&a, depth, &mut out); Ok(obj(ObjKind::Array(out))) }
            "flatMap" => { let f = args.get(0).cloned().unwrap_or(JsVal::Undefined); let mut out = Vec::new(); for (i, v) in a.iter().enumerate() { let r = self.invoke(f.clone(), None, String::new(), alloc::vec![v.clone(), JsVal::Num(i as f64)])?; if let JsVal::Obj(o) = &r { if let ObjKind::Array(av) = &o.borrow().kind { out.extend(av.clone()); continue; } } out.push(r); } Ok(obj(ObjKind::Array(out))) }
            "fill" => { let v = args.get(0).cloned().unwrap_or(JsVal::Undefined); let mut newv = a; for x in newv.iter_mut() { *x = v.clone(); } if let ObjKind::Array(ref mut vv) = ao.borrow_mut().kind { *vv = newv.clone(); } Ok(obj(ObjKind::Array(newv))) }
            "at" => { let i = args.get(0).map(|v| v.to_num() as i64).unwrap_or(0); let n = a.len() as i64; let idx = if i < 0 { n + i } else { i }; Ok(if idx >= 0 && idx < n { a[idx as usize].clone() } else { JsVal::Undefined }) }
            "keys" => Ok(obj(ObjKind::Array((0..a.len()).map(|i| JsVal::Num(i as f64)).collect()))),
            "values" => Ok(obj(ObjKind::Array(a))),
            "entries" => Ok(obj(ObjKind::Array(a.iter().enumerate().map(|(i, v)| obj(ObjKind::Array(alloc::vec![JsVal::Num(i as f64), v.clone()]))).collect()))),
            "toString" => { let mut o = String::new(); for (i, x) in a.iter().enumerate() { if i > 0 { o.push(','); } if !x.is_nullish() { o.push_str(&x.to_str()); } } Ok(JsVal::Str(o)) }
            "toSorted" => self.array_method(ao, "sort", args),
            _ => Ok(JsVal::Undefined),
        }
    }
    fn number_method(&mut self, n: f64, name: &str, args: &[JsVal]) -> JsVal {
        match name {
            "toFixed" => {
                let d = args.get(0).map(|v| v.to_num() as usize).unwrap_or(0);
                let s = format!("{:.*}", d, n);
                JsVal::Str(s)
            }
            "toString" => {
                let radix = args.get(0).map(|v| v.to_num() as i64).unwrap_or(10);
                if radix == 10 || !(2..=36).contains(&radix) { return JsVal::Str(JsVal::Num(n).to_str()); }
                let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
                let neg = n < 0.0;
                let mut v = if neg { -n } else { n } as u64;
                if v == 0 { return JsVal::Str(String::from("0")); }
                let mut out: Vec<u8> = Vec::new();
                while v > 0 { out.push(digits[(v % radix as u64) as usize]); v /= radix as u64; }
                if neg { out.push(b'-'); }
                out.reverse();
                JsVal::Str(String::from_utf8_lossy(&out).into_owned())
            }
            "toPrecision" => JsVal::Str(JsVal::Num(n).to_str()),
            "valueOf" => JsVal::Num(n),
            _ => JsVal::Undefined,
        }
    }
    fn define_property_desc(&mut self, target: &JsVal, key: &str, dd: &Rc<RefCell<Obj>>) {
        let (value, getter, setter, has_get, has_set) = {
            let b = dd.borrow();
            if let ObjKind::Plain(dm) = &b.kind {
                let has_get = dm.contains_key("get") || dm.contains_key("set");
                (dm.get("value").cloned(), dm.get("get").cloned(), dm.get("set").cloned(), has_get, has_get)
            } else { (None, None, None, false, false) }
        };
        if let JsVal::Obj(o) = target {
            if has_get {
                let d = PropDesc { getter, setter, writable: false, enumerable: true, configurable: true };
                o.borrow_mut().desc.insert(String::from(key), d);
                return;
            }
            if let Some(v) = value {
                if let ObjKind::Plain(ref mut m) = o.borrow_mut().kind { m.insert(String::from(key), v); }
            }
        }
    }
    fn own_descriptor(&self, target: &JsVal, key: &str) -> Option<JsVal> {
        if let JsVal::Obj(o) = target {
            let b = o.borrow();
            if let Some(d) = b.desc.get(key) {
                let mut dm = BTreeMap::new();
                dm.insert(String::from("configurable"), JsVal::Bool(d.configurable));
                dm.insert(String::from("enumerable"), JsVal::Bool(d.enumerable));
                if let Some(g) = &d.getter { dm.insert(String::from("get"), g.clone()); }
                if let Some(st) = &d.setter { dm.insert(String::from("set"), st.clone()); }
                return Some(obj(ObjKind::Plain(dm)));
            }
            if let ObjKind::Plain(m) = &b.kind {
                if let Some(v) = m.get(key) {
                    let mut dm = BTreeMap::new();
                    dm.insert(String::from("value"), v.clone());
                    dm.insert(String::from("writable"), JsVal::Bool(true));
                    dm.insert(String::from("enumerable"), JsVal::Bool(true));
                    dm.insert(String::from("configurable"), JsVal::Bool(true));
                    return Some(obj(ObjKind::Plain(dm)));
                }
            }
        }
        None
    }
    /// Resolve a possibly dotted value path in the current environment.
    fn resolve_path(&mut self, path: &str) -> Option<JsVal> {
        let mut parts = path.split('.');
        let first = parts.next()?;
        let mut cur = self.state.env.get(first)?;
        for part in parts {
            cur = self.get_prop(&cur, part).ok()?;
            if matches!(cur, JsVal::Undefined) { return None; }
        }
        Some(cur)
    }
    fn init_class_fields(&mut self, inst: &JsVal, def: &ClassDef) -> Result<(), VmError> {
        if def.fields.is_empty() { return Ok(()); }
        let prev = self.state.env.clone();
        let env = prev.child();
        env.declare("this", inst.clone());
        self.state.env = env;
        let mut vals: Vec<(String, JsVal)> = Vec::new();
        for (nm, init) in &def.fields {
            let v = match init { Some(e) => self.eval(e).unwrap_or(JsVal::Undefined), None => JsVal::Undefined };
            vals.push((nm.clone(), v));
        }
        self.state.env = prev;
        if let JsVal::Obj(io) = inst {
            if let ObjKind::Plain(ref mut im) = io.borrow_mut().kind {
                for (k, v) in vals { im.insert(k, v); }
            }
        }
        Ok(())
    }
    fn make_class(&mut self, name: &str, sup: Option<String>, members: Vec<ClassMember>) -> Result<JsVal, VmError> {
        let super_ctor: Option<JsVal> = match &sup { Some(path) => self.resolve_path(path), None => None };
        // Prototype object with methods and accessors.
        let proto = obj(ObjKind::Plain(BTreeMap::new()));
        let super_proto: Option<JsVal> = match &super_ctor {
            Some(JsVal::Func(sf)) => {
                let k = Rc::as_ptr(sf) as usize;
                self.state.func_protos.get(&k).cloned()
            }
            Some(JsVal::Obj(so)) => {
                let b = so.borrow();
                match &b.kind { ObjKind::Plain(m) => m.get("prototype").cloned(), _ => None }
            }
            _ => None,
        };
        if let Some(sp) = super_proto {
            if let JsVal::Obj(po) = &proto { if let ObjKind::Plain(ref mut pm) = po.borrow_mut().kind { pm.insert(String::from("__proto__"), sp); } }
        }
        let mut ctor_member: Option<(Vec<String>, Vec<Stmt>)> = None;
        let mut fields: Vec<(String, Option<Expr>)> = Vec::new();
        let mut statics: BTreeMap<String, JsVal> = BTreeMap::new();
        let mut accessors: Vec<(String, bool, JsVal)> = Vec::new();
        let class_env = self.state.env.clone();
        for mem in members {
            match mem {
                ClassMember::Method(mn, params, body, is_static) => {
                    let is_async_m = mn.starts_with("\u{1}async\u{1}");
                    let is_get = mn.starts_with("\u{1}get\u{1}");
                    let is_set = mn.starts_with("\u{1}set\u{1}");
                    let real = if is_async_m { mn[7..].to_string() } else if is_get || is_set { mn[3..].to_string() } else { mn.clone() };
                    let f = JsVal::Func(Rc::new(Func { name: real.clone(), params: params.clone(), body: body.clone(), env: class_env.clone(), is_async: is_async_m }));
                    if real == "constructor" && !is_static { ctor_member = Some((params, body)); continue; }
                    if is_static { statics.insert(real.clone(), f); }
                    else if is_get || is_set { accessors.push((real, is_get, f)); }
                    else { if let JsVal::Obj(po) = &proto { if let ObjKind::Plain(ref mut pm) = po.borrow_mut().kind { pm.insert(real, f); } } }
                }
                ClassMember::Field(fn_, init, is_static) => {
                    if is_static {
                        let v = match &init { Some(e) => self.eval(e)?, None => JsVal::Undefined };
                        statics.insert(fn_, v);
                    } else { fields.push((fn_, init)); }
                }
            }
        }
        for (nm, is_get, f) in accessors {
            if let JsVal::Obj(po) = &proto { if let ObjKind::Plain(ref mut pm) = po.borrow_mut().kind { pm.insert(nm, f); } }
        }
        // Constructor body: explicit constructor or implicit `super(...args)`.
        let (params, body) = match ctor_member {
            Some(c) => c,
            None => (Vec::new(), Vec::new()),
        };
        let ctor = Rc::new(Func { name: String::from(name), params, body, env: class_env, is_async: false });
        let key = Rc::as_ptr(&ctor) as usize;
        self.state.func_protos.insert(key, proto);
        self.state.class_statics.insert(key, statics);
        self.state.class_defs.insert(key, ClassDef { super_ctor, fields });
        Ok(JsVal::Func(ctor))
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
            "getElementsByTagName" => {
                let tag = args.get(0).map(|v| v.to_str()).unwrap_or_default().to_ascii_lowercase();
                let all = self.state.dom.query(0, "*");
                let mut out = Vec::new();
                for id in all {
                    if let ObjKind::Node { tag: t, .. } = &self.state.dom.nodes[id] {
                        if tag == "*" || t.eq_ignore_ascii_case(&tag) { out.push(self.wrap_node(id)); }
                    }
                }
                Ok(obj(ObjKind::Array(out)))
            }
            "getElementsByClassName" => {
                let cls = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let all = self.state.dom.query(0, &format!(".{}", cls.replace(' ', ".")));
                Ok(obj(ObjKind::Array(all.into_iter().map(|x| self.wrap_node(x)).collect())))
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
    fn dispatch_window_call(&mut self, name: &str, args: &[JsVal]) -> Result<JsVal, VmError> {
        match name {
            "addEventListener" => {
                let ev = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let f = args.get(1).cloned().unwrap_or(JsVal::Undefined);
                self.state.window_listeners.push((ev.clone(), f));
                if ev == "storage" { self.state.window_listeners.push((ev, args.get(2).cloned().unwrap_or(JsVal::Undefined))); }
                return Ok(JsVal::Undefined);
            }
            "removeEventListener" => {
                let ev = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let f = args.get(1).cloned().unwrap_or(JsVal::Undefined);
                self.state.window_listeners.retain(|(e, cb)| !(e == &ev && same_ref(cb, &f)));
                return Ok(JsVal::Undefined);
            }
            "dispatchEvent" => {
                let ev = args.get(0).cloned().unwrap_or(JsVal::Undefined);
                let ty = if let JsVal::Obj(o) = &ev { if let ObjKind::Plain(m) = &o.borrow().kind { m.get("type").map(|v| v.to_str()).unwrap_or_default() } else { String::new() } } else { String::new() };
                let list: Vec<JsVal> = self.state.window_listeners.iter().filter(|(e, _)| *e == ty).map(|(_, f)| f.clone()).collect();
                for f in list.iter().cloned() {
                    let rr = self.invoke(f, Some(self.state.window_obj.clone()), ty.clone(), alloc::vec![ev.clone()]);
                }
                let prevented = if let JsVal::Obj(o) = &ev { if let ObjKind::Plain(m) = &o.borrow().kind { matches!(m.get("defaultPrevented"), Some(JsVal::Bool(true))) } else { false } } else { false };
                return Ok(JsVal::Bool(!prevented));
            }
            _ => return self.dispatch_global_call(name, args),
        }
    }
    fn dispatch_global_call(&mut self, name: &str, args: &[JsVal]) -> Result<JsVal, VmError> {
        match name {
            "setTimeout" | "setInterval" | "requestAnimationFrame" | "setImmediate" | "queueMicrotask" | "requestIdleCallback" => {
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
            "Error" | "TypeError" | "RangeError" | "ReferenceError" | "SyntaxError" | "URIError" => {
                let msg = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                Ok(obj(ObjKind::Plain({
                    let mut m = BTreeMap::new(); m.insert(String::from("message"), JsVal::Str(msg)); m.insert(String::from("name"), JsVal::Str(String::from(name))); m
                })))
            }
            "Symbol" => {
                let desc = args.get(0).map(|v| v.to_str()).unwrap_or_default();
                let n = self.state.symbol_seq;
                self.state.symbol_seq += 1;
                Ok(JsVal::Sym(format!("@@sym{}:{}", n, desc)))
            }
            "String" => Ok(JsVal::Str(args.get(0).map(|v| v.to_str()).unwrap_or_default())),
            "Number" => Ok(JsVal::Num(args.get(0).map(|v| v.to_num()).unwrap_or(0.0))),
            "Boolean" => Ok(JsVal::Bool(args.get(0).map(|v| v.truthy()).unwrap_or(false))),
            "Object" => Ok(args.get(0).cloned().unwrap_or_else(|| obj(ObjKind::Plain(BTreeMap::new())))),
            "Array" => Ok(obj(ObjKind::Array(args.to_vec()))),
            _ => Ok(JsVal::Undefined),
        }
    }
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn parse_iso_date(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    if b.len() < 10 { return None; }
    let y: i64 = s.get(0..4)?.parse().ok()?;
    let mo: i64 = s.get(5..7)?.parse().ok()?;
    let d: i64 = s.get(8..10)?.parse().ok()?;
    let mut ms = days_from_civil(y, mo, d) as f64 * 86400000.0;
    if b.len() >= 19 && (b[10] == b'T' || b[10] == b' ') {
        let hh: f64 = s.get(11..13)?.parse().ok()?;
        let mm: f64 = s.get(14..16)?.parse().ok()?;
        let ss: f64 = s.get(17..19)?.parse().ok()?;
        ms += (hh * 3600.0 + mm * 60.0 + ss) * 1000.0;
    }
    Some(ms)
}
/// Key equality for Map/Set: SameValueZero (primitives by value, objects by ref).
fn val_key_eq(a: &JsVal, b: &JsVal) -> bool {
    match (a, b) {
        (JsVal::Undefined, JsVal::Undefined) | (JsVal::Null, JsVal::Null) => true,
        (JsVal::Bool(x), JsVal::Bool(y)) => x == y,
        (JsVal::Num(x), JsVal::Num(y)) => x == y || (x.is_nan() && y.is_nan()),
        (JsVal::Str(x), JsVal::Str(y)) => x == y,
        (JsVal::Sym(x), JsVal::Sym(y)) => x == y,
        (JsVal::Obj(_), JsVal::Obj(_)) | (JsVal::Func(_), JsVal::Func(_)) => same_ref(a, b),
        _ => false,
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
        JsVal::Sym(s) => JVal::Str(format!("Symbol({})", s)),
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
        env.declare("Object", obj(ObjKind::Native(String::from("Object"))));
        env.declare("Array", obj(ObjKind::Native(String::from("Array"))));
        env.declare("Proxy", obj(ObjKind::Native(String::from("Proxy"))));
        env.declare("Symbol", obj(ObjKind::Native(String::from("Symbol"))));
        env.declare("Map", obj(ObjKind::Native(String::from("Map"))));
        env.declare("Set", obj(ObjKind::Native(String::from("Set"))));
        env.declare("WeakMap", obj(ObjKind::Native(String::from("WeakMap"))));
        env.declare("WeakSet", obj(ObjKind::Native(String::from("WeakSet"))));
        env.declare("localStorage", obj(ObjKind::Native(String::from("storage"))));
        env.declare("sessionStorage", obj(ObjKind::Native(String::from("storage"))));
        env.declare("navigator", obj(ObjKind::Native(String::from("navigator"))));
        env.declare("Date", obj(ObjKind::Native(String::from("Date"))));
        env.declare("performance", obj(ObjKind::Native(String::from("performance"))));
        env.declare("MessageChannel", obj(ObjKind::Native(String::from("MessageChannel"))));
        env.declare("location", obj(ObjKind::Native(String::from("location"))));
        // Timers / scheduling globals: real callable function values so
        // `typeof queueMicrotask === "function"` and `var q = queueMicrotask`.
        for tname in ["setTimeout", "setInterval", "clearTimeout", "clearInterval", "queueMicrotask", "requestAnimationFrame", "cancelAnimationFrame", "setImmediate", "requestIdleCallback", "alert", "confirm", "prompt", "parseInt", "parseFloat", "isNaN", "encodeURIComponent", "decodeURIComponent"] {
            let f = Func { name: format!("\u{1}glob\u{1}{}", tname), params: Vec::new(), body: Vec::new(), env: env.clone(), is_async: false };
            env.declare(tname, JsVal::Func(Rc::new(f)));
        }
        JsState { dom: Dom::new(), env, window_obj, doc_obj, timers: Vec::new(), now: 0.0, modules: BTreeMap::new(), last_resolved: None, storage: BTreeMap::new(), func_protos: BTreeMap::new(), cookies: String::new(), bound_funcs: BTreeMap::new(), native_receivers: BTreeMap::new(), node_refs: RefCell::new(BTreeMap::new()), class_defs: BTreeMap::new(), class_statics: BTreeMap::new(), window_props: BTreeMap::new(), current_module: None, loaded_modules: Vec::new(), last_module_path: None, window_listeners: Vec::new(), symbol_intern: BTreeMap::new(), symbol_seq: 0, pending_thens: Vec::new() }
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
        let v = JsVal::Obj(Rc::new(RefCell::new(Obj { kind: ObjKind::Bridge(*objref), desc: BTreeMap::new(), props: BTreeMap::new() })));
        state.env.declare(name, v);
    }
    let mut it = Interp { vm, state, depth: 0, steps: 0, last_returned: false, pending_throw: None, call_stack: Vec::new(), loop_label: None, current_module: None };
    let before_exports: usize = it.state.modules.values().map(|m| match m { JsVal::Obj(o) => match &o.borrow().kind { ObjKind::Plain(p) => p.len(), _ => 0 }, _ => 0 }).sum();
    match it.run_program(&prog) {
        Ok(v) => {
            let _ = (before_exports, after_exports_of(&it));
            // Run queued timers (bounded).
            let mut guard = 0;
            loop {
                guard += 1; if guard > 2000 { break; }
                // Run queued timers/microtasks (bounded); inside a module body
                // defer only the drains (load_module drains after exports).
                if !it.state.timers.is_empty() {
                    let (_, f) = it.state.timers.remove(0);
                    it.steps = 0;
                    let _ = it.invoke(f, None, String::new(), Vec::new());
                    continue;
                }
                if it.state.current_module.is_none() { it.drain_pending_thens(); }
                if it.state.timers.is_empty() { break; }
            }
            v
        }
        Err(_) => JsVal::Undefined,
    }
}

/// Dispatch a method call on a document/window native object (used when the
/// evaluator calls `document.getElementById(...)` etc.).
pub fn call_native_method(vm: &mut Vm, state: &mut JsState, kind: &str, name: &str, args: &[JsVal]) -> JsVal {
    let mut it = Interp { vm, state, depth: 0, steps: 0, last_returned: false, pending_throw: None, call_stack: Vec::new(), loop_label: None, current_module: None };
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
fn visible_text(dom: &Dom, id: usize) -> String {
    match &dom.nodes[id] {
        ObjKind::Node { kind, tag, children, text, .. } => {
            if *kind == NodeKind::Text { return text.clone(); }
            let t = tag.to_ascii_lowercase();
            if t == "style" || t == "script" || t == "noscript" || t == "template" { return String::new(); }
            let mut out = String::new();
            for c in children {
                let s = visible_text(dom, *c);
                let st = s.trim();
                if st.is_empty() { continue; }
                if !out.is_empty() { out.push('\n'); }
                out.push_str(st);
            }
            out
        }
        _ => String::new(),
    }
}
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
    let text = visible_text(&state.dom, 3);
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
    // Persist the page state so later taps/evaluateJavascript operate on the
    // same DOM (React state, event listeners, localStorage-backed stores).
    let sid = web_states().len() + 1;
    let bridges_saved = bridges.clone();
    web_states().push(state);
    web_bridges().push(bridges_saved);
    let mut out = String::from("{");
    out.push_str("\"text\":"); out.push_str(&crate::jsbridge::escape_json(&text));
    out.push_str(",\"title\":"); out.push_str(&crate::jsbridge::escape_json(&title));
    out.push_str(",\"html\":\"\"");
    out.push_str(&alloc::format!(",\"sid\":{}", sid));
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
        if let Some(ni) = skip_noncode(src, i) { i = ni; continue; }
        // Find the keyword "import" at a statement boundary.
        if b[i] == b'i' && i + 6 <= b.len() && &b[i..i + 6] == b"import" {
            let prev_ok = i == 0 || matches!(b[i - 1], b'\n' | b';' | b' ' | b'\t' | b'}');
            let after = i + 6;
            let next_ok = after < b.len() && (b[after].is_ascii_whitespace() || b[after] == b'{' || b[after] == b'*' || b[after] == b'\'' || b[after] == b'"');
            if prev_ok && next_ok {
                let mut j = after;
                while j < b.len() && b[j].is_ascii_whitespace() { j += 1; }
                if j < b.len() && b[j] == b'(' {
                    // Dynamic import(): skip the whole expression to the matching ')'.
                    let mut d = 0i32; let mut k = j;
                    while k < b.len() {
                        let ch = b[k];
                        if ch == b'(' { d += 1; } else if ch == b')' { d -= 1; if d == 0 { k += 1; break; } }
                        else if ch == b'"' || ch == b'\'' { let q = ch; k += 1; while k < b.len() && b[k] != q { if b[k] == b'\\' && k + 1 < b.len() { k += 2; } else { k += 1; } } }
                        k += 1;
                    }
                    i = k; continue;
                }
                if j < b.len() && b[j] != b'.' {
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
/// For the textual module scanners: if `i` begins a string literal, template
/// literal, comment or regex literal, return the index just past it.
fn skip_noncode(src: &str, i: usize) -> Option<usize> {
    let b = src.as_bytes();
    let c = b[i];
    if c == b'"' || c == b'\'' {
        let q = c; let mut k = i + 1;
        while k < b.len() && b[k] != q { if b[k] == b'\\' && k + 1 < b.len() { k += 2; } else { k += 1; } }
        return Some((k + 1).min(b.len()));
    }
    if c == b'`' {
        let (_, _, ni) = scan_template(src, i);
        return Some(ni);
    }
    if c == b'/' && i + 1 < b.len() && b[i + 1] == b'/' {
        let mut k = i + 2; while k < b.len() && b[k] != b'\n' { k += 1; }
        return Some(k);
    }
    if c == b'/' && i + 1 < b.len() && b[i + 1] == b'*' {
        let mut k = i + 2; while k + 1 < b.len() && !(b[k] == b'*' && b[k + 1] == b'/') { k += 1; }
        return Some((k + 2).min(b.len()));
    }
    if c == b'/' {
        // Regex literal? Look at previous non-space significant char.
        let mut p = i;
        while p > 0 && (b[p - 1] == b' ' || b[p - 1] == b'\n' || b[p - 1] == b'\t' || b[p - 1] == b'\r') { p -= 1; }
        let prev = if p == 0 { 0u8 } else { b[p - 1] };
        let prev_ok = matches!(prev, 0 | b'=' | b'(' | b'[' | b',' | b':' | b';' | b'!' | b'&' | b'|' | b'?' | b'{' | b'}' | b'+' | b'-' | b'*' | b'%' | b'^' | b'~' | b'<' | b'>');
        if prev_ok && i + 1 < b.len() && b[i + 1] != b'=' {
            let mut k = i + 1; let mut cls = false; let mut ok = false;
            while k < b.len() {
                let ch = b[k];
                if ch == b'\\' && k + 1 < b.len() { k += 2; continue; }
                if ch == b'\n' { break; }
                if ch == b'[' { cls = true; } else if ch == b']' { cls = false; } else if ch == b'/' && !cls { ok = true; break; }
                k += 1;
            }
            if ok { k += 1; while k < b.len() && (b[k] as char).is_ascii_alphabetic() { k += 1; } return Some(k); }
        }
    }
    None
}

fn rewrite_module(path: &str, src: &str) -> String {
    let mut out = String::new();
    let b = src.as_bytes();
    let mut i = 0;
    let mut exports: Vec<(String, String)> = Vec::new();
    while i < b.len() {
        // Skip string literals, template literals and comments verbatim: words
        // like `import`/`export` inside them are data, not syntax (bundles
        // contain documentation text such as `import ws from "ws"`).
        if let Some(ni) = skip_noncode(src, i) {
            out.push_str(&src[i..ni]); i = ni; continue;
        }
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
        if let Some(ni) = skip_noncode(src, i) { i = ni; continue; }
        // Skip static import statements (their module specifier strings must
        // not be treated as code by the export scanner).
        if i + 6 <= b.len() && &b[i..i + 6] == b"import" {
            let mut ls = i;
            while ls > 0 && b[ls - 1] == b' ' { ls -= 1; }
            let at_stmt = ls == 0 || matches!(b[ls - 1], b'\n' | b';' | b'}');
            if at_stmt {
                let after = i + 6;
                if after < b.len() && b[after] != b'(' && b[after] != b'.' {
                    let mut k = after;
                    while k < b.len() && b[k] != b';' && b[k] != b'\n' { k += 1; }
                    if k < b.len() && b[k] == b';' { k += 1; }
                    i = k; continue;
                }
            }
        }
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
    if depth > 16 || visited.iter().any(|p| p == path) || state.loaded_modules.iter().any(|p| p == path) { return; }
    visited.push(String::from(path));
    state.loaded_modules.push(String::from(path));
    let data = match vm.host.asset_open(path) { Some(d) => d, None => { vm.host.log("JS", &alloc::format!("missing {}", path)); return; } };
    let body = match core::str::from_utf8(&data) { Ok(s) => String::from(s), Err(_) => return };
    for spec in scan_imports(&body) {
        let dep = resolve_relative(path, &spec);
        load_module(vm, state, bridges, &dep, visited, depth + 1);
    }
    let rewritten = rewrite_module(path, &body);
    // ES modules have their own top-level scope: top-level declarations must
    // not leak into (or be shadowed by) other modules. `window`/`document`
    // and builtin globals resolve through the parent chain.
    let prev_env = state.env.clone();
    state.env = prev_env.child();
    state.last_module_path = Some(String::from(path));
    let prev_mod = state.current_module.replace(String::from(path));
    if !state.modules.contains_key(path) { state.modules.insert(String::from(path), obj(ObjKind::Plain(BTreeMap::new()))); }
    let _rv = eval_script(vm, state, &rewritten, bridges);
    state.current_module = prev_mod;
    // Register named exports (`export { a as b }`, `export function f`) as a
    // separate small script: the large-bundle parser may desynchronize before
    // reaching appended export calls.
    let exp_script = export_script(path, &body);
    if !exp_script.is_empty() { let r = eval_script(vm, state, &exp_script, bridges); let _ = r; }
    // Resolve deferred dynamic import() promises now that exports exist.
    {
        let mut it = Interp { vm, state, depth: 0, steps: 0, last_returned: false, pending_throw: None, call_stack: Vec::new(), loop_label: None, current_module: None };
        let mut guard = 0;
        loop {
            guard += 1; if guard > 500 { break; }
            it.drain_pending_thens();
                        if it.state.timers.is_empty() { break; }
            let (_, f) = it.state.timers.remove(0);
            it.steps = 0;
            let _ = it.invoke(f, None, String::new(), Vec::new());
        }
    }
    state.env = prev_env;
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
/// Find the deepest element node whose text content (trimmed) equals `label`.
fn find_node_by_text(dom: &Dom, root: usize, label: &str) -> Option<usize> {
    let mut best: Option<usize> = None;
    fn walk(dom: &Dom, id: usize, label: &str, best: &mut Option<usize>) {
        if let ObjKind::Node { kind, tag, children, .. } = &dom.nodes[id] {
            if *kind == NodeKind::Element {
                let t = dom.text_content(id);
                if t.trim() == label { *best = Some(id); }
            }
            let _ = tag;
            for c in children { walk(dom, *c, label, best); }
        }
    }
    walk(dom, root, label, &mut best);
    best
}
// Persistent WebView page states (single-threaded VM): the Kotlin WebView
// keeps the state id returned by nativeLoadHtml and passes it back for taps
// and evaluateJavascript calls.
static mut WEB_STATES: Vec<JsState> = Vec::new();
static mut WEB_BRIDGES: Vec<BTreeMap<String, Val>> = Vec::new();

fn web_states() -> &'static mut Vec<JsState> { unsafe { &mut *core::ptr::addr_of_mut!(WEB_STATES) } }
fn web_bridges() -> &'static mut Vec<BTreeMap<String, Val>> { unsafe { &mut *core::ptr::addr_of_mut!(WEB_BRIDGES) } }

/// Click the element containing the given visible line text (used by the
/// Kotlin WebView fallback when a tap lands on a line of rendered DOM text).
pub fn native_webview_tap_line(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let sid = args.get(1).copied().unwrap_or(Val::Ref(0)).as_int() as usize;
    let line = vm.str_of(args.get(2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let idx = sid.saturating_sub(1);
    let bridges = web_bridges().get(idx).cloned().unwrap_or_default();
    let mut out = String::from("{}");
    let mut state_opt = web_states().get_mut(idx).map(|st| core::mem::replace(st, JsState::new()));
    if let Some(mut state) = state_opt.take() {
        // Find the deepest element whose text matches (preferred) or contains
        // the clicked line. Compute text once per node bottom-up: calling
        // text_content for every element is O(n^2) on large React trees.
        let want = line.trim().to_string();
        let mut target: Option<usize> = None;
        if !want.is_empty() {
            let n = state.dom.nodes.len();
            let mut texts: Vec<String> = alloc::vec![String::new(); n];
            // Nodes are appended after their parents in most cases; iterate in
            // reverse so children are computed before parents, then a forward
            // pass fixes any remaining ordering (inserted nodes).
            for _pass in 0..2 {
                for id in (0..n).rev() {
                    let (kind, own, kids, tag) = match &state.dom.nodes[id] {
                        ObjKind::Node { kind, text, children, tag, .. } => (*kind, text.clone(), children.clone(), tag.clone()),
                        _ => continue,
                    };
                    let t = tag.to_ascii_lowercase();
                    let mut out = String::new();
                    if kind == NodeKind::Text { out = own; }
                    else if t != "style" && t != "script" && t != "noscript" && t != "template" {
                        for c in kids { let cs = texts[c].trim(); if cs.is_empty() { continue; } if !out.is_empty() { out.push('\n'); } out.push_str(cs); }
                    }
                    texts[id] = out;
                }
            }
            // Deepest exact match: walk attached tree from the root.
            fn find_exact(dom: &Dom, texts: &[String], id: usize, want: &str, best: &mut Option<usize>) {
                if let ObjKind::Node { kind, children, .. } = &dom.nodes[id] {
                    if *kind == NodeKind::Element && texts[id].trim() == want { *best = Some(id); }
                    for c in children { find_exact(dom, texts, *c, want, best); }
                }
            }
            find_exact(&state.dom, &texts, 3, &want, &mut target);
            if target.is_none() {
                fn find_contains(dom: &Dom, texts: &[String], id: usize, want: &str, best: &mut Option<usize>) {
                    if best.is_some() { return; }
                    if let ObjKind::Node { kind, children, .. } = &dom.nodes[id] {
                        if *kind == NodeKind::Element && texts[id].contains(want) && !texts[id].trim().is_empty() { *best = Some(id); return; }
                        for c in children { find_contains(dom, texts, *c, want, best); }
                    }
                }
                find_contains(&state.dom, &texts, 3, &want, &mut target);
            }
        }
        if let Some(tid) = target {
            let mut it = Interp { vm, state: &mut state, depth: 0, steps: 0, last_returned: false, pending_throw: None, call_stack: Vec::new(), loop_label: None, current_module: None };
            let _ = it.fire_click(tid);
            // Drain timers (effects scheduled by the click handler).
            let mut guard = 0;
            while !it.state.timers.is_empty() && guard < 1000 {
                guard += 1;
                let (_, f) = it.state.timers.remove(0);
                it.steps = 0;
                let _ = it.invoke(f, None, String::new(), Vec::new());
            }
        }
        let text = visible_text(&state.dom, 3);
        out = alloc::format!("{{\"text\":{}}}", crate::jsbridge::escape_json(&text));
        if idx < web_states().len() { web_states()[idx] = state; }
    }
    let r = vm.alloc_string(&out);
    let _ = bridges;
    Ok(Val::Ref(r))
}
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


pub fn count_top_stmts(script: &str) -> usize {
    let toks = lex(script);
    let mut p = Parser { toks, pos: 0 };
    let mut n = 0;
    while *p.peek() != Tok::Eof {
        let before = p.pos;
        let _ = p.stmt();
        if p.pos == before { p.pos += 1; }
        n += 1;
    }
    n
}

pub fn load_module_pub(vm: &mut Vm, state: &mut JsState, bridges: &BTreeMap<String, Val>, path: &str, visited: &mut Vec<String>, depth: usize) { load_module(vm, state, bridges, path, visited, depth) }




/// Click the DOM element whose trimmed text equals `label` (headless test helper).
pub fn debug_tap_label(vm: &mut Vm, state: &mut JsState, label: &str) -> String {
    let mut target = None;
    for id in 0..state.dom.nodes.len() {
        if let ObjKind::Node { kind, .. } = &state.dom.nodes[id] {
            if *kind == NodeKind::Element {
                let t = state.dom.text_content(id);
                if t.trim() == label { target = Some(id); }
            }
        }
    }
    let _bridges: BTreeMap<String, Val> = BTreeMap::new();
    if let Some(tid) = target {
        let mut it = Interp { vm, state, depth: 0, steps: 0, last_returned: false, pending_throw: None, call_stack: Vec::new(), loop_label: None, current_module: None };
        let _ = it.fire_click(tid);
        let mut guard = 0;
        while !it.state.timers.is_empty() && guard < 1000 {
            guard += 1; let (_, f) = it.state.timers.remove(0);
            it.steps = 0;
            let _ = it.invoke(f, None, String::new(), Vec::new());
        }
        it.drain_pending_thens();
        alloc::format!("clicked {}", tid)
    } else { String::from("notfound") }
    .to_string() + &format!("|text={}", state.dom.text_content(3).chars().take(200).collect::<String>())
}
