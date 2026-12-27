//! Minimal WebView JavaScript bridge support: a small JSON reader/writer and
//! dynamic invocation of Java methods on objects registered via
//! `WebView.addJavascriptInterface`. Used by the framework's `evaluateJavascript`
//! and `loadUrl("javascript:...")` implementations.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::vm::{ObjData, Val, Vm, VmError};

#[derive(Clone, Debug)]
pub enum JVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JVal>),
    Obj(Vec<(String, JVal)>),
}

pub fn parse_json(s: &str) -> Option<JVal> {
    let b = s.as_bytes();
    let mut p = Parser { b, i: 0 };
    p.ws();
    let v = p.value()?;
    p.ws();
    if p.i != b.len() { return None; }
    Some(v)
}

struct Parser<'a> { b: &'a [u8], i: usize }
impl<'a> Parser<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') { self.i += 1; } }
    fn peek(&self) -> Option<u8> { self.b.get(self.i).copied() }
    fn value(&mut self) -> Option<JVal> {
        self.ws();
        match self.peek()? {
            b'{' => self.object(),
            b'[' => self.array(),
            b'"' => self.string().map(JVal::Str),
            b't' => { if self.lit(b"true") { Some(JVal::Bool(true)) } else { None } }
            b'f' => { if self.lit(b"false") { Some(JVal::Bool(false)) } else { None } }
            b'n' => { if self.lit(b"null") { Some(JVal::Null) } else { None } }
            _ => self.number(),
        }
    }
    fn lit(&mut self, l: &[u8]) -> bool {
        if self.b[self.i..].starts_with(l) { self.i += l.len(); true } else { false }
    }
    fn number(&mut self) -> Option<JVal> {
        let start = self.i;
        if self.peek() == Some(b'-') { self.i += 1; }
        while let Some(c) = self.peek() { if c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E' | b'+' | b'-') { self.i += 1; } else { break; } }
        let s = core::str::from_utf8(&self.b[start..self.i]).ok()?;
        s.parse::<f64>().ok().map(JVal::Num)
    }
    fn string(&mut self) -> Option<String> {
        if self.peek() != Some(b'"') { return None; }
        self.i += 1;
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            if c == b'"' { return Some(out); }
            if c == b'\\' {
                let e = *self.b.get(self.i)?;
                self.i += 1;
                match e {
                    b'n' => out.push('\n'), b'r' => out.push('\r'), b't' => out.push('\t'),
                    b'b' => out.push('\u{8}'), b'f' => out.push('\u{c}'),
                    b'u' => {
                        let h = self.b.get(self.i..self.i + 4)?;
                        let hs = core::str::from_utf8(h).ok()?;
                        let cp = u32::from_str_radix(hs, 16).ok()?;
                        self.i += 4;
                        if let Some(ch) = char::from_u32(cp) { out.push(ch); }
                    }
                    other => out.push(other as char),
                }
            } else if c < 0x80 {
                out.push(c as char);
            } else {
                // UTF-8 continuation: decode full char from the remaining bytes.
                let start = self.i - 1;
                let len = if c & 0xE0 == 0xC0 { 2 } else if c & 0xF0 == 0xE0 { 3 } else { 4 };
                let end = (start + len).min(self.b.len());
                if let Ok(s) = core::str::from_utf8(&self.b[start..end]) { if let Some(ch) = s.chars().next() { out.push(ch); } }
                self.i = end;
            }
        }
        None
    }
    fn array(&mut self) -> Option<JVal> {
        self.i += 1;
        let mut out = Vec::new();
        self.ws();
        if self.peek() == Some(b']') { self.i += 1; return Some(JVal::Arr(out)); }
        loop {
            out.push(self.value()?);
            self.ws();
            match self.peek()? {
                b',' => { self.i += 1; }
                b']' => { self.i += 1; return Some(JVal::Arr(out)); }
                _ => return None,
            }
        }
    }
    fn object(&mut self) -> Option<JVal> {
        self.i += 1;
        let mut out = Vec::new();
        self.ws();
        if self.peek() == Some(b'}') { self.i += 1; return Some(JVal::Obj(out)); }
        loop {
            self.ws();
            let k = self.string()?;
            self.ws();
            if self.peek()? != b':' { return None; }
            self.i += 1;
            let v = self.value()?;
            out.push((k, v));
            self.ws();
            match self.peek()? {
                b',' => { self.i += 1; }
                b'}' => { self.i += 1; return Some(JVal::Obj(out)); }
                _ => return None,
            }
        }
    }
}

