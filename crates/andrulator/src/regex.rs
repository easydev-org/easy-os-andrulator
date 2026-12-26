//! Minimal clean-room backtracking regular-expression engine for the
//! `java.util.regex` builtins (used by Kotlin's `Regex` wrapper, OkHttp,
//! Ktor, etc.).
//!
//! Supported syntax: literals, `.`, `^`, `$`, `\d \D \w \W \s \S`, escapes,
//! character classes `[...]` (ranges, negation, escapes), groups `(...)`,
//! non-capturing `(?:...)`, inline flags `(?i)`, `(?m)`, `(?s)` and scoped
//! `(?i:...)`, alternation `|`, quantifiers `* + ? {n} {n,} {n,m}` with lazy
//! `?` suffixes.

use alloc::string::String;
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, Default)]
pub struct Flags {
    pub case_insensitive: bool,
    pub multiline: bool,
    pub dotall: bool,
    pub find_longest: bool,
}

#[derive(Clone, Debug)]
enum ClassItem {
    Char(char),
    Range(char, char),
    Digit(bool),
    Word(bool),
    Space(bool),
    Posix(String, bool),
}

#[derive(Clone, Debug)]
enum Node {
    Empty,
    Char(char),
    Any,
    Class { neg: bool, items: Vec<ClassItem> },
    Start,
    End,
    WordBoundary(bool),
    Group { idx: Option<usize>, body: Box<Node> },
    Seq(Vec<Node>),
    Alt(Vec<Node>),
    Repeat { body: Box<Node>, min: usize, max: Option<usize>, greedy: bool },
    Lookahead { neg: bool, body: Box<Node> },
}

pub struct Regex {
    root: Node,
    pub ngroups: usize,
    pub flags: Flags,
}

#[derive(Clone, Debug)]
pub struct Match {
    /// char offsets
    pub start: usize,
    pub end: usize,
    pub groups: Vec<Option<(usize, usize)>>,
}

struct Parser {
    p: Vec<char>,
    i: usize,
    ngroups: usize,
    flags: Flags,
}

impl Parser {
    fn peek(&self) -> Option<char> { self.p.get(self.i).copied() }
    fn next(&mut self) -> Option<char> { let c = self.peek(); if c.is_some() { self.i += 1; } c }

    fn parse_alt(&mut self) -> Result<Node, String> {
        let mut alts = vec![self.parse_seq()?];
        while self.peek() == Some('|') {
            self.i += 1;
            alts.push(self.parse_seq()?);
        }
        if alts.len() == 1 { Ok(alts.pop().unwrap()) } else { Ok(Node::Alt(alts)) }
    }

    fn parse_seq(&mut self) -> Result<Node, String> {
        let mut seq: Vec<Node> = Vec::new();
        loop {
            match self.peek() {
                None | Some('|') | Some(')') => break,
                _ => {}
            }
            // \Q...\E literal quoting (Pattern.quote / Kotlin Regex.escape)
            if self.peek() == Some('\\') && self.p.get(self.i + 1) == Some(&'Q') {
                self.i += 2;
                while self.i < self.p.len() {
                    if self.p[self.i] == '\\' && self.p.get(self.i + 1) == Some(&'E') { self.i += 2; break; }
                    seq.push(Node::Char(self.p[self.i]));
                    self.i += 1;
                }
                continue;
            }
            let atom = self.parse_atom()?;
            let node = self.parse_quant(atom)?;
            seq.push(node);
        }
        if seq.is_empty() { Ok(Node::Empty) }
        else if seq.len() == 1 { Ok(seq.pop().unwrap()) }
        else { Ok(Node::Seq(seq)) }
    }

