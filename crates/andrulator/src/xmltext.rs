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
