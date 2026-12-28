//! Plain-text XML parser for XmlPullParser.setInput: produces the same
//! line-based layout encoding the AXML host uses
//! (`depth\x01name\x01@attr=val\x04vtype\x02...`). Kept in Rust so large XML
//! documents (renderer style files) parse without burning interpreter steps.

use alloc::format;
use alloc::string::String;

fn decode_entities(s: &str) -> String {
    if !s.contains('&') { return String::from(s); }
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(semi) = s[i..].find(';') {
                let ent = &s[i + 1..i + semi];
                let repl: Option<String> = match ent {
                    "amp" => Some(String::from("&")),
                    "lt" => Some(String::from("<")),
                    "gt" => Some(String::from(">")),
                    "quot" => Some(String::from("\"")),
                    "apos" => Some(String::from("'")),
                    _ if ent.starts_with("#x") || ent.starts_with("#X") => u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32).map(|c| { let mut b = [0u8; 4]; String::from(c.encode_utf8(&mut b)) }),
                    _ if ent.starts_with('#') => ent[1..].parse::<u32>().ok().and_then(char::from_u32).map(|c| { let mut b = [0u8; 4]; String::from(c.encode_utf8(&mut b)) }),
                    _ => None,
                };
                if let Some(r) = repl {
                    out.push_str(&r);
                    i += semi + 1;
                    continue;
                }
            }
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c { '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\u{1}' => o.push(' '), '\u{2}' => o.push(' '), _ => o.push(c) }
    }
    o
}

pub fn parse_plain_xml(raw: &str) -> String {
    let mut out = String::new();
    let b = raw.as_bytes();
    let n = b.len();
    let mut i = 0usize;
    let mut depth: usize = 0;
    let mut open: usize = 0;
    while i < n {
        // find next '<'
        let lt = match raw[i..].find('<') { Some(p) => i + p, None => break };
        i = lt;
        if raw[i..].starts_with("<!--") {
            match raw[i + 4..].find("-->") { Some(p) => { i = i + 4 + p + 3; continue; }, None => break }
        }
        if raw[i..].starts_with("<![CDATA[") {
            match raw[i + 9..].find("]]>") { Some(p) => { i = i + 9 + p + 3; continue; }, None => break }
        }
        if raw[i..].starts_with("<?") {
            match raw[i + 2..].find("?>") { Some(p) => { i = i + 2 + p + 2; continue; }, None => break }
        }
        if raw[i..].starts_with("<!") {
            // DOCTYPE or similar: skip to '>' (naive, may contain internal subset)
            match raw[i + 2..].find('>') { Some(p) => { i = i + 2 + p + 1; continue; }, None => break }
        }
        // scan tag end respecting quotes
        let mut j = i + 1;
        let mut q: u8 = 0;
        while j < n {
            let c = b[j];
            if q != 0 {
                if c == q { q = 0; }
            } else if c == b'"' || c == b'\'' {
                q = c;
            } else if c == b'>' {
                break;
            }
            j += 1;
        }
        if j >= n { break; }
        let body = &raw[i + 1..j];
        i = j + 1;
        let body = body.trim();
        if body.is_empty() { continue; }
        if body.starts_with('/') {
            if open > 0 { open -= 1; }
            if depth > 0 { depth -= 1; }
            continue;
        }
        let mut self_closing = false;
        let mut body = body;
        if body.ends_with('/') { self_closing = true; body = body[..body.len() - 1].trim_end(); }
        // tag name
        let name_end = body.find(|c: char| c.is_whitespace()).unwrap_or(body.len());
        let name = &body[..name_end];
        if name.is_empty() { continue; }
        let attrs_str = body[name_end..].trim();
        // parse attributes
        let mut attrs: alloc::vec::Vec<(String, String)> = alloc::vec::Vec::new();
        let ab = attrs_str.as_bytes();
        let mut p = 0usize;
        while p < ab.len() {
            while p < ab.len() && (ab[p] as char).is_whitespace() { p += 1; }
            if p >= ab.len() { break; }
            let ks = p;
            while p < ab.len() && !(ab[p] as char).is_whitespace() && ab[p] != b'=' { p += 1; }
            let an = &attrs_str[ks..p];
            while p < ab.len() && (ab[p] as char).is_whitespace() { p += 1; }
            if p >= ab.len() || ab[p] != b'=' {
                if !an.is_empty() { attrs.push((String::from(an), String::new())); }
                continue;
            }
            p += 1;
            while p < ab.len() && (ab[p] as char).is_whitespace() { p += 1; }
            if p >= ab.len() { break; }
            let av: String;
            if ab[p] == b'"' || ab[p] == b'\'' {
                let quote = ab[p];
                p += 1;
                let vs = p;
                while p < ab.len() && ab[p] != quote { p += 1; }
                av = decode_entities(&attrs_str[vs..p]);
                if p < ab.len() { p += 1; }
            } else {
                let vs = p;
                while p < ab.len() && !(ab[p] as char).is_whitespace() { p += 1; }
                av = decode_entities(&attrs_str[vs..p]);
            }
            let local = match an.find(':') { Some(c) => &an[c + 1..], None => an };
            attrs.push((String::from(local), av));
        }
        out.push_str(&format!("{}\u{1}{}\u{1}", depth, name));
        let mut first = true;
        for (k, v) in attrs.iter() {
            if !first { out.push('\u{2}'); }
            first = false;
            out.push_str(&format!("@{}={}\u{4}0", k, esc(v)));
        }
        out.push('\n');
        if !self_closing {
            depth += 1;
            open += 1;
        }
    }
    out
}