    fn parse_quant(&mut self, atom: Node) -> Result<Node, String> {
        let (min, max) = match self.peek() {
            Some('*') => { self.i += 1; (0, None) }
            Some('+') => { self.i += 1; (1, None) }
            Some('?') => { self.i += 1; (0, Some(1)) }
            Some('{') => {
                let save = self.i;
                self.i += 1;
                let mut n = String::new();
                while let Some(c) = self.peek() { if c.is_ascii_digit() { n.push(c); self.i += 1; } else { break; } }
                if n.is_empty() { self.i = save; return Ok(atom); }
                let min: usize = n.parse().unwrap_or(0);
                let max = if self.peek() == Some(',') {
                    self.i += 1;
                    let mut m = String::new();
                    while let Some(c) = self.peek() { if c.is_ascii_digit() { m.push(c); self.i += 1; } else { break; } }
                    if m.is_empty() { None } else { Some(m.parse::<usize>().unwrap_or(min)) }
                } else { Some(min) };
                if self.peek() != Some('}') { self.i = save; return Ok(atom); }
                self.i += 1;
                (min, max)
            }
            _ => return Ok(atom),
        };
        let greedy = if self.peek() == Some('?') { self.i += 1; false } else { true };
        Ok(Node::Repeat { body: alloc::boxed::Box::new(atom), min, max, greedy })
    }

    fn parse_atom(&mut self) -> Result<Node, String> {
        let c = self.next().ok_or_else(|| String::from("unexpected end of pattern"))?;
        match c {
            '.' => Ok(Node::Any),
            '^' => Ok(Node::Start),
            '$' => Ok(Node::End),
            '(' => self.parse_group(),
            '[' => self.parse_class(),
            '\\' => self.parse_escape(),
            _ => Ok(Node::Char(c)),
        }
    }

    fn parse_group(&mut self) -> Result<Node, String> {
        if self.peek() == Some('?') {
            self.i += 1;
            match self.peek() {
                Some(':') => { self.i += 1; let body = self.parse_alt()?; self.expect(')')?; return Ok(Node::Group { idx: None, body: alloc::boxed::Box::new(body) }); }
                Some('=') => { self.i += 1; let body = self.parse_alt()?; self.expect(')')?; return Ok(Node::Lookahead { neg: false, body: alloc::boxed::Box::new(body) }); }
                Some('!') => { self.i += 1; let body = self.parse_alt()?; self.expect(')')?; return Ok(Node::Lookahead { neg: true, body: alloc::boxed::Box::new(body) }); }
                Some('<') => {
                    // named group (?<name>...) — treat as capturing
                    self.i += 1;
                    while let Some(ch) = self.peek() { self.i += 1; if ch == '>' { break; } }
                    let idx = self.ngroups + 1; self.ngroups += 1;
                    let body = self.parse_alt()?; self.expect(')')?;
                    return Ok(Node::Group { idx: Some(idx), body: alloc::boxed::Box::new(body) });
                }
                Some('P') => {
                    // (?P<name>...) named group
                    self.i += 1;
                    if self.peek() == Some('<') { self.i += 1; while let Some(ch) = self.peek() { self.i += 1; if ch == '>' { break; } } }
                    let idx = self.ngroups + 1; self.ngroups += 1;
                    let body = self.parse_alt()?; self.expect(')')?;
                    return Ok(Node::Group { idx: Some(idx), body: alloc::boxed::Box::new(body) });
                }
                Some(ch) if ch == 'i' || ch == 'm' || ch == 's' || ch == 'x' || ch == '-' || ch == 'u' || ch == 'd' => {
                    // inline flags, possibly scoped: (?i) or (?i:...)
                    let mut new_flags = self.flags;
                    let mut neg = false;
                    let mut scoped = false;
                    loop {
                        match self.peek() {
                            Some(f @ ('i' | 'm' | 's' | 'x' | 'd' | 'u')) => {
                                self.i += 1;
                                match f { 'i' => new_flags.case_insensitive = !neg, 'm' => new_flags.multiline = !neg, 's' => new_flags.dotall = !neg, _ => {} }
                            }
                            Some('-') => { self.i += 1; neg = true; }
                            Some(':') => { self.i += 1; scoped = true; break; }
                            Some(')') => { self.i += 1; self.flags = new_flags; return Ok(Node::Empty); }
                            _ => { return Err(String::from("unsupported group")); }
                        }
                    }
                    if scoped {
                        let saved = self.flags;
                        self.flags = new_flags;
                        let body = self.parse_alt()?;
                        self.flags = saved;
                        self.expect(')')?;
                        return Ok(Node::Group { idx: None, body: alloc::boxed::Box::new(body) });
                    }
                }
                _ => return Err(String::from("unsupported group construct")),
            }
        }
        let idx = self.ngroups + 1; self.ngroups += 1;
        let body = self.parse_alt()?;
        self.expect(')')?;
        Ok(Node::Group { idx: Some(idx), body: alloc::boxed::Box::new(body) })
    }

