//! `java.util.stream` builtins: list/array-backed Stream, IntStream,
//! LongStream, DoubleStream, Collectors and Spliterator shims.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::java::{ACC_ABSTRACT, ACC_FINAL, ACC_INTERFACE, ACC_PUBLIC, ACC_STATIC};
use crate::vm::{ObjData, Val, Vm, VmError};

// ---- java.util.stream: list-backed Stream / IntStream / LongStream / DoubleStream ----
fn stream_elem_list(vm: &Vm, r: u32) -> Vec<Val> {
    if r == 0 { return Vec::new(); }
    if let Ok(Val::Ref(l)) = vm.get_instance_field(r, "list") {
        if l != 0 {
            let size = match vm.get_instance_field(l, "size") { Ok(Val::Int(n)) => n, _ => 0 };
            let data = match vm.get_instance_field(l, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
            if data != 0 {
                if let Ok(o) = vm.obj(data) {
                    if let ObjData::Array(ref a) = o.data {
                        let mut out = Vec::new();
                        for i in 0..(size as usize).min(a.len()) { out.push(a[i]); }
                        return out;
                    }
                }
            }
        }
    }
    Vec::new()
}
fn stream_set_list(vm: &mut Vm, r: u32, items: &[Val]) -> Result<(), VmError> {
    let l = vm.alloc_obj("Ljava/util/ArrayList;")?;
    vm.invoke_virtual(l, "<init>()V", &[])?;
    for it in items.iter() { vm.invoke_virtual(l, "add(Ljava/lang/Object;)Z", &[*it])?; }
    vm.set_instance_field(r, "list", Val::Ref(l))?;
    Ok(())
}
fn stream_new(vm: &mut Vm, items: &[Val]) -> Result<u32, VmError> {
    let st = vm.alloc_obj("Ljava/util/stream/Stream;")?;
    stream_set_list(vm, st, items)?;
    Ok(st)
}
fn stream_int_items(vm: &Vm, r: u32) -> Vec<i64> {
    if r == 0 { return Vec::new(); }
    if let Ok(Val::Ref(a)) = vm.get_instance_field(r, "ints") {
        if a != 0 { if let Ok(o) = vm.obj(a) { if let ObjData::Array(ref v) = o.data { return v.iter().map(|x| x.as_long()).collect(); } } }
    }
    if let Ok(Val::Ref(l)) = vm.get_instance_field(r, "list") {
        if l != 0 {
            let size = match vm.get_instance_field(l, "size") { Ok(Val::Int(n)) => n, _ => 0 };
            let data = match vm.get_instance_field(l, "data") { Ok(Val::Ref(d)) => d, _ => 0 };
            if data != 0 {
                if let Ok(o) = vm.obj(data) {
                    if let ObjData::Array(ref a) = o.data {
                        let mut out = Vec::new();
                        for i in 0..(size as usize).min(a.len()) {
                            let v = a[i];
                            if let Ok(Val::Ref(b)) = Ok::<Val, VmError>(v) {
                                if b != 0 {
                                    if let Ok(bv) = vm.get_instance_field(b, "value") { out.push(bv.as_long()); continue; }
                                }
                            }
                            out.push(v.as_long());
                        }
                        return out;
                    }
                }
            }
        }
    }
    Vec::new()
}
fn int_box(vm: &mut Vm, v: i64) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/lang/Integer;")?;
    vm.set_instance_field(o, "value", Val::Int(v as i32))?;
    Ok(Val::Ref(o))
}
fn long_box(vm: &mut Vm, v: i64) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/lang/Long;")?;
    vm.set_instance_field(o, "value", Val::Long(v))?;
    Ok(Val::Ref(o))
}
fn double_box(vm: &mut Vm, v: f64) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/lang/Double;")?;
    vm.set_instance_field(o, "value", Val::Double(v))?;
    Ok(Val::Ref(o))
}
fn int_stream_new(vm: &mut Vm, vals: &[i64]) -> Result<u32, VmError> {
    let st = vm.alloc_obj("Ljava/util/stream/IntStream;")?;
    let arr = vm.alloc_array("[J", vals.len(), Val::Long(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in vals.iter().enumerate() { a[i] = Val::Long(*v); } }
    vm.set_instance_field(st, "ints", Val::Ref(arr))?;
    Ok(st)
}
fn stream_from_string_chars(vm: &mut Vm, s: &str, codepoints: bool) -> Result<Val, VmError> {
    let mut vals: Vec<i64> = Vec::new();
    if codepoints { for c in s.chars() { vals.push(c as i64); } }
    else { for c in s.chars() { let mut b = [0u8; 4]; let e = c.encode_utf8(&mut b); for x in e.bytes() { vals.push(x as i64); } } }
    let st = int_stream_new(vm, &vals)?;
    Ok(Val::Ref(st))
}
pub fn native_string_chars(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    stream_from_string_chars(vm, &s, false)
}
pub fn native_string_code_points(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = vm.str_of(args[0].as_ref()).map(String::from).unwrap_or_default();
    stream_from_string_chars(vm, &s, true)
}
pub fn native_coll_stream(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut items: Vec<Val> = Vec::new();
    if r != 0 {
        if let Ok(it) = vm.invoke_virtual(r, "iterator()Ljava/util/Iterator;", &[]) {
            if it.as_ref() != 0 {
                loop {
                    let has = vm.invoke_virtual(it.as_ref(), "hasNext()Z", &[]).map(|v| v.as_int()).unwrap_or(0);
                    if has == 0 { break; }
                    let v = vm.invoke_virtual(it.as_ref(), "next()Ljava/lang/Object;", &[]).unwrap_or(Val::Ref(0));
                    items.push(v);
                }
            }
        }
    }
    let st = stream_new(vm, &items)?;
    Ok(Val::Ref(st))
}
pub fn native_array_stream(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = args[0].as_ref();
    let mut items: Vec<Val> = Vec::new();
    if arr != 0 {
        if let Ok(o) = vm.obj(arr) { if let ObjData::Array(ref a) = o.data { items.extend_from_slice(a); } }
    }
    let st = stream_new(vm, &items)?;
    Ok(Val::Ref(st))
}
fn native_intstream_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_int() as i64; let b = args[1].as_int() as i64;
    let mut vals: Vec<i64> = Vec::new();
    let mut i = a;
    while i < b { vals.push(i); i += 1; }
    let st = int_stream_new(vm, &vals)?;
    Ok(Val::Ref(st))
}
fn native_intstream_range_closed(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = args[0].as_int() as i64; let b = args[1].as_int() as i64;
    let mut vals: Vec<i64> = Vec::new();
    let mut i = a;
    while i <= b { vals.push(i); i += 1; }
    let st = int_stream_new(vm, &vals)?;
    Ok(Val::Ref(st))
}
fn native_intstream_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let mut vals: Vec<i64> = Vec::new();
    if args.len() == 1 && args[0].as_ref() != 0 {
        if let Ok(o) = vm.obj(args[0].as_ref()) { if let ObjData::Array(ref a) = o.data { for v in a.iter() { vals.push(v.as_long()); } } }
    } else { for v in args.iter() { vals.push(v.as_long()); } }
    let st = int_stream_new(vm, &vals)?;
    Ok(Val::Ref(st))
}
fn native_stream_count(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    if cls.contains("IntStream") || cls.contains("LongStream") || cls.contains("DoubleStream") {
        Ok(Val::Long(stream_int_items(vm, r).len() as i64))
    } else { Ok(Val::Long(stream_elem_list(vm, r).len() as i64)) }
}
fn native_stream_to_array(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    if cls.contains("IntStream") {
        let vals = stream_int_items(vm, r);
        let arr = vm.alloc_array("[I", vals.len(), Val::Int(0))?;
        if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in vals.iter().enumerate() { a[i] = Val::Int(*v as i32); } }
        return Ok(Val::Ref(arr));
    }
    if cls.contains("LongStream") {
        let vals = stream_int_items(vm, r);
        let arr = vm.alloc_array("[J", vals.len(), Val::Long(0))?;
        if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in vals.iter().enumerate() { a[i] = Val::Long(*v); } }
        return Ok(Val::Ref(arr));
    }
    if cls.contains("DoubleStream") {
        let vals = stream_int_items(vm, r);
        let arr = vm.alloc_array("[D", vals.len(), Val::Double(0.0))?;
        if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in vals.iter().enumerate() { a[i] = Val::Double(*v as f64); } }
        return Ok(Val::Ref(arr));
    }
    let items = stream_elem_list(vm, r);
    let arr = vm.alloc_array("[Ljava/lang/Object;", items.len(), Val::Ref(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in items.iter().enumerate() { a[i] = *v; } }
    Ok(Val::Ref(arr))
}
fn native_stream_to_array_typed(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let items = stream_elem_list(vm, r);
    let gen = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let mut elem_desc = String::from("[Ljava/lang/Object;");
    if gen != 0 {
        if let Ok(Val::Ref(desc)) = vm.invoke_virtual(gen, "apply(I)Ljava/lang/Object;", &[Val::Int(items.len() as i32)]) {
            if desc != 0 { if let Some(d) = vm.str_of(desc) { if d.starts_with('[') { elem_desc = String::from(d); } } }
        }
    }
    let arr = vm.alloc_array(&elem_desc, items.len(), Val::Ref(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in items.iter().enumerate() { a[i] = *v; } }
    Ok(Val::Ref(arr))
}
fn native_stream_to_list(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let items = stream_elem_list(vm, args[0].as_ref());
    let l = vm.alloc_obj("Ljava/util/ArrayList;")?;
    vm.invoke_virtual(l, "<init>()V", &[])?;
    for v in items.iter() { vm.invoke_virtual(l, "add(Ljava/lang/Object;)Z", &[*v])?; }
    Ok(Val::Ref(l))
}
fn native_stream_to_set(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let items = stream_elem_list(vm, args[0].as_ref());
    let s = vm.alloc_obj("Ljava/util/HashSet;")?;
    vm.invoke_virtual(s, "<init>()V", &[])?;
    for v in items.iter() { vm.invoke_virtual(s, "add(Ljava/lang/Object;)Z", &[*v])?; }
    Ok(Val::Ref(s))
}
fn native_stream_map(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let fnv = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    let is_int = cls.contains("IntStream") || cls.contains("LongStream") || cls.contains("DoubleStream");
    let mut out: Vec<Val> = Vec::new();
    if is_int {
        for v in stream_int_items(vm, r) {
            let arg = if cls.contains("DoubleStream") { Val::Double(v as f64) } else if cls.contains("LongStream") { Val::Long(v) } else { Val::Int(v as i32) };
            let mname = if cls.contains("DoubleStream") { "applyAsDouble(D)D" } else if cls.contains("LongStream") { "applyAsLong(J)J" } else { "applyAsInt(I)I" };
            let mut res = Val::Ref(0);
            if fnv != 0 {
                match vm.invoke_virtual(fnv, mname, &[arg]) {
                    Ok(x) => res = x,
                    Err(_) => { let b = if cls.contains("DoubleStream") { double_box(vm, v as f64)? } else if cls.contains("LongStream") { long_box(vm, v)? } else { int_box(vm, v)? };
                        res = vm.invoke_virtual(fnv, "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[b]).unwrap_or(Val::Ref(0)); }
                }
            }
            if cls.contains("DoubleStream") { let d = match res { Val::Double(d) => d, Val::Ref(b) if b != 0 => vm.get_instance_field(b, "value").map(|v| v.as_double()).unwrap_or(0.0), _ => res.as_double() }; out.push(Val::Double(d)); }
            else if cls.contains("LongStream") { let d = match res { Val::Long(d) => d, Val::Ref(b) if b != 0 => vm.get_instance_field(b, "value").map(|v| v.as_long()).unwrap_or(0), _ => res.as_long() }; out.push(Val::Long(d)); }
            else { let d = match res { Val::Int(d) => d, Val::Ref(b) if b != 0 => vm.get_instance_field(b, "value").map(|v| v.as_int()).unwrap_or(0), _ => res.as_int() }; out.push(Val::Int(d)); }
        }
        let mut vals: Vec<i64> = Vec::new();
        for v in out.iter() { vals.push(if cls.contains("DoubleStream") { v.as_double() as i64 } else { v.as_long() }); }
        let st = int_stream_new(vm, &vals)?;
        return Ok(Val::Ref(st));
    }
    for v in stream_elem_list(vm, r) {
        let mapped = if fnv != 0 { vm.invoke_virtual(fnv, "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[v]).unwrap_or(Val::Ref(0)) } else { Val::Ref(0) };
        out.push(mapped);
    }
    let st = stream_new(vm, &out)?;
    Ok(Val::Ref(st))
}
fn native_stream_map_to_int(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let fnv = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let mut vals: Vec<i64> = Vec::new();
    for v in stream_elem_list(vm, r) {
        let m = if fnv != 0 { match vm.invoke_virtual(fnv, "applyAsInt(Ljava/lang/Object;)I", &[v]) { Ok(x) => x.as_int() as i64, Err(_) => { let b = int_box(vm, v.as_int() as i64)?; vm.invoke_virtual(fnv, "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[b]).map(|x| x.as_int() as i64).unwrap_or(0) } } } else { 0 };
        vals.push(m);
    }
    let st = int_stream_new(vm, &vals)?; Ok(Val::Ref(st))
}
fn native_stream_map_to_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let fnv = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let mut vals: Vec<i64> = Vec::new();
    for v in stream_elem_list(vm, r) {
        let m = if fnv != 0 { match vm.invoke_virtual(fnv, "applyAsLong(Ljava/lang/Object;)J", &[v]) { Ok(x) => x.as_long(), Err(_) => { let b = long_box(vm, v.as_long())?; vm.invoke_virtual(fnv, "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[b]).map(|x| x.as_long()).unwrap_or(0) } } } else { 0 };
        vals.push(m);
    }
    let st = int_stream_new(vm, &vals)?; Ok(Val::Ref(st))
}
fn native_stream_map_to_double(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let fnv = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let mut vals: Vec<i64> = Vec::new();
    for v in stream_elem_list(vm, r) {
        let m = if fnv != 0 { match vm.invoke_virtual(fnv, "applyAsDouble(Ljava/lang/Object;)D", &[v]) { Ok(x) => x.as_double() as i64, Err(_) => { let b = double_box(vm, v.as_double())?; vm.invoke_virtual(fnv, "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[b]).map(|x| x.as_double() as i64).unwrap_or(0) } } } else { 0 };
        vals.push(m);
    }
    let st = int_stream_new(vm, &vals)?; Ok(Val::Ref(st))
}
fn native_stream_filter(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let fnv = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let mut out: Vec<Val> = Vec::new();
    for v in stream_elem_list(vm, r) {
        let keep = if fnv != 0 { match vm.invoke_virtual(fnv, "test(Ljava/lang/Object;)Z", &[v]) { Ok(x) => x.as_int() != 0, Err(_) => true } } else { true };
        if keep { out.push(v); }
    }
    let st = stream_new(vm, &out)?; Ok(Val::Ref(st))
}
fn native_stream_for_each(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let fnv = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    if cls.contains("IntStream") || cls.contains("LongStream") || cls.contains("DoubleStream") {
        for v in stream_int_items(vm, r) {
            if fnv != 0 {
                if cls.contains("IntStream") { let _ = vm.invoke_virtual(fnv, "accept(I)V", &[Val::Int(v as i32)]); }
                else if cls.contains("LongStream") { let _ = vm.invoke_virtual(fnv, "accept(J)V", &[Val::Long(v)]); }
                else { let _ = vm.invoke_virtual(fnv, "accept(D)V", &[Val::Double(v as f64)]); }
            }
        }
    } else {
        for v in stream_elem_list(vm, r) { if fnv != 0 { let _ = vm.invoke_virtual(fnv, "accept(Ljava/lang/Object;)V", &[v]); } }
    }
    Ok(Val::Int(0))
}
fn native_stream_limit(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let n = args.get(1).map(|v| v.as_long()).unwrap_or(0).max(0) as usize;
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    if cls.contains("IntStream") || cls.contains("LongStream") || cls.contains("DoubleStream") {
        let mut vals = stream_int_items(vm, r); vals.truncate(n);
        let st = int_stream_new(vm, &vals)?; return Ok(Val::Ref(st));
    }
    let mut items = stream_elem_list(vm, r); items.truncate(n);
    let st = stream_new(vm, &items)?; Ok(Val::Ref(st))
}
fn native_stream_skip(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let n = args.get(1).map(|v| v.as_long()).unwrap_or(0).max(0) as usize;
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    if cls.contains("IntStream") || cls.contains("LongStream") || cls.contains("DoubleStream") {
        let vals = stream_int_items(vm, r); let sl: Vec<i64> = vals.into_iter().skip(n).collect();
        let st = int_stream_new(vm, &sl)?; return Ok(Val::Ref(st));
    }
    let items = stream_elem_list(vm, r); let sl: Vec<Val> = items.into_iter().skip(n).collect();
    let st = stream_new(vm, &sl)?; Ok(Val::Ref(st))
}
fn native_stream_distinct(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut out: Vec<Val> = Vec::new();
    for v in stream_elem_list(vm, r) {
        let dup = out.iter().any(|x| x.as_ref() == v.as_ref());
        if !dup { out.push(v); }
    }
    let st = stream_new(vm, &out)?; Ok(Val::Ref(st))
}
fn native_stream_sorted(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut items = stream_elem_list(vm, r);
    let cmp = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    // insertion sort using comparator or natural String compare
    let n = items.len();
    for i in 1..n {
        let mut j = i;
        while j > 0 {
            let c = if cmp != 0 { vm.invoke_virtual(cmp, "compare(Ljava/lang/Object;Ljava/lang/Object;)I", &[items[j-1], items[j]]).map(|v| v.as_int()).unwrap_or(0) }
                    else { let a = vm.str_of(items[j-1].as_ref()).unwrap_or(""); let b = vm.str_of(items[j].as_ref()).unwrap_or(""); if a <= b { -1 } else { 1 } };
            if c > 0 { items.swap(j-1, j); j -= 1; } else { break; }
        }
    }
    let st = stream_new(vm, &items)?; Ok(Val::Ref(st))
}
fn native_stream_find_first(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let items = stream_elem_list(vm, args[0].as_ref());
    let opt = vm.alloc_obj("Ljava/util/Optional;")?;
    vm.set_instance_field(opt, "value", items.first().copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Ref(opt))
}
fn native_stream_any_match(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let fnv = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    for v in stream_elem_list(vm, r) {
        if fnv != 0 { if vm.invoke_virtual(fnv, "test(Ljava/lang/Object;)Z", &[v]).map(|x| x.as_int() != 0).unwrap_or(false) { return Ok(Val::Int(1)); } }
    }
    Ok(Val::Int(0))
}
fn native_stream_all_match(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let fnv = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    for v in stream_elem_list(vm, r) {
        if fnv != 0 { if !vm.invoke_virtual(fnv, "test(Ljava/lang/Object;)Z", &[v]).map(|x| x.as_int() != 0).unwrap_or(true) { return Ok(Val::Int(0)); } }
    }
    Ok(Val::Int(1))
}
fn native_stream_none_match(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let x = native_stream_any_match(vm, args)?; Ok(Val::Int(if x.as_int() == 0 { 1 } else { 0 }))
}
fn native_stream_reduce(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let items = stream_elem_list(vm, args[0].as_ref());
    if args.len() >= 3 {
        let mut acc = args[1]; let fnv = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
        for v in items { if fnv != 0 { acc = vm.invoke_virtual(fnv, "apply(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[acc, v]).unwrap_or(acc); } }
        return Ok(acc);
    }
    let fnv = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    if items.is_empty() { return Ok(Val::Ref(0)); }
    let mut acc = items[0];
    for v in items.into_iter().skip(1) { if fnv != 0 { acc = vm.invoke_virtual(fnv, "apply(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[acc, v]).unwrap_or(acc); } }
    Ok(acc)
}
fn native_stream_collect(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let col = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let items = stream_elem_list(vm, r);
    if col == 0 { let l = vm.alloc_obj("Ljava/util/ArrayList;")?; vm.invoke_virtual(l, "<init>()V", &[])?; for v in items { vm.invoke_virtual(l, "add(Ljava/lang/Object;)Z", &[v])?; } return Ok(Val::Ref(l)); }
    // Collector stub carries "kind" ("list"/"set"/"join"/"map") + joiner + functions.
    let kind = match vm.get_instance_field(col, "kind") { Ok(Val::Ref(k)) if k != 0 => vm.str_of(k).map(String::from).unwrap_or_default(), _ => String::from("list") };
    if kind == "join" {
        let sep = match vm.get_instance_field(col, "sep") { Ok(Val::Ref(k)) if k != 0 => vm.str_of(k).map(String::from).unwrap_or_default(), _ => String::new() };
        let mut out = String::new();
        for (i, v) in items.iter().enumerate() {
            if i > 0 { out.push_str(&sep); }
            let s = vm.str_of(v.as_ref()).map(String::from).unwrap_or_else(|| format!("{:?}", v));
            out.push_str(&s);
        }
        let sr = vm.alloc_string(&out); return Ok(Val::Ref(sr));
    }
    if kind == "set" {
        let s = vm.alloc_obj("Ljava/util/HashSet;")?; vm.invoke_virtual(s, "<init>()V", &[])?;
        for v in items { vm.invoke_virtual(s, "add(Ljava/lang/Object;)Z", &[v])?; }
        return Ok(Val::Ref(s));
    }
    if kind == "map" {
        let kf = match vm.get_instance_field(col, "kf") { Ok(Val::Ref(x)) => x, _ => 0 };
        let vf = match vm.get_instance_field(col, "vf") { Ok(Val::Ref(x)) => x, _ => 0 };
        let m = vm.alloc_obj("Ljava/util/HashMap;")?; vm.invoke_virtual(m, "<init>()V", &[])?;
        for v in items {
            let k = if kf != 0 { vm.invoke_virtual(kf, "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[v]).unwrap_or(Val::Ref(0)) } else { v };
            let vv = if vf != 0 { vm.invoke_virtual(vf, "apply(Ljava/lang/Object;)Ljava/lang/Object;", &[v]).unwrap_or(Val::Ref(0)) } else { v };
            vm.invoke_virtual(m, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[k, vv])?;
        }
        return Ok(Val::Ref(m));
    }
    let l = vm.alloc_obj("Ljava/util/ArrayList;")?; vm.invoke_virtual(l, "<init>()V", &[])?;
    for v in items { vm.invoke_virtual(l, "add(Ljava/lang/Object;)Z", &[v])?; }
    Ok(Val::Ref(l))
}
fn native_stream_collect_supplier(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let sup = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let acc = args.get(2).map(|v| v.as_ref()).unwrap_or(0);
    let comb = args.get(3).map(|v| v.as_ref()).unwrap_or(0);
    let mut res = if sup != 0 { vm.invoke_virtual(sup, "get()Ljava/lang/Object;", &[]).unwrap_or(Val::Ref(0)) } else { Val::Ref(0) };
    for v in stream_elem_list(vm, r) { if acc != 0 { let _ = vm.invoke_virtual(acc, "accept(Ljava/lang/Object;Ljava/lang/Object;)V", &[res, v]); } }
    if comb != 0 { let _ = vm.invoke_virtual(comb, "apply(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[res, res]); }
    Ok(res)
}
fn native_stream_find_any(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { native_stream_find_first(vm, args) }
fn native_stream_min_max(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let items = stream_elem_list(vm, args[0].as_ref());
    let cmp = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let mut best: Option<Val> = None;
    for v in items {
        best = Some(match best { None => v, Some(b) => {
            let c = if cmp != 0 { vm.invoke_virtual(cmp, "compare(Ljava/lang/Object;Ljava/lang/Object;)I", &[v, b]).map(|x| x.as_int()).unwrap_or(0) }
                    else { let a = vm.str_of(v.as_ref()).unwrap_or(""); let bb = vm.str_of(b.as_ref()).unwrap_or(""); if a < bb { -1 } else if a > bb { 1 } else { 0 } };
            let is_min = vm.call_names.last().map(|n| n.contains(".min")).unwrap_or(false);
            if (is_min && c < 0) || (!is_min && c > 0) { v } else { b }
        } });
    }
    let opt = vm.alloc_obj("Ljava/util/Optional;")?;
    vm.set_instance_field(opt, "value", best.unwrap_or(Val::Ref(0)))?;
    Ok(Val::Ref(opt))
}
fn native_stream_peek(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref(); let fnv = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
    let items = stream_elem_list(vm, r);
    if fnv != 0 { for v in items.iter() { let _ = vm.invoke_virtual(fnv, "accept(Ljava/lang/Object;)V", &[*v]); } }
    let st = stream_new(vm, &items)?; Ok(Val::Ref(st))
}
fn native_stream_identity(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let r = args[0]; Ok(r) }
fn native_stream_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> { let _ = args; Ok(Val::Ref(0)) }
fn native_stream_false(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn native_stream_true(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn native_stream_iterator(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let l = native_stream_to_list(vm, args)?;
    vm.invoke_virtual(l.as_ref(), "iterator()Ljava/util/Iterator;", &[])
}
fn native_intstream_sum(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let vals = stream_int_items(vm, r);
    let s: i64 = vals.iter().sum();
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    if cls.contains("DoubleStream") { Ok(Val::Double(s as f64)) } else if cls.contains("IntStream") { Ok(Val::Int(s as i32)) } else { Ok(Val::Long(s)) }
}
fn native_intstream_avg(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let vals = stream_int_items(vm, args[0].as_ref());
    let opt = vm.alloc_obj("Ljava/util/OptionalDouble;")?;
    if vals.is_empty() { vm.set_instance_field(opt, "value", Val::Double(0.0))?; vm.set_instance_field(opt, "present", Val::Int(0))?; }
    else { let avg = vals.iter().sum::<i64>() as f64 / vals.len() as f64; vm.set_instance_field(opt, "value", Val::Double(avg))?; vm.set_instance_field(opt, "present", Val::Int(1))?; }
    Ok(Val::Ref(opt))
}
fn native_intstream_minmax(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let vals = stream_int_items(vm, r);
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    let is_min = vm.call_names.last().map(|n| n.contains(".min")).unwrap_or(false);
    let best = if vals.is_empty() { None } else if is_min { vals.iter().min().copied() } else { vals.iter().max().copied() };
    let opt = if cls.contains("DoubleStream") { vm.alloc_obj("Ljava/util/OptionalDouble;")? } else if cls.contains("IntStream") { vm.alloc_obj("Ljava/util/OptionalInt;")? } else { vm.alloc_obj("Ljava/util/OptionalLong;")? };
    let has = best.is_some();
    if cls.contains("DoubleStream") { vm.set_instance_field(opt, "value", Val::Double(best.unwrap_or(0) as f64))?; }
    else if cls.contains("IntStream") { vm.set_instance_field(opt, "value", Val::Int(best.unwrap_or(0) as i32))?; }
    else { vm.set_instance_field(opt, "value", Val::Long(best.unwrap_or(0)))?; }
    vm.set_instance_field(opt, "present", Val::Int(if has { 1 } else { 0 }))?;
    Ok(Val::Ref(opt))
}
fn native_intstream_sorted(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let mut vals = stream_int_items(vm, r);
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    let is_double = cls.contains("DoubleStream");
    if is_double { vals.sort(); } else { vals.sort(); }
    let st = int_stream_new(vm, &vals)?;
    let _ = is_double;
    Ok(Val::Ref(st))
}
fn native_intstream_boxed(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    let mut items: Vec<Val> = Vec::new();
    for v in stream_int_items(vm, r) {
        items.push(if cls.contains("IntStream") { int_box(vm, v)? } else if cls.contains("DoubleStream") { double_box(vm, v as f64)? } else { long_box(vm, v)? });
    }
    let st = stream_new(vm, &items)?; Ok(Val::Ref(st))
}
fn native_intstream_as_double(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let vals = stream_int_items(vm, args[0].as_ref());
    let st = vm.alloc_obj("Ljava/util/stream/DoubleStream;")?;
    let arr = vm.alloc_array("[J", vals.len(), Val::Long(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { for (i, v) in vals.iter().enumerate() { a[i] = Val::Long(*v); } }
    vm.set_instance_field(st, "ints", Val::Ref(arr))?;
    Ok(Val::Ref(st))
}
fn native_intstream_as_long(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let vals = stream_int_items(vm, args[0].as_ref());
    let st = int_stream_new(vm, &vals)?;
    let _ = vm.set_instance_field(st, "long", Val::Int(1));
    Ok(Val::Ref(st))
}
fn native_intstream_summary(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = args[0].as_ref();
    let cls = vm.class_of(r).map(String::from).unwrap_or_default();
    let vals = stream_int_items(vm, r);
    let name = if cls.contains("IntStream") { "Ljava/util/IntSummaryStatistics;" } else if cls.contains("DoubleStream") { "Ljava/util/DoubleSummaryStatistics;" } else { "Ljava/util/LongSummaryStatistics;" };
    let o = vm.alloc_obj(name)?;
    let count = vals.len() as i64;
    let sum: i64 = vals.iter().sum();
    let min = vals.iter().min().copied().unwrap_or(0);
    let max = vals.iter().max().copied().unwrap_or(0);
    vm.set_instance_field(o, "count", Val::Long(count))?;
    if cls.contains("IntStream") { vm.set_instance_field(o, "sum", Val::Long(sum))?; vm.set_instance_field(o, "min", Val::Int(min as i32))?; vm.set_instance_field(o, "max", Val::Int(max as i32))?; }
    else if cls.contains("DoubleStream") { vm.set_instance_field(o, "sum", Val::Double(sum as f64))?; vm.set_instance_field(o, "min", Val::Double(min as f64))?; vm.set_instance_field(o, "max", Val::Double(max as f64))?; }
    else { vm.set_instance_field(o, "sum", Val::Long(sum))?; vm.set_instance_field(o, "min", Val::Long(min))?; vm.set_instance_field(o, "max", Val::Long(max))?; }
    Ok(Val::Ref(o))
}
fn native_collectors_to_list(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/util/stream/Collector;")?;
    let k = vm.alloc_string("list"); vm.set_instance_field(o, "kind", Val::Ref(k))?;
    Ok(Val::Ref(o))
}
fn native_collectors_to_set(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/util/stream/Collector;")?;
    let k = vm.alloc_string("set"); vm.set_instance_field(o, "kind", Val::Ref(k))?;
    Ok(Val::Ref(o))
}
fn native_collectors_joining(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/util/stream/Collector;")?;
    let k = vm.alloc_string("join"); vm.set_instance_field(o, "kind", Val::Ref(k))?;
    let sep = args.get(0).copied().unwrap_or(Val::Ref(0));
    if sep.as_ref() != 0 { vm.set_instance_field(o, "sep", sep)?; }
    Ok(Val::Ref(o))
}
fn native_collectors_to_map(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/util/stream/Collector;")?;
    let k = vm.alloc_string("map"); vm.set_instance_field(o, "kind", Val::Ref(k))?;
    vm.set_instance_field(o, "kf", args.get(0).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(o, "vf", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Ref(o))
}
fn native_collector_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/util/stream/Collector;")?;
    let k = vm.alloc_string("custom"); vm.set_instance_field(o, "kind", Val::Ref(k))?;
    vm.set_instance_field(o, "supplier", args.get(0).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(o, "accumulator", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(o, "combiner", args.get(2).copied().unwrap_or(Val::Ref(0)))?;
    vm.set_instance_field(o, "finisher", args.get(3).copied().unwrap_or(Val::Ref(0)))?;
    Ok(Val::Ref(o))
}
fn native_optional_int_get(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "value") { Ok(v) => Ok(v), Err(_) => Ok(Val::Int(0)) }
}
fn native_optional_int_present(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "present") { Ok(Val::Int(x)) => Ok(Val::Int(x)), _ => Ok(Val::Int(0)) }
}
fn native_optional_int_or_else(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let p = match vm.get_instance_field(args[0].as_ref(), "present") { Ok(Val::Int(x)) => x, _ => 0 };
    if p != 0 { match vm.get_instance_field(args[0].as_ref(), "value") { Ok(v) => Ok(v), Err(_) => Ok(args.get(1).copied().unwrap_or(Val::Int(0))) } }
    else { Ok(args.get(1).copied().unwrap_or(Val::Int(0))) }
}
fn native_streamsupport_stream(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let sp = args.get(0).map(|v| v.as_ref()).unwrap_or(0);
    let mut items: Vec<Val> = Vec::new();
    if sp != 0 {
        if let Ok(it) = vm.invoke_virtual(sp, "tryAdvance(Ljava/util/function/Consumer;)Z", &[Val::Ref(0)]) { let _ = it; }
    }
    let st = stream_new(vm, &items)?; Ok(Val::Ref(st))
}

pub fn register(vm: &mut Vm) {
    // Interfaces
    vm.reg_class("Ljava/util/stream/BaseStream;", Some("Ljava/lang/Object;"), &["Ljava/lang/AutoCloseable;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/stream/Stream;", Some("Ljava/lang/Object;"), &["Ljava/util/stream/BaseStream;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/stream/IntStream;", Some("Ljava/lang/Object;"), &["Ljava/util/stream/BaseStream;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/stream/LongStream;", Some("Ljava/lang/Object;"), &["Ljava/util/stream/BaseStream;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/stream/DoubleStream;", Some("Ljava/lang/Object;"), &["Ljava/util/stream/BaseStream;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/stream/Collector;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/stream/Collector$Characteristics;", Some("Ljava/lang/Enum;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/util/Spliterator;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/Spliterator$OfInt;", Some("Ljava/lang/Object;"), &["Ljava/util/Spliterator;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/Spliterator$OfLong;", Some("Ljava/lang/Object;"), &["Ljava/util/Spliterator;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/Spliterator$OfDouble;", Some("Ljava/lang/Object;"), &["Ljava/util/Spliterator;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/PrimitiveIterator;", Some("Ljava/lang/Object;"), &["Ljava/util/Iterator;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/PrimitiveIterator$OfInt;", Some("Ljava/lang/Object;"), &["Ljava/util/PrimitiveIterator;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/PrimitiveIterator$OfLong;", Some("Ljava/lang/Object;"), &["Ljava/util/PrimitiveIterator;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/util/PrimitiveIterator$OfDouble;", Some("Ljava/lang/Object;"), &["Ljava/util/PrimitiveIterator;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);

    // Stream fields (list backing)
    vm.reg_inst_field("Ljava/util/stream/Stream;", "list", "Ljava/util/List;");
    vm.reg_inst_field("Ljava/util/stream/IntStream;", "list", "Ljava/util/List;");
    vm.reg_inst_field("Ljava/util/stream/IntStream;", "ints", "[J");
    vm.reg_inst_field("Ljava/util/stream/LongStream;", "ints", "[J");
    vm.reg_inst_field("Ljava/util/stream/DoubleStream;", "ints", "[J");

    // Stream methods
    let s = "Ljava/util/stream/Stream;";
    for (m, k, f) in [
        ("count", "()J", native_stream_count as crate::vm::NativeFn),
        ("toArray", "()[Ljava/lang/Object;", native_stream_to_array),
        ("toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", native_stream_to_array_typed),
        ("toList", "()Ljava/util/List;", native_stream_to_list),
        ("map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", native_stream_map),
        ("mapToInt", "(Ljava/util/function/ToIntFunction;)Ljava/util/stream/IntStream;", native_stream_map_to_int),
        ("mapToLong", "(Ljava/util/function/ToLongFunction;)Ljava/util/stream/LongStream;", native_stream_map_to_long),
        ("mapToDouble", "(Ljava/util/function/ToDoubleFunction;)Ljava/util/stream/DoubleStream;", native_stream_map_to_double),
        ("filter", "(Ljava/util/function/Predicate;)Ljava/util/stream/Stream;", native_stream_filter),
        ("forEach", "(Ljava/util/function/Consumer;)V", native_stream_for_each),
        ("forEachOrdered", "(Ljava/util/function/Consumer;)V", native_stream_for_each),
        ("limit", "(J)Ljava/util/stream/Stream;", native_stream_limit),
        ("skip", "(J)Ljava/util/stream/Stream;", native_stream_skip),
        ("distinct", "()Ljava/util/stream/Stream;", native_stream_distinct),
        ("sorted", "()Ljava/util/stream/Stream;", native_stream_sorted),
        ("sorted", "(Ljava/util/Comparator;)Ljava/util/stream/Stream;", native_stream_sorted),
        ("findFirst", "()Ljava/util/Optional;", native_stream_find_first),
        ("findAny", "()Ljava/util/Optional;", native_stream_find_any),
        ("anyMatch", "(Ljava/util/function/Predicate;)Z", native_stream_any_match),
        ("allMatch", "(Ljava/util/function/Predicate;)Z", native_stream_all_match),
        ("noneMatch", "(Ljava/util/function/Predicate;)Z", native_stream_none_match),
        ("reduce", "(Ljava/lang/Object;Ljava/util/function/BinaryOperator;)Ljava/lang/Object;", native_stream_reduce),
        ("reduce", "(Ljava/util/function/BinaryOperator;)Ljava/util/Optional;", native_stream_reduce),
        ("reduce", "(Ljava/lang/Object;Ljava/util/function/BiFunction;Ljava/util/function/BinaryOperator;)Ljava/lang/Object;", native_stream_reduce),
        ("collect", "(Ljava/util/stream/Collector;)Ljava/lang/Object;", native_stream_collect),
        ("collect", "(Ljava/util/function/Supplier;Ljava/util/function/BiConsumer;Ljava/util/function/BiConsumer;)Ljava/lang/Object;", native_stream_collect_supplier),
        ("min", "(Ljava/util/Comparator;)Ljava/util/Optional;", native_stream_min_max),
        ("max", "(Ljava/util/Comparator;)Ljava/util/Optional;", native_stream_min_max),
        ("peek", "(Ljava/util/function/Consumer;)Ljava/util/stream/Stream;", native_stream_peek),
        ("iterator", "()Ljava/util/Iterator;", native_stream_iterator),
        ("sequential", "()Ljava/util/stream/Stream;", native_stream_identity),
        ("parallel", "()Ljava/util/stream/Stream;", native_stream_identity),
        ("unordered", "()Ljava/util/stream/Stream;", native_stream_identity),
        ("isParallel", "()Z", native_stream_false),
        ("close", "()V", |_vm, _a| Ok(Val::Int(0))),
        ("onClose", "(Ljava/lang/Runnable;)Ljava/util/stream/Stream;", native_stream_identity),
        ("flatMap", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", native_stream_identity),
    ] {
        vm.reg_method(s, m, k, ACC_PUBLIC | ACC_ABSTRACT, f);
    }
    for cls in ["Ljava/util/stream/IntStream;", "Ljava/util/stream/LongStream;", "Ljava/util/stream/DoubleStream;"] {
        vm.reg_method(cls, "count", "()J", ACC_PUBLIC | ACC_ABSTRACT, native_stream_count);
        vm.reg_method(cls, "toArray", if cls.contains("Int") { "()[I" } else if cls.contains("Long") { "()[J" } else { "()[D" }, ACC_PUBLIC | ACC_ABSTRACT, native_stream_to_array);
        vm.reg_method(cls, "map", "(Ljava/util/function/IntUnaryOperator;)Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_map);
        vm.reg_method(cls, "filter", "(Ljava/util/function/IntPredicate;)Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_filter);
        vm.reg_method(cls, "forEach", "(Ljava/util/function/IntConsumer;)V", ACC_PUBLIC | ACC_ABSTRACT, native_stream_for_each);
        vm.reg_method(cls, "limit", "(J)Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_limit);
        vm.reg_method(cls, "skip", "(J)Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_skip);
        vm.reg_method(cls, "distinct", "()Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_ABSTRACT, native_intstream_sorted);
        vm.reg_method(cls, "sorted", "()Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_ABSTRACT, native_intstream_sorted);
        vm.reg_method(cls, "sum", if cls.contains("Int") { "()I" } else if cls.contains("Long") { "()J" } else { "()D" }, ACC_PUBLIC | ACC_ABSTRACT, native_intstream_sum);
        vm.reg_method(cls, "average", "()Ljava/util/OptionalDouble;", ACC_PUBLIC | ACC_ABSTRACT, native_intstream_avg);
        vm.reg_method(cls, "min", "()Ljava/util/OptionalInt;", ACC_PUBLIC | ACC_ABSTRACT, native_intstream_minmax);
        vm.reg_method(cls, "max", "()Ljava/util/OptionalInt;", ACC_PUBLIC | ACC_ABSTRACT, native_intstream_minmax);
        vm.reg_method(cls, "boxed", "()Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_ABSTRACT, native_intstream_boxed);
        vm.reg_method(cls, "asDoubleStream", "()Ljava/util/stream/DoubleStream;", ACC_PUBLIC | ACC_ABSTRACT, native_intstream_as_double);
        vm.reg_method(cls, "asLongStream", "()Ljava/util/stream/LongStream;", ACC_PUBLIC | ACC_ABSTRACT, native_intstream_as_long);
        vm.reg_method(cls, "summaryStatistics", "()Ljava/util/IntSummaryStatistics;", ACC_PUBLIC | ACC_ABSTRACT, native_intstream_summary);
        vm.reg_method(cls, "iterator", "()Ljava/util/PrimitiveIterator$OfInt;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_iterator);
        vm.reg_method(cls, "spliterator", "()Ljava/util/Spliterator$OfInt;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_empty);
        vm.reg_method(cls, "sequential", "()Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_identity);
        vm.reg_method(cls, "parallel", "()Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_identity);
        vm.reg_method(cls, "unordered", "()Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_identity);
        vm.reg_method(cls, "isParallel", "()Z", ACC_PUBLIC | ACC_ABSTRACT, native_stream_false);
        vm.reg_method(cls, "close", "()V", ACC_PUBLIC | ACC_ABSTRACT, |_vm, _a| Ok(Val::Int(0)));
        vm.reg_method(cls, "onClose", "(Ljava/lang/Runnable;)Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_identity);
        vm.reg_method(cls, "findFirst", "()Ljava/util/OptionalInt;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_find_first);
        vm.reg_method(cls, "findAny", "()Ljava/util/OptionalInt;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_find_first);
        vm.reg_method(cls, "anyMatch", "(Ljava/util/function/IntPredicate;)Z", ACC_PUBLIC | ACC_ABSTRACT, native_stream_any_match);
        vm.reg_method(cls, "allMatch", "(Ljava/util/function/IntPredicate;)Z", ACC_PUBLIC | ACC_ABSTRACT, native_stream_all_match);
        vm.reg_method(cls, "noneMatch", "(Ljava/util/function/IntPredicate;)Z", ACC_PUBLIC | ACC_ABSTRACT, native_stream_none_match);
        vm.reg_method(cls, "mapToObj", "(Ljava/util/function/IntFunction;)Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_map);
        vm.reg_method(cls, "mapToLong", "(Ljava/util/function/IntToLongFunction;)Ljava/util/stream/LongStream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_map);
        vm.reg_method(cls, "mapToDouble", "(Ljava/util/function/IntToDoubleFunction;)Ljava/util/stream/DoubleStream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_map);
        vm.reg_method(cls, "reduce", "(IILjava/util/function/IntBinaryOperator;)I", ACC_PUBLIC | ACC_ABSTRACT, native_stream_reduce);
        vm.reg_method(cls, "reduce", "(Ljava/util/function/IntBinaryOperator;)Ljava/util/OptionalInt;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_reduce);
        vm.reg_method(cls, "collect", "(Ljava/util/function/Supplier;Ljava/util/function/ObjIntConsumer;Ljava/util/function/BiConsumer;)Ljava/lang/Object;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_collect_supplier);
        vm.reg_method(cls, "peek", "(Ljava/util/function/IntConsumer;)Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_ABSTRACT, native_stream_identity);
    }

    // IntStream / LongStream / DoubleStream static factories
    vm.reg_method("Ljava/util/stream/IntStream;", "range", "(II)Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_STATIC, native_intstream_range);
    vm.reg_method("Ljava/util/stream/IntStream;", "rangeClosed", "(II)Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_STATIC, native_intstream_range_closed);
    vm.reg_method("Ljava/util/stream/IntStream;", "of", "(I)Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_STATIC, native_intstream_of);
    vm.reg_method("Ljava/util/stream/IntStream;", "of", "([I)Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_STATIC, native_intstream_of);
    vm.reg_method("Ljava/util/stream/LongStream;", "range", "(JJ)Ljava/util/stream/LongStream;", ACC_PUBLIC | ACC_STATIC, native_intstream_range);
    vm.reg_method("Ljava/util/stream/LongStream;", "rangeClosed", "(JJ)Ljava/util/stream/LongStream;", ACC_PUBLIC | ACC_STATIC, native_intstream_range_closed);
    vm.reg_method("Ljava/util/stream/LongStream;", "of", "(J)Ljava/util/stream/LongStream;", ACC_PUBLIC | ACC_STATIC, native_intstream_of);
    vm.reg_method("Ljava/util/stream/LongStream;", "of", "([J)Ljava/util/stream/LongStream;", ACC_PUBLIC | ACC_STATIC, native_intstream_of);
    vm.reg_method("Ljava/util/stream/DoubleStream;", "of", "(D)Ljava/util/stream/DoubleStream;", ACC_PUBLIC | ACC_STATIC, native_intstream_of);
    vm.reg_method("Ljava/util/stream/DoubleStream;", "of", "([D)Ljava/util/stream/DoubleStream;", ACC_PUBLIC | ACC_STATIC, native_intstream_of);

    // Collectors
    vm.reg_class("Ljava/util/stream/Collectors;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/util/stream/Collector;", "kind", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/stream/Collector;", "sep", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/util/stream/Collector;", "kf", "Ljava/util/function/Function;");
    vm.reg_inst_field("Ljava/util/stream/Collector;", "vf", "Ljava/util/function/Function;");
    vm.reg_inst_field("Ljava/util/stream/Collector;", "supplier", "Ljava/util/function/Supplier;");
    vm.reg_inst_field("Ljava/util/stream/Collector;", "accumulator", "Ljava/util/function/BiConsumer;");
    vm.reg_inst_field("Ljava/util/stream/Collector;", "combiner", "Ljava/util/function/BinaryOperator;");
    vm.reg_inst_field("Ljava/util/stream/Collector;", "finisher", "Ljava/util/function/Function;");
    vm.reg_method("Ljava/util/stream/Collectors;", "toList", "()Ljava/util/stream/Collector;", ACC_PUBLIC | ACC_STATIC, native_collectors_to_list);
    vm.reg_method("Ljava/util/stream/Collectors;", "toUnmodifiableList", "()Ljava/util/stream/Collector;", ACC_PUBLIC | ACC_STATIC, native_collectors_to_list);
    vm.reg_method("Ljava/util/stream/Collectors;", "toSet", "()Ljava/util/stream/Collector;", ACC_PUBLIC | ACC_STATIC, native_collectors_to_set);
    vm.reg_method("Ljava/util/stream/Collectors;", "toUnmodifiableSet", "()Ljava/util/stream/Collector;", ACC_PUBLIC | ACC_STATIC, native_collectors_to_set);
    vm.reg_method("Ljava/util/stream/Collectors;", "joining", "()Ljava/util/stream/Collector;", ACC_PUBLIC | ACC_STATIC, native_collectors_joining);
    vm.reg_method("Ljava/util/stream/Collectors;", "joining", "(Ljava/lang/CharSequence;)Ljava/util/stream/Collector;", ACC_PUBLIC | ACC_STATIC, native_collectors_joining);
    vm.reg_method("Ljava/util/stream/Collectors;", "joining", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/util/stream/Collector;", ACC_PUBLIC | ACC_STATIC, native_collectors_joining);
    vm.reg_method("Ljava/util/stream/Collectors;", "toMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/stream/Collector;", ACC_PUBLIC | ACC_STATIC, native_collectors_to_map);
    vm.reg_method("Ljava/util/stream/Collectors;", "toMap", "(Ljava/util/function/Function;Ljava/util/function/Function;Ljava/util/function/BinaryOperator;)Ljava/util/stream/Collector;", ACC_PUBLIC | ACC_STATIC, native_collectors_to_map);
    vm.reg_method("Ljava/util/stream/Collector;", "of", "(Ljava/util/function/Supplier;Ljava/util/function/BiConsumer;Ljava/util/function/BinaryOperator;Ljava/util/function/Function;[Ljava/util/stream/Collector$Characteristics;)Ljava/util/stream/Collector;", ACC_PUBLIC | ACC_STATIC, native_collector_of);
    vm.reg_method("Ljava/util/stream/Collector;", "supplier", "()Ljava/util/function/Supplier;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "supplier").unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/util/stream/Collector;", "accumulator", "()Ljava/util/function/BiConsumer;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "accumulator").unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/util/stream/Collector;", "combiner", "()Ljava/util/function/BinaryOperator;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "combiner").unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/util/stream/Collector;", "finisher", "()Ljava/util/function/Function;", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "finisher").unwrap_or(Val::Ref(0))));
    vm.reg_method("Ljava/util/stream/Collector;", "characteristics", "()Ljava/util/Set;", ACC_PUBLIC, |vm, _a| { let s = vm.alloc_obj("Ljava/util/HashSet;")?; vm.invoke_virtual(s, "<init>()V", &[])?; Ok(Val::Ref(s)) });

    // StreamSupport
    vm.reg_class("Ljava/util/stream/StreamSupport;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/util/stream/StreamSupport;", "stream", "(Ljava/util/Spliterator;Z)Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_STATIC, native_streamsupport_stream);

    // Summary statistics / primitive optionals
    for (cls, sumt, mint) in [("Ljava/util/IntSummaryStatistics;", "J", "I"), ("Ljava/util/LongSummaryStatistics;", "J", "J"), ("Ljava/util/DoubleSummaryStatistics;", "D", "D")] {
        vm.reg_class(cls, Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
        vm.reg_inst_field(cls, "count", "J");
        vm.reg_inst_field(cls, "sum", sumt);
        vm.reg_inst_field(cls, "min", mint);
        vm.reg_inst_field(cls, "max", mint);
        for (m, t) in [("getCount", "()J"), ("getSum", if sumt == "J" { "()J" } else { "()D" }), ("getMin", if mint == "I" { "()I" } else if mint == "J" { "()J" } else { "()D" }), ("getMax", if mint == "I" { "()I" } else if mint == "J" { "()J" } else { "()D" }), ("getAverage", "()D")] {
            vm.reg_method(cls, m, t, ACC_PUBLIC, |vm, a| {
                let f = match vm.call_names.last().map(|s| s.as_str()).unwrap_or("") {
                    n if n.contains(".getCount") => "count", n if n.contains(".getSum") => "sum", n if n.contains(".getMin") => "min", n if n.contains(".getMax") => "max", _ => "count" };
                Ok(vm.get_instance_field(a[0].as_ref(), f).unwrap_or(Val::Long(0)))
            });
        }
    }
    for (cls, t) in [("Ljava/util/OptionalInt;", "()I"), ("Ljava/util/OptionalLong;", "()J"), ("Ljava/util/OptionalDouble;", "()D")] {
        vm.reg_inst_field(cls, "value", if cls.contains("Int") { "I" } else if cls.contains("Long") { "J" } else { "D" });
        vm.reg_inst_field(cls, "present", "I");
        vm.reg_method(cls, "isPresent", "()Z", ACC_PUBLIC, native_optional_int_present);
        vm.reg_method(cls, "isEmpty", "()Z", ACC_PUBLIC, |vm, a| { let p = native_optional_int_present(vm, a)?.as_int(); Ok(Val::Int(if p == 0 { 1 } else { 0 })) });
        vm.reg_method(cls, "getAsInt", t, ACC_PUBLIC, native_optional_int_get);
        vm.reg_method(cls, "getAsLong", t, ACC_PUBLIC, native_optional_int_get);
        vm.reg_method(cls, "getAsDouble", t, ACC_PUBLIC, native_optional_int_get);
        vm.reg_method(cls, "orElse", if cls.contains("Int") { "(I)I" } else if cls.contains("Long") { "(J)J" } else { "(D)D" }, ACC_PUBLIC, native_optional_int_or_else);
        vm.reg_method(cls, "orElseGet", "(Ljava/util/function/IntSupplier;)I", ACC_PUBLIC, |vm, a| { let p = native_optional_int_present(vm, a)?.as_int(); if p != 0 { native_optional_int_get(vm, a) } else { vm.invoke_virtual(a[1].as_ref(), "getAsInt()I", &[]) } });
    }
    vm.reg_method("Ljava/util/stream/IntStream;", "empty", "()Ljava/util/stream/IntStream;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let st = int_stream_new(vm, &[])?; Ok(Val::Ref(st)) });
    vm.reg_method("Ljava/util/stream/Stream;", "empty", "()Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let st = stream_new(vm, &[])?; Ok(Val::Ref(st)) });
    vm.reg_method("Ljava/util/stream/Stream;", "of", "(Ljava/lang/Object;)Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_STATIC, |vm, a| { let st = stream_new(vm, &[a[0]])?; Ok(Val::Ref(st)) });
    vm.reg_method("Ljava/util/stream/Stream;", "of", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", ACC_PUBLIC | ACC_STATIC, native_array_stream);
}