fn decode_dom_entities(s: &str) -> String {
    if !s.contains('&') { return String::from(s); }
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(semi) = s[i..].find(';') {
                let ent = &s[i + 1..i + semi];
                let repl: Option<String> = match ent {
                    "amp" => Some(String::from("&")),
                    "lt" => Some(String::from("<")),
                    "gt" => Some(String::from(">")),
                    "quot" => Some(String::from("\"")),
                    "apos" => Some(String::from("'")),
                    _ if ent.starts_with("#x") || ent.starts_with("#X") => u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32).map(|c| { let mut b = [0u8; 4]; String::from(c.encode_utf8(&mut b)) }),
                    _ if ent.starts_with('#') => ent[1..].parse::<u32>().ok().and_then(char::from_u32).map(|c| { let mut b = [0u8; 4]; String::from(c.encode_utf8(&mut b)) }),
                    _ => None,
                };
                if let Some(r) = repl {
                    out.push_str(&r);
                    i += semi + 1;
                    continue;
                }
            }
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// Escape newlines and record separators so each DOM entry is one line.
fn dom_esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '\u{1f}' => o.push(' '),
            _ => o.push(c),
        }
    }
    o
}

/// Parse raw XML into a line-oriented DOM record stream:
///   E<US>index<US>parent<US>qname<US>ns<US>local
///   A<US>owner<US>qname<US>ns<US>local<US>value
///   T<US>owner<US>text
/// Namespace prefixes are resolved against in-scope xmlns/xmlns:* attributes.
pub fn parse_dom(raw: &str) -> String {
    let mut out = String::new();
    let b = raw.as_bytes();
    let n = b.len();
    let mut i = 0usize;
    let mut stack: alloc::vec::Vec<(usize, alloc::vec::Vec<(String, String)>)> = alloc::vec::Vec::new();
    let mut next_id: usize = 0;
    let mut skip_until: Option<&'static str> = None;
    let mut text_start = 0usize;
    loop {
        if let Some(skip) = skip_until {
            if let Some(p) = raw[text_start..].find(skip) {
                text_start = text_start + p + skip.len();
                skip_until = None;
                continue;
            }
            break;
        }
        let lt = match raw[text_start..].find('<') {
            Some(p) => text_start + p,
            None => break,
        };
        // text between tags
        if lt > text_start {
            let t = decode_dom_entities(&raw[text_start..lt]);
            if !t.trim().is_empty() {
                if let Some((owner, _)) = stack.last() {
                    out.push_str(&alloc::format!("T\u{1f}{}\u{1f}{}\u{1f}\n", owner, dom_esc(&t)));
                }
            }
        }
        if raw[lt..].starts_with("<!--") {
            skip_until = Some("-->");
            text_start = lt + 4;
            continue;
        }
        if raw[lt..].starts_with("<![CDATA[") {
            if let Some(p) = raw[lt + 9..].find("]]>") {
                let t = &raw[lt + 9..lt + 9 + p];
                if let Some((owner, _)) = stack.last() {
                    out.push_str(&alloc::format!("T\u{1f}{}\u{1f}{}\u{1f}\n", owner, dom_esc(t)));
                }
                text_start = lt + 9 + p + 3;
            } else { break; }
            continue;
        }
        if raw[lt..].starts_with("<?") {
            skip_until = Some("?>");
            text_start = lt + 2;
            continue;
        }
        if raw[lt..].starts_with("<!") {
            skip_until = Some(">");
            text_start = lt + 2;
            continue;
        }
        // find closing '>' respecting quotes
        let mut j = lt + 1;
        let mut q: u8 = 0;
        while j < n {
            let c = b[j];
            if q != 0 { if c == q { q = 0; } }
            else if c == b'"' || c == b'\'' { q = c; }
            else if c == b'>' { break; }
            j += 1;
        }
        if j >= n { break; }
        let mut body = String::from(raw[lt + 1..j].trim());
        text_start = j + 1;
        if body.starts_with('/') {
            stack.pop();
            continue;
        }
        let mut self_closing = false;
        if body.ends_with('/') { self_closing = true; body.pop(); body = String::from(body.trim_end()); }
        let name_end = body.find(|c: char| c.is_whitespace()).unwrap_or(body.len());
        let qname = String::from(&body[..name_end]);
        if qname.is_empty() { continue; }
        let attrs_str = String::from(body[name_end..].trim());
        // parse attributes
        let mut attrs: alloc::vec::Vec<(String, String)> = alloc::vec::Vec::new();
        let ab = attrs_str.as_bytes();
        let mut p = 0usize;
        while p < ab.len() {
            while p < ab.len() && (ab[p] as char).is_whitespace() { p += 1; }
            if p >= ab.len() { break; }
            let ks = p;
            while p < ab.len() && !(ab[p] as char).is_whitespace() && ab[p] != b'=' { p += 1; }
            let an = String::from(&attrs_str[ks..p]);
            while p < ab.len() && (ab[p] as char).is_whitespace() { p += 1; }
            if p >= ab.len() || ab[p] != b'=' {
                if !an.is_empty() { attrs.push((an, String::new())); }
                continue;
            }
            p += 1;
            while p < ab.len() && (ab[p] as char).is_whitespace() { p += 1; }
            if p >= ab.len() { break; }
            let av: String;
            if ab[p] == b'"' || ab[p] == b'\'' {
                let quote = ab[p];
                p += 1;
                let vs = p;
                while p < ab.len() && ab[p] != quote { p += 1; }
                av = decode_dom_entities(&attrs_str[vs..p]);
                if p < ab.len() { p += 1; }
            } else {
                let vs = p;
                while p < ab.len() && !(ab[p] as char).is_whitespace() { p += 1; }
                av = decode_dom_entities(&attrs_str[vs..p]);
            }
            attrs.push((an, av));
        }
        // namespace scope
        let mut ns_map: alloc::vec::Vec<(String, String)> = if let Some((_, m)) = stack.last() { m.clone() } else { alloc::vec::Vec::new() };
        for (an, av) in attrs.iter() {
            if an == "xmlns" {
                let mut found = false;
                for e in ns_map.iter_mut() { if e.0.is_empty() { e.1 = av.clone(); found = true; } }
                if !found { ns_map.push((String::new(), av.clone())); }
            } else if an.starts_with("xmlns:") {
                let pfx = String::from(&an[6..]);
                let mut found = false;
                for e in ns_map.iter_mut() { if e.0 == pfx { e.1 = av.clone(); found = true; } }
                if !found { ns_map.push((pfx, av.clone())); }
            }
        }
        let (qpfx, qlocal) = match qname.find(':') {
            Some(c) => (String::from(&qname[..c]), String::from(&qname[c + 1..])),
            None => (String::new(), qname.clone()),
        };
        let ns = if qprefix_is_xmlns(&qname) { None } else {
            ns_map.iter().find(|e| e.0 == qpfx).map(|e| e.1.clone())
        };
        let parent = stack.last().map(|(id, _)| *id).unwrap_or(usize::MAX);
        let id = next_id;
        next_id += 1;
        let parent_s = if parent == usize::MAX { String::from("-1") } else { alloc::format!("{}", parent) };
        out.push_str(&alloc::format!("E\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}\n",
            id, parent_s, dom_esc(&qname), dom_esc(ns.as_deref().unwrap_or("")), dom_esc(&qlocal)));
        // attributes
        for (an, av) in attrs.iter() {
            if an == "xmlns" || an.starts_with("xmlns:") { continue; }
            let (apfx, alocal) = match an.find(':') {
                Some(c) => (String::from(&an[..c]), String::from(&an[c + 1..])),
                None => (String::new(), an.clone()),
            };
            let ans = ns_map.iter().find(|e| e.0 == apfx).map(|e| e.1.clone()).unwrap_or_default();
            out.push_str(&alloc::format!("A\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}\n",
                id, dom_esc(an), dom_esc(&ans), dom_esc(&alocal), dom_esc(av)));
        }
        if !self_closing {
            stack.push((id, ns_map));
        }
    }
    out
}

fn qprefix_is_xmlns(qname: &str) -> bool {
    qname == "xmlns" || qname.starts_with("xmlns:")
}