    fn expect(&mut self, c: char) -> Result<(), String> {
        if self.next() == Some(c) { Ok(()) } else { Err(String::from("unbalanced parentheses")) }
    }

    fn parse_escape(&mut self) -> Result<Node, String> {
        let c = self.next().ok_or_else(|| String::from("dangling escape"))?;
        Ok(match c {
            'd' => Node::Class { neg: false, items: vec![ClassItem::Digit(false)] },
            'D' => Node::Class { neg: false, items: vec![ClassItem::Digit(true)] },
            'w' => Node::Class { neg: false, items: vec![ClassItem::Word(false)] },
            'W' => Node::Class { neg: false, items: vec![ClassItem::Word(true)] },
            's' => Node::Class { neg: false, items: vec![ClassItem::Space(false)] },
            'S' => Node::Class { neg: false, items: vec![ClassItem::Space(true)] },
            'b' => Node::WordBoundary(false),
            'B' => Node::WordBoundary(true),
            'p' | 'P' => {
                // \p{...} / \P{...} Unicode property class (Kotlin's
                // ScreenFloatValueRegEx uses \p{Digit} and \p{XDigit}).
                let negated = c == 'P';
                let mut name = String::new();
                if self.peek() == Some('{') {
                    self.i += 1;
                    while let Some(ch) = self.peek() { self.i += 1; if ch == '}' { break; } name.push(ch); }
                } else if let Some(ch) = self.next() {
                    name.push(ch);
                }
                Node::Class { neg: false, items: vec![ClassItem::Posix(name, negated)] }
            }
            'n' => Node::Char('\n'),
            'r' => Node::Char('\r'),
            't' => Node::Char('\t'),
            'f' => Node::Char('\u{c}'),
            'e' => Node::Char('\u{1b}'),
            'x' => {
                let mut hex = String::new();
                if self.peek() == Some('{') { self.i += 1; while let Some(ch) = self.peek() { self.i += 1; if ch == '}' { break; } hex.push(ch); } }
                else { for _ in 0..2 { if let Some(ch) = self.next() { hex.push(ch); } } }
                match u32::from_str_radix(&hex, 16) { Ok(v) => Node::Char(char::from_u32(v).unwrap_or('\0')), Err(_) => Node::Char('\0') }
            }
            'u' => {
                let mut hex = String::new();
                for _ in 0..4 { if let Some(ch) = self.next() { hex.push(ch); } }
                match u32::from_str_radix(&hex, 16) { Ok(v) => Node::Char(char::from_u32(v).unwrap_or('\0')), Err(_) => Node::Char('\0') }
            }
            other => Node::Char(other),
        })
    }