pub fn escape_json(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

pub fn to_json(j: &JVal) -> String {
    match j {
        JVal::Null => String::from("null"),
        JVal::Bool(b) => String::from(if *b { "true" } else { "false" }),
        JVal::Num(n) => {
            let x = *n; let xi = x as i64; if (xi as f64) == x && x.abs() < 1e15 { format!("{}", xi) } else { format!("{}", x) }
        }
        JVal::Str(s) => escape_json(s),
        JVal::Arr(a) => {
            let mut o = String::from("[");
            for (i, v) in a.iter().enumerate() { if i > 0 { o.push(','); } o.push_str(&to_json(v)); }
            o.push(']');
            o
        }
        JVal::Obj(m) => {
            let mut o = String::from("{");
            for (i, (k, v)) in m.iter().enumerate() { if i > 0 { o.push(','); } o.push_str(&escape_json(k)); o.push(':'); o.push_str(&to_json(v)); }
            o.push('}');
            o
        }
    }
}

/// Convert a VM value to a JVal (best-effort for strings, boxed primitives,
/// lists, maps and arrays).
pub fn val_to_jval(vm: &Vm, v: Val) -> JVal {
    match v {
        Val::Int(x) => JVal::Num(x as f64),
        Val::Long(x) => JVal::Num(x as f64),
        Val::Float(x) => JVal::Num(x as f64),
        Val::Double(x) => JVal::Num(x),
        Val::Ref(0) => JVal::Null,
        Val::Ref(r) => {
            if let Some(s) = vm.str_of(r) { return JVal::Str(String::from(s)); }
            let cls = match vm.obj(r) { Ok(o) => o.class.clone(), Err(_) => return JVal::Null };
            if cls == "Ljava/lang/Integer;" || cls == "Ljava/lang/Long;" || cls == "Ljava/lang/Short;" || cls == "Ljava/lang/Byte;" {
                return JVal::Num(vm.get_instance_field(r, "value").map(|x| x.as_long() as f64).unwrap_or(0.0));
            }
            if cls == "Ljava/lang/Boolean;" {
                return JVal::Bool(vm.get_instance_field(r, "value").map(|x| x.as_int() != 0).unwrap_or(false));
            }
            if cls == "Ljava/lang/Double;" || cls == "Ljava/lang/Float;" {
                return JVal::Num(vm.get_instance_field(r, "value").map(|x| x.as_double()).unwrap_or(0.0));
            }
            if cls == "Ljava/lang/Character;" {
                let c = vm.get_instance_field(r, "value").map(|x| x.as_int()).unwrap_or(0);
                if let Some(ch) = char::from_u32(c as u32) { return JVal::Str(String::from(ch)); }
                return JVal::Null;
            }
            if let Ok(o) = vm.obj(r) {
                match &o.data {
                    ObjData::Array(a) => {
                        return JVal::Arr(a.iter().map(|x| val_to_jval(vm, *x)).collect());
                    }
                    _ => {}
                }
            }
            // Map-like objects with keys/vals/size fields.
            if let (Ok(Val::Ref(keys)), Ok(Val::Ref(vals)), Ok(Val::Int(size))) =
                (vm.get_instance_field(r, "keys"), vm.get_instance_field(r, "vals"), vm.get_instance_field(r, "size")) {
                if keys != 0 && vals != 0 {
                    let mut out = Vec::new();
                    let ks = match vm.obj(keys) { Ok(o) => match &o.data { ObjData::Array(a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
                    let vs = match vm.obj(vals) { Ok(o) => match &o.data { ObjData::Array(a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
                    for i in 0..(size as usize).min(ks.len()).min(vs.len()) {
                        let k = match val_to_jval(vm, ks[i]) { JVal::Str(s) => s, other => to_json(&other) };
                        out.push((k, val_to_jval(vm, vs[i])));
                    }
                    return JVal::Obj(out);
                }
            }
            // List-like objects with data/size fields.
            if let (Ok(Val::Ref(data)), Ok(Val::Int(size))) = (vm.get_instance_field(r, "data"), vm.get_instance_field(r, "size")) {
                if data != 0 {
                    let ds = match vm.obj(data) { Ok(o) => match &o.data { ObjData::Array(a) => a.clone(), _ => Vec::new() }, Err(_) => Vec::new() };
                    return JVal::Arr(ds.iter().take(size.max(0) as usize).map(|x| val_to_jval(vm, *x)).collect());
                }
            }
            JVal::Null
        }
    }
}

fn parse_param_types(key: &str) -> Vec<String> {
    let lp = match key.find('(') { Some(i) => i, None => return Vec::new() };
    let rp = match key.rfind(')') { Some(i) => i, None => return Vec::new() };
    let s = &key[lp + 1..rp];
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let start = i;
        while i < b.len() && b[i] == b'[' { i += 1; }
        if i < b.len() && b[i] == b'L' {
            while i < b.len() && b[i] != b';' { i += 1; }
            if i < b.len() { i += 1; }
        } else if i < b.len() { i += 1; }
        out.push(String::from(&s[start..i]));
    }
    out
}

/// Create a VM value from a JVal for a given parameter descriptor.
pub fn jval_to_val(vm: &mut Vm, j: &JVal, desc: &str) -> Result<Val, VmError> {
    match desc {
        "I" | "S" | "B" | "C" => {
            let n = match j { JVal::Num(x) => *x as i32, JVal::Bool(b) => if *b { 1 } else { 0 }, JVal::Str(s) => s.trim().parse::<i32>().unwrap_or(0), _ => 0 };
            Ok(Val::Int(n))
        }
        "J" => {
            let n = match j { JVal::Num(x) => *x as i64, JVal::Bool(b) => if *b { 1 } else { 0 }, JVal::Str(s) => s.trim().parse::<i64>().unwrap_or(0), _ => 0 };
            Ok(Val::Long(n))
        }
        "F" => {
            let n = match j { JVal::Num(x) => *x as f32, JVal::Str(s) => s.trim().parse::<f32>().unwrap_or(0.0), _ => 0.0 };
            Ok(Val::Float(n))
        }
        "D" => {
            let n = match j { JVal::Num(x) => *x, JVal::Str(s) => s.trim().parse::<f64>().unwrap_or(0.0), _ => 0.0 };
            Ok(Val::Double(n))
        }
        "Z" => {
            let b = match j { JVal::Bool(b) => *b, JVal::Num(x) => *x != 0.0, JVal::Str(s) => s == "true" || s == "1", _ => false };
            Ok(Val::Int(if b { 1 } else { 0 }))
        }
        _ => match j {
            JVal::Null => Ok(Val::Ref(0)),
            JVal::Str(s) => { let r = vm.alloc_string(s); Ok(Val::Ref(r)) }
            JVal::Bool(b) => {
                let o = vm.alloc_obj("Ljava/lang/Boolean;")?;
                vm.set_instance_field(o, "value", Val::Int(if *b { 1 } else { 0 }))?;
                Ok(Val::Ref(o))
            }
            JVal::Num(x) => {
                let o = vm.alloc_obj("Ljava/lang/Integer;")?;
                vm.set_instance_field(o, "value", Val::Int(*x as i32))?;
                Ok(Val::Ref(o))
            }
            JVal::Arr(a) => {
                let arr = vm.alloc_array("[Ljava/lang/Object;", a.len(), Val::Ref(0))?;
                for (i, v) in a.iter().enumerate() {
                    let x = jval_to_val(vm, v, "Ljava/lang/Object;")?;
                    if let ObjData::Array(ref mut xs) = vm.obj_mut(arr)?.data { xs[i] = x; }
                }
                Ok(Val::Ref(arr))
            }
            JVal::Obj(m) => {
                let obj = vm.alloc_obj("Ljava/util/HashMap;")?;
                vm.invoke_virtual(obj, "<init>()V", &[])?;
                for (k, v) in m.iter() {
                    let kr = vm.alloc_string(k);
                    let vr = jval_to_val(vm, v, "Ljava/lang/Object;")?;
                    crate::javautil::native_map_put_pub(vm, &[Val::Ref(obj), Val::Ref(kr), vr])?;
                }
                Ok(Val::Ref(obj))
            }
        },
    }
}

/// Native: invoke a method on an object registered as a JS interface.
/// args[0] = receiver object, args[1] = method name, args[2] = JSON array of args.
/// Returns a JSON string encoding the result (or "null").
pub fn native_js_call(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Instance external method: args[0] is the WebView receiver, then
    // (obj, method, argsJson). Older 3-arg form omits the receiver.
    let base = if args.len() >= 4 { 1 } else { 0 };
    let obj = args.get(base).map(|v| v.as_ref()).unwrap_or(0);
    let name = vm.str_of(args.get(base + 1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let args_json = vm.str_of(args.get(base + 2).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
    let out = call_bridge(vm, Val::Ref(obj), &name, &args_json)?;
    let s = vm.alloc_string(&out);
    Ok(Val::Ref(s))
}

/// Invoke a method on a Java object registered via `addJavascriptInterface`.
/// `args_json` is a JSON array; returns a JSON-encoded result (or "null").
pub fn call_bridge(vm: &mut Vm, obj_val: Val, name: &str, args_json: &str) -> Result<String, VmError> {
    let obj = obj_val.as_ref();
    let name = String::from(name);
    let args_json = String::from(args_json);
    let jargs = match parse_json(&args_json) { Some(JVal::Arr(a)) => a, _ => Vec::new() };
    if obj == 0 || name.is_empty() { return Ok(String::from("null")); }
    let cls = vm.class_of(obj).map(String::from).unwrap_or_default();
    // Find a matching method (name + arity) on the class hierarchy.
    let mut found: Option<(String, String)> = None;
    let mut cur = Some(cls.clone());
    let mut depth = 0;
    while let Some(d) = cur {
        depth += 1;
        if depth > 32 { break; }
        if let Some(c) = vm.class_info(&d) {
            for k in c.methods.keys() {
                if let Some(lp) = k.find('(') {
                    if &k[..lp] == name && parse_param_types(k).len() == jargs.len() {
                        found = Some((d.clone(), k.clone()));
                        break;
                    }
                }
            }
            if found.is_some() { break; }
            cur = c.superclass.clone();
        } else { break; }
    }
    let (owner, key) = match found {
        Some(x) => x,
        None => {
            // Try a one-arg Object overload with a JSON string (common: postMessage(String)).
            if let Some(c) = vm.class_info(&cls) {
                if c.methods.contains_key(&format!("{}(Ljava/lang/String;)V", name)) {
                    let s = vm.alloc_string(&args_json);
                    let _ = vm.invoke_virtual(obj, &format!("{}(Ljava/lang/String;)V", name), &[Val::Ref(s)]);
                }
            }
            return Ok(String::from("null"));
        }
    };
    let ptypes = parse_param_types(&key);
    let mut call_args: Vec<Val> = alloc::vec![Val::Ref(obj)];
    for (i, pt) in ptypes.iter().enumerate() {
        let j = jargs.get(i).cloned().unwrap_or(JVal::Null);
        call_args.push(jval_to_val(vm, &j, pt)?);
    }
    let r = vm.call_def(&owner, &key, &call_args);
    let out = match r {
        Ok(v) => to_json(&val_to_jval(vm, v)),
        Err(_) => String::from("null"),
    };
    Ok(out)
}

/// Native: JSON.parse (returns Map/List/String/Number/Boolean/null as VM values).
pub fn native_js_json_parse(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Instance external method: args[0] is the WebView receiver, args[1] the JSON.
    let v = args.get(1).or_else(|| args.get(0)).copied().unwrap_or(Val::Ref(0));
    let s = vm.str_of(v.as_ref()).map(String::from).unwrap_or_default();
    match parse_json(&s) {
        Some(j) => jval_to_val(vm, &j, "Ljava/lang/Object;"),
        None => Ok(Val::Ref(0)),
    }
}

/// Native: JSON.stringify of a VM value.
pub fn native_js_json_stringify(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // Instance external method: args[0] is the WebView receiver, args[1] the value.
    let v = args.get(1).or_else(|| args.get(0)).copied().unwrap_or(Val::Ref(0));
    let j = val_to_jval(vm, v);
    let s = vm.alloc_string(&to_json(&j));
    Ok(Val::Ref(s))
}

pub fn register(vm: &mut Vm) {
    vm.register_native("Landroid/webkit/WebView;", "nativeJsCall", "(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", native_js_call);
    vm.register_native("Landroid/webkit/WebView;", "nativeJsonParse", "(Ljava/lang/String;)Ljava/lang/Object;", native_js_json_parse);
    vm.register_native("Landroid/webkit/WebView;", "nativeJsonStringify", "(Ljava/lang/Object;)Ljava/lang/String;", native_js_json_stringify);
    vm.register_native("Landroid/webkit/WebView;", "nativeLoadHtml", "(Ljava/lang/String;[Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", crate::jsengine::native_webview_load);
    vm.register_native("Landroid/webkit/WebView;", "nativeEvalJs", "(Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", crate::jsengine::native_webview_eval);
    vm.register_native("Landroid/webkit/WebView;", "nativeTapLine", "(ILjava/lang/String;)Ljava/lang/String;", crate::jsengine::native_webview_tap_line);
}