    fn parse_class(&mut self) -> Result<Node, String> {
        let neg = if self.peek() == Some('^') { self.i += 1; true } else { false };
        let mut items = Vec::new();
        let mut first = true;
        while let Some(c) = self.peek() {
            if c == ']' && !first { self.i += 1; return Ok(Node::Class { neg, items }); }
            first = false;
            if c == ']' { self.i += 1; items.push(ClassItem::Char(']')); continue; }
            if c == '\\' {
                self.i += 1;
                let e = self.next().ok_or_else(|| String::from("dangling escape in class"))?;
                match e {
                    'd' => items.push(ClassItem::Digit(false)),
                    'D' => items.push(ClassItem::Digit(true)),
                    'w' => items.push(ClassItem::Word(false)),
                    'W' => items.push(ClassItem::Word(true)),
                    's' => items.push(ClassItem::Space(false)),
                    'S' => items.push(ClassItem::Space(true)),
                    'p' | 'P' => {
                        let negated = e == 'P';
                        if self.peek() == Some('{') { self.i += 1; let mut name = String::new(); while let Some(ch) = self.peek() { self.i += 1; if ch == '}' { break; } name.push(ch); } items.push(ClassItem::Posix(name, negated)); }
                    }
                    'n' => items.push(ClassItem::Char('\n')),
                    'r' => items.push(ClassItem::Char('\r')),
                    't' => items.push(ClassItem::Char('\t')),
                    'x' => {
                        let mut hex = String::new();
                        if self.peek() == Some('{') { self.i += 1; while let Some(ch) = self.peek() { self.i += 1; if ch == '}' { break; } hex.push(ch); } }
                        else { for _ in 0..2 { if let Some(ch) = self.next() { hex.push(ch); } } }
                        if let Ok(v) = u32::from_str_radix(&hex, 16) { items.push(ClassItem::Char(char::from_u32(v).unwrap_or('\0'))); }
                    }
                    'u' => {
                        let mut hex = String::new();
                        for _ in 0..4 { if let Some(ch) = self.next() { hex.push(ch); } }
                        if let Ok(v) = u32::from_str_radix(&hex, 16) { items.push(ClassItem::Char(char::from_u32(v).unwrap_or('\0'))); }
                    }
                    other => items.push(ClassItem::Char(other)),
                }
                continue;
            }
            // POSIX class like [:alpha:]
            if c == '[' && self.p.get(self.i + 1) == Some(&':') {
                let save = self.i;
                self.i += 2;
                let mut name = String::new();
                let mut negated = false;
                if self.peek() == Some('^') { negated = true; self.i += 1; }
                while let Some(ch) = self.peek() { if ch == ':' && self.p.get(self.i + 1) == Some(&']') { self.i += 2; break; } name.push(ch); self.i += 1; }
                if self.p.get(self.i - 1) == Some(&']') && self.i > save + 2 {
                    items.push(ClassItem::Posix(name, negated));
                    continue;
                }
                self.i = save;
            }
            self.i += 1;
            let ch = c;
            if self.peek() == Some('-') && self.p.get(self.i + 1).map(|x| *x != ']').unwrap_or(false) {
                self.i += 1;
                let mut hi = self.next().ok_or_else(|| String::from("bad class range"))?;
                if hi == '\\' { hi = match self.next() { Some('n') => '\n', Some('r') => '\r', Some('t') => '\t', Some(x) => x, None => return Err(String::from("bad range")) }; }
                items.push(ClassItem::Range(ch, hi));
            } else {
                items.push(ClassItem::Char(ch));
            }
        }
        Err(String::from("unterminated character class"))
    }
}

fn is_word(c: char) -> bool { c.is_alphanumeric() || c == '_' }
fn is_space(c: char) -> bool { c.is_whitespace() }
fn is_digit(c: char) -> bool { c.is_ascii_digit() }

fn class_matches(items: &[ClassItem], c: char, flags: Flags) -> bool {
    let fold = |x: char| if flags.case_insensitive { x.to_ascii_lowercase() } else { x };
    for it in items {
        let ok = match it {
            ClassItem::Char(x) => fold(*x) == fold(c),
            ClassItem::Range(a, b) => fold(*a) <= fold(c) && fold(c) <= fold(*b),
            ClassItem::Digit(neg) => is_digit(c) != *neg,
            ClassItem::Word(neg) => is_word(c) != *neg,
            ClassItem::Space(neg) => is_space(c) != *neg,
            ClassItem::Posix(name, neg) => {
                let m = match name.as_str() {
                    "alpha" | "L" | "letter" => c.is_alphabetic(),
                    "Digit" | "digit" | "Nd" | "N" => c.is_numeric(),
                    "XDigit" | "xdigit" => c.is_ascii_hexdigit(),
                    "alnum" => c.is_alphanumeric(),
                    "space" | "Zs" | "Z" => c.is_whitespace(),
                    "upper" | "Lu" => c.is_uppercase(),
                    "lower" | "Ll" => c.is_lowercase(),
                    "punct" | "P" => c.is_ascii_punctuation(),
                    "xdigit" => c.is_ascii_hexdigit(),
                    "ascii" => c.is_ascii(),
                    "blank" => c == ' ' || c == '\t',
                    "cntrl" | "Cc" => c.is_control(),
                    "print" => !c.is_control(),
                    "graph" => !c.is_control() && c != ' ',
                    "word" => is_word(c),
                    _ => false,
                };
                m != *neg
            }
        };
        if ok { return true; }
    }
    false
}

type Caps = Vec<Option<(usize, usize)>>;

impl Regex {
    pub fn compile(pattern: &str, flags: Flags) -> Result<Regex, String> {
        let mut p = Parser { p: pattern.chars().collect(), i: 0, ngroups: 0, flags };
        let root = p.parse_alt()?;
        if p.i < p.p.len() { return Err(String::from("unexpected trailing pattern characters")); }
        Ok(Regex { root, ngroups: p.ngroups, flags: p.flags })
    }

    fn exec(&self, s: &[char], start: usize, anchored: bool) -> Option<Match> {
        let mut caps: Caps = vec![None; self.ngroups + 1];
        let mut end_res: Option<usize> = None;
        let found = {
            let mut cont = |pos: usize, caps: &mut Caps| -> bool {
                end_res = Some(pos);
                caps[0] = Some((start, pos));
                true
            };
            if anchored {
                self.m(&self.root, s, start, self.flags, &mut caps, &mut cont)
            } else {
                // try each start position
                for st in start..=s.len() {
                    let mut caps2: Caps = vec![None; self.ngroups + 1];
                    let mut end2: Option<usize> = None;
                    let mut cont2 = |pos: usize, caps: &mut Caps| -> bool {
                        end2 = Some(pos);
                        caps[0] = Some((st, pos));
                        true
                    };
                    if self.m(&self.root, s, st, self.flags, &mut caps2, &mut cont2) {
                        caps = caps2;
                        end_res = end2;
                        return Some(Match { start: st, end: end2.unwrap_or(st), groups: caps });
                    }
                }
                return None;
            }
        };
        if found {
            let end = end_res.unwrap_or(start);
            let mut g = caps;
            g[0] = Some((start, end));
            Some(Match { start, end, groups: g })
        } else { None }
    }

    fn m(&self, node: &Node, s: &[char], pos: usize, flags: Flags, caps: &mut Caps, cont: &mut dyn FnMut(usize, &mut Caps) -> bool) -> bool {
        match node {
            Node::Empty => cont(pos, caps),
            Node::Char(c) => {
                if pos < s.len() && eq_char(*c, s[pos], flags) { cont(pos + 1, caps) } else { false }
            }
            Node::Any => {
                if pos < s.len() && (flags.dotall || s[pos] != '\n') { cont(pos + 1, caps) } else { false }
            }
            Node::Class { neg, items } => {
                if pos < s.len() {
                    let hit = class_matches(items, s[pos], flags);
                    if hit != *neg { cont(pos + 1, caps) } else { false }
                } else { false }
            }
            Node::Start => {
                let at_start = pos == 0 || (flags.multiline && pos > 0 && s[pos - 1] == '\n');
                if at_start { cont(pos, caps) } else { false }
            }
            Node::End => {
                let at_end = pos == s.len() || (flags.multiline && pos < s.len() && s[pos] == '\n');
                if at_end { cont(pos, caps) } else { false }
            }
            Node::WordBoundary(neg) => {
                let left = pos > 0 && is_word(s[pos - 1]);
                let right = pos < s.len() && is_word(s[pos]);
                let b = left != right;
                if b != *neg { cont(pos, caps) } else { false }
            }
            Node::Seq(items) => self.seq(items, 0, s, pos, flags, caps, cont),
            Node::Alt(alts) => {
                for a in alts {
                    let saved = caps.clone();
                    if self.m(a, s, pos, flags, caps, cont) { return true; }
                    *caps = saved;
                }
                false
            }
            Node::Group { idx, body } => {
                match idx {
                    Some(i) => {
                        let ii = *i;
                        let saved = caps[ii];
                        let start = pos;
                        // capture end position via a temporary wrapper: run body with a continuation that sets group then calls cont
                        let mut inner_cont = |end: usize, caps: &mut Caps| -> bool {
                            let prev = caps[ii];
                            caps[ii] = Some((start, end));
                            if cont(end, caps) { true } else { caps[ii] = prev; false }
                        };
                        let r = self.m(body, s, pos, flags, caps, &mut inner_cont);
                        if !r { caps[ii] = saved; }
                        r
                    }
                    None => self.m(body, s, pos, flags, caps, cont),
                }
            }
            Node::Lookahead { neg, body } => {
                let mut matched = false;
                let saved = caps.clone();
                {
                    let mut c = |_pos: usize, _caps: &mut Caps| -> bool { matched = true; true };
                    let mut tmp = caps.clone();
                    let _ = self.m(body, s, pos, flags, &mut tmp, &mut c);
                }
                *caps = saved;
                if matched != *neg { cont(pos, caps) } else { false }
            }
            Node::Repeat { body, min, max, greedy } => self.rep(body, *min, *max, *greedy, s, pos, flags, caps, cont),
        }
    }

    fn seq(&self, items: &[Node], idx: usize, s: &[char], pos: usize, flags: Flags, caps: &mut Caps, cont: &mut dyn FnMut(usize, &mut Caps) -> bool) -> bool {
        if idx >= items.len() { return cont(pos, caps); }
        // Use a trampoline-like recursion: pass a continuation that matches the rest after this item.
        let mut rest_cont = |p2: usize, caps: &mut Caps| -> bool {
            self.seq(items, idx + 1, s, p2, flags, caps, cont)
        };
        self.m(&items[idx], s, pos, flags, caps, &mut rest_cont)
    }

    fn rep(&self, body: &Node, min: usize, max: Option<usize>, greedy: bool, s: &[char], pos: usize, flags: Flags, caps: &mut Caps, cont: &mut dyn FnMut(usize, &mut Caps) -> bool) -> bool {
        // levels[k] = all reachable positions/captures after exactly k
        // repetitions (bounded). Continuation is tried from the largest
        // level (greedy) or smallest (lazy) so backtracking to shorter
        // repetitions works.
        struct State { pos: usize, caps: Caps }
        let mut levels: Vec<Vec<State>> = vec![vec![State { pos, caps: caps.clone() }]];
        let hard_max = max.unwrap_or(usize::MAX);
        let mut count = 0usize;
        while count < hard_max {
            let mut next_states: Vec<State> = Vec::new();
            for st in levels[count].iter() {
                let mut ends: Vec<(usize, Caps)> = Vec::new();
                {
                    let mut c = |p2: usize, caps2: &mut Caps| -> bool {
                        ends.push((p2, caps2.clone()));
                        false
                    };
                    let mut tmp = st.caps.clone();
                    let _ = self.m(body, s, st.pos, flags, &mut tmp, &mut c);
                }
                for (ep, ec) in ends {
                    if ep == st.pos && count >= min { continue; }
                    next_states.push(State { pos: ep, caps: ec });
                }
            }
            if next_states.is_empty() { break; }
            count += 1;
            let mut seen: Vec<usize> = Vec::new();
            next_states.retain(|st| { if seen.contains(&st.pos) { false } else { seen.push(st.pos); true } });
            if next_states.len() > 4096 { next_states.truncate(4096); }
            levels.push(next_states);
            if max.is_none() && count > s.len().saturating_add(2) { break; }
        }
        let last = levels.len() - 1;
        if greedy {
            for k in (min..=last).rev() {
                for st in levels[k].iter() {
                    let mut c2 = st.caps.clone();
                    if cont(st.pos, &mut c2) { *caps = c2; return true; }
                }
            }
        } else {
            for k in min..=last {
                for st in levels[k].iter() {
                    let mut c2 = st.caps.clone();
                    if cont(st.pos, &mut c2) { *caps = c2; return true; }
                }
            }
        }
        false
    }

    /// Find the first match at or after char offset `from`.
    pub fn find_from(&self, input: &str, from: usize) -> Option<Match> {
        let s: Vec<char> = input.chars().collect();
        if from > s.len() { return None; }
        self.exec(&s, from, false)
    }

    /// Match starting exactly at `start` (Matcher.lookingAt).
    pub fn looking_at(&self, input: &str, start: usize) -> Option<Match> {
        let s: Vec<char> = input.chars().collect();
        if start > s.len() { return None; }
        self.exec(&s, start, true)
    }

    /// Match the whole input (Matcher.matches).
    pub fn match_full(&self, input: &str) -> Option<Match> {
        let s: Vec<char> = input.chars().collect();
        match self.exec(&s, 0, true) {
            Some(m) if m.end == s.len() => Some(m),
            _ => None,
        }
    }
}

fn eq_char(p: char, c: char, flags: Flags) -> bool {
    if flags.case_insensitive { p.to_ascii_lowercase() == c.to_ascii_lowercase() } else { p == c }
}

/// Expand a Java replacement string (`$1`, `$0`, `\` escapes) against a match.
pub fn expand_replacement(repl: &str, input_chars: &[char], m: &Match) -> String {
    let mut out = String::new();
    let r: Vec<char> = repl.chars().collect();
    let mut i = 0;
    while i < r.len() {
        match r[i] {
            '\\' => {
                if i + 1 < r.len() {
                    match r[i + 1] { 'n' => out.push('\n'), 'r' => out.push('\r'), 't' => out.push('\t'), c => out.push(c) }
                    i += 2;
                } else { i += 1; }
            }
            '$' => {
                if i + 1 < r.len() && r[i + 1].is_ascii_digit() {
                    let mut j = i + 1;
                    let mut n = String::new();
                    while j < r.len() && r[j].is_ascii_digit() { n.push(r[j]); j += 1; }
                    let idx: usize = n.parse().unwrap_or(0);
                    if let Some(Some((a, b))) = m.groups.get(idx) {
                        if *a <= *b && *b <= input_chars.len() {
                            for c in &input_chars[*a..*b] { out.push(*c); }
                        }
                    }
                    i = j;
                } else if i + 1 < r.len() && r[i + 1] == '{' {
                    let mut j = i + 2;
                    let mut n = String::new();
                    while j < r.len() && r[j] != '}' { n.push(r[j]); j += 1; }
                    let idx: usize = n.parse().unwrap_or(0);
                    if let Some(Some((a, b))) = m.groups.get(idx) {
                        if *a <= *b && *b <= input_chars.len() { for c in &input_chars[*a..*b] { out.push(*c); } }
                    }
                    i = (j + 1).min(r.len());
                } else { out.push('$'); i += 1; }
            }
            c => { out.push(c); i += 1; }
        }
    }
    out
}
