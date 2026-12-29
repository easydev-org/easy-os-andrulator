//! `java.net` / `javax.net.ssl` builtins backed by the host's `NetHost`.
//!
//! The OkHttp stack bundled in real APKs uses `java.net.Socket`,
//! `InetSocketAddress`, `Proxy`, `javax.net.SocketFactory` and the
//! `javax.net.ssl` classes (`SSLContext`, `SSLSocketFactory`, `SSLSocket`,
//! `SSLSession`, `SSLParameters`, `TrustManagerFactory`, `X509TrustManager`).
//! Sockets here are thin wrappers around host handles: the guest stores the
//! handle in the `fd` field and calls `Host::net_*` for the actual I/O.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::java::{ACC_ABSTRACT, ACC_FINAL, ACC_INTERFACE, ACC_PUBLIC, ACC_STATIC};
use crate::vm::{ObjData, Val, Vm, VmError};

fn net_abstract(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Err(VmError::Fatal(String::from("abstract/native method called"))) }
fn noop(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn false_v(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn true_v(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(1)) }
fn null_v(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Ref(0)) }
fn zero_i(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn minus_one(_vm: &mut Vm, _a: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(-1)) }

fn str_arg(vm: &Vm, args: &[Val], i: usize) -> String {
    vm.str_of(args.get(i).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default()
}

fn ref_arg(args: &[Val], i: usize) -> u32 {
    args.get(i).map(|v| v.as_ref()).unwrap_or(0)
}

fn int_arg(args: &[Val], i: usize) -> i32 {
    args.get(i).map(|v| v.as_int()).unwrap_or(0)
}

/// Read an integer argument, unboxing boxed primitives (Integer/Long/Short/Byte).
/// Reflection passes arguments as boxed objects (e.g. Constructor.newInstance
/// for InetSocketAddress(InetAddress, Integer)).
fn int_arg_unboxed(vm: &Vm, args: &[Val], i: usize) -> i32 {
    match args.get(i) {
        Some(Val::Ref(r)) if *r != 0 => {
            match vm.obj(*r) {
                Ok(o) if o.class.starts_with("Ljava/lang/Integer;") || o.class.starts_with("Ljava/lang/Short;") || o.class.starts_with("Ljava/lang/Byte;") => {
                    vm.get_instance_field(*r, "value").map(|v| v.as_int()).unwrap_or(0)
                }
                Ok(o) if o.class.starts_with("Ljava/lang/Long;") => vm.get_instance_field(*r, "value").map(|v| v.as_long() as i32).unwrap_or(0),
                _ => *r as i32,
            }
        }
        Some(v) => v.as_int(),
        None => 0,
    }
}

fn alloc_byte_array(vm: &mut Vm, bytes: &[u8]) -> Result<u32, VmError> {
    let arr = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, b) in bytes.iter().enumerate() { a[i] = Val::Int(*b as i8 as i32); }
    }
    Ok(arr)
}

fn read_byte_array(vm: &Vm, arr: u32) -> Vec<u8> {
    match vm.obj(arr) {
        Ok(o) => match &o.data {
            ObjData::Array(a) => a.iter().map(|v| v.as_int() as u8).collect(),
            _ => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

fn alloc_string_array(vm: &mut Vm, items: &[String]) -> Result<u32, VmError> {
    let arr = vm.alloc_array("[Ljava/lang/String;", items.len(), Val::Ref(0))?;
    for (i, s) in items.iter().enumerate() {
        let sr = vm.alloc_string(s);
        if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(sr); }
    }
    Ok(arr)
}

fn ip_string(bytes: &[u8]) -> String {
    if bytes.len() == 4 {
        format!("{}.{}.{}.{}", bytes[0], bytes[1], bytes[2], bytes[3])
    } else if bytes.len() == 16 {
        let mut parts: Vec<String> = Vec::new();
        for i in (0..16).step_by(2) {
            parts.push(format!("{:x}", ((bytes[i] as u16) << 8) | bytes[i + 1] as u16));
        }
        parts.join(":")
    } else {
        String::new()
    }
}

fn parse_ipv4(s: &str) -> Option<Vec<u8>> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 { return None; }
    let mut out = Vec::with_capacity(4);
    for p in parts { out.push(p.parse::<u8>().ok()?); }
    Some(out)
}

// ---------------------------------------------------------------------------
// java.net.InetAddress
// ---------------------------------------------------------------------------

fn inet_make(vm: &mut Vm, host: String, bytes: Vec<u8>) -> Result<u32, VmError> {
    let r = vm.alloc_obj("Ljava/net/InetAddress;")?;
    let hs = vm.alloc_string(&host);
    vm.set_instance_field(r, "hostName", Val::Ref(hs))?;
    let ba = alloc_byte_array(vm, &bytes)?;
    vm.set_instance_field(r, "address", Val::Ref(ba))?;
    Ok(r)
}

fn inet_addr_bytes(vm: &Vm, r: u32) -> Vec<u8> {
    match vm.get_instance_field(r, "address") { Ok(Val::Ref(a)) if a != 0 => read_byte_array(vm, a), _ => Vec::new() }
}

fn inet_addr_host(vm: &Vm, r: u32) -> String {
    match vm.get_instance_field(r, "hostName") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() }
}

fn inet_get_by_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let host = str_arg(vm, args, 0);
    if host.is_empty() {
        let r = inet_make(vm, String::from("localhost"), alloc::vec![127, 0, 0, 1])?;
        return Ok(Val::Ref(r));
    }
    if let Some(ip) = parse_ipv4(&host) {
        let r = inet_make(vm, host, ip)?;
        return Ok(Val::Ref(r));
    }
    let addrs = vm.host.net_resolve(&host);
    if let Some(first) = addrs.first() {
        let r = inet_make(vm, host, first.clone())?;
        return Ok(Val::Ref(r));
    }
    Err(vm.make_exception("Ljava/net/UnknownHostException;", &host))
}

fn inet_get_all_by_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let host = str_arg(vm, args, 0);
    let mut ips: Vec<Vec<u8>> = Vec::new();
    if let Some(ip) = parse_ipv4(&host) { ips.push(ip); }
    else { ips = vm.host.net_resolve(&host); }
    if ips.is_empty() { return Err(vm.make_exception("Ljava/net/UnknownHostException;", &host)); }
    let arr = vm.alloc_array("[Ljava/net/InetAddress;", ips.len(), Val::Ref(0))?;
    for (i, ip) in ips.iter().enumerate() {
        let r = inet_make(vm, host.clone(), ip.clone())?;
        if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(r); }
    }
    Ok(Val::Ref(arr))
}

fn inet_get_by_address(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = ref_arg(args, 0);
    let bytes = read_byte_array(vm, arr);
    let r = inet_make(vm, ip_string(&bytes), bytes)?;
    Ok(Val::Ref(r))
}

fn inet_get_by_address2(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let host = str_arg(vm, args, 0);
    let bytes = read_byte_array(vm, ref_arg(args, 1));
    let r = inet_make(vm, if host.is_empty() { ip_string(&bytes) } else { host }, bytes)?;
    Ok(Val::Ref(r))
}

fn inet_get_local_host(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let r = inet_make(vm, String::from("localhost"), alloc::vec![127, 0, 0, 1])?;
    Ok(Val::Ref(r))
}

fn inet_get_host_address(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bytes = inet_addr_bytes(vm, ref_arg(args, 0));
    let s = ip_string(&bytes);
    let r = vm.alloc_string(&s);
    Ok(Val::Ref(r))
}

fn inet_get_host_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let host = inet_addr_host(vm, ref_arg(args, 0));
    let r = vm.alloc_string(&host);
    Ok(Val::Ref(r))
}

fn inet_get_address(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let bytes = inet_addr_bytes(vm, ref_arg(args, 0));
    let a = alloc_byte_array(vm, &bytes)?;
    Ok(Val::Ref(a))
}

fn inet_is_loopback(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let b = inet_addr_bytes(vm, ref_arg(args, 0));
    let v = if b.len() == 4 { b[0] == 127 } else if b.len() == 16 { b.iter().take(15).all(|x| *x == 0) && b[15] == 1 } else { false };
    Ok(Val::Int(if v { 1 } else { 0 }))
}

fn inet_is_any_local(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let b = inet_addr_bytes(vm, ref_arg(args, 0));
    Ok(Val::Int(if !b.is_empty() && b.iter().all(|x| *x == 0) { 1 } else { 0 }))
}

fn inet_is_link_local(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let b = inet_addr_bytes(vm, ref_arg(args, 0));
    let v = if b.len() == 4 { b[0] == 169 && b[1] == 254 } else { false };
    Ok(Val::Int(if v { 1 } else { 0 }))
}

fn inet_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = ref_arg(args, 0);
    let b = ref_arg(args, 1);
    if b == 0 { return Ok(Val::Int(0)); }
    let ba = inet_addr_bytes(vm, a);
    let bb = inet_addr_bytes(vm, b);
    Ok(Val::Int(if !ba.is_empty() && ba == bb { 1 } else { 0 }))
}

fn inet_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let b = inet_addr_bytes(vm, ref_arg(args, 0));
    let mut h: i32 = 0;
    for x in b { h = h.wrapping_mul(31).wrapping_add(x as i8 as i32); }
    Ok(Val::Int(h))
}

fn inet_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let host = inet_addr_host(vm, r);
    let bytes = inet_addr_bytes(vm, r);
    let s = format!("{}/{}", host, ip_string(&bytes));
    let sr = vm.alloc_string(&s);
    Ok(Val::Ref(sr))
}

// ---------------------------------------------------------------------------
// java.net.InetSocketAddress
// ---------------------------------------------------------------------------

fn isa_make(vm: &mut Vm, host: String, port: i32, addr: u32, resolved: bool) -> Result<u32, VmError> {
    let r = vm.alloc_obj("Ljava/net/InetSocketAddress;")?;
    let hs = vm.alloc_string(&host);
    vm.set_instance_field(r, "hostName", Val::Ref(hs))?;
    vm.set_instance_field(r, "port", Val::Int(port))?;
    vm.set_instance_field(r, "address", Val::Ref(addr))?;
    vm.set_instance_field(r, "resolved", Val::Int(if resolved { 1 } else { 0 }))?;
    Ok(r)
}

fn isa_init_str(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let host = str_arg(vm, args, 1);
    let port = int_arg_unboxed(vm, args, 2);
    let mut addr = 0u32;
    let mut resolved = false;
    if let Some(ip) = parse_ipv4(&host) {
        addr = inet_make(vm, host.clone(), ip)?;
        resolved = true;
    } else {
        let addrs = vm.host.net_resolve(&host);
        if let Some(ip) = addrs.first() {
            addr = inet_make(vm, host.clone(), ip.clone())?;
            resolved = true;
        }
    }
    let hs = vm.alloc_string(&host);
    vm.set_instance_field(recv, "hostName", Val::Ref(hs))?;
    vm.set_instance_field(recv, "port", Val::Int(port))?;
    vm.set_instance_field(recv, "address", Val::Ref(addr))?;
    vm.set_instance_field(recv, "resolved", Val::Int(if resolved { 1 } else { 0 }))?;
    Ok(Val::Int(0))
}

fn isa_init_addr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let addr = ref_arg(args, 1);
    let port = int_arg_unboxed(vm, args, 2);
    let host = if addr != 0 { inet_addr_host(vm, addr) } else { String::new() };
    let hs = vm.alloc_string(&host);
    vm.set_instance_field(recv, "hostName", Val::Ref(hs))?;
    vm.set_instance_field(recv, "port", Val::Int(port))?;
    vm.set_instance_field(recv, "address", Val::Ref(addr))?;
    vm.set_instance_field(recv, "resolved", Val::Int(if addr != 0 { 1 } else { 0 }))?;
    Ok(Val::Int(0))
}

fn isa_init_port(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let port = int_arg(args, 1);
    let addr = inet_make(vm, String::from("0.0.0.0"), alloc::vec![0, 0, 0, 0])?;
    let hs = vm.alloc_string("0.0.0.0");
    vm.set_instance_field(recv, "hostName", Val::Ref(hs))?;
    vm.set_instance_field(recv, "port", Val::Int(port))?;
    vm.set_instance_field(recv, "address", Val::Ref(addr))?;
    vm.set_instance_field(recv, "resolved", Val::Int(1))?;
    Ok(Val::Int(0))
}

fn isa_create_unresolved(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let host = str_arg(vm, args, 0);
    let port = int_arg(args, 1);
    let r = isa_make(vm, host, port, 0, false)?;
    Ok(Val::Ref(r))
}

fn isa_get_port(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "port") { Ok(Val::Int(p)) => Ok(Val::Int(p)), _ => Ok(Val::Int(0)) }
}

fn isa_get_address(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "address") { Ok(Val::Ref(a)) => Ok(Val::Ref(a)), _ => Ok(Val::Ref(0)) }
}

fn isa_get_host_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let host = match vm.get_instance_field(r, "hostName") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let hs = vm.alloc_string(&host);
    Ok(Val::Ref(hs))
}

fn isa_get_host_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let host = match vm.get_instance_field(r, "hostName") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let s = if host.is_empty() { String::from("0.0.0.0") } else { host };
    let hs = vm.alloc_string(&s);
    Ok(Val::Ref(hs))
}

fn isa_is_unresolved(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let resolved = match vm.get_instance_field(ref_arg(args, 0), "resolved") { Ok(Val::Int(v)) => v != 0, _ => false };
    Ok(Val::Int(if resolved { 0 } else { 1 }))
}

fn isa_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let host = match vm.get_instance_field(r, "hostName") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let port = match vm.get_instance_field(r, "port") { Ok(Val::Int(p)) => p, _ => 0 };
    let s = format!("{}:{}", host, port);
    let sr = vm.alloc_string(&s);
    Ok(Val::Ref(sr))
}

// ---------------------------------------------------------------------------
// java.net.Proxy / Proxy$Type
// ---------------------------------------------------------------------------

fn proxy_type_values(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[Ljava/net/Proxy$Type;", 3, Val::Ref(0))?;
    for (i, n) in ["DIRECT", "HTTP", "SOCKS"].iter().enumerate() {
        let v = vm.get_static_field("Ljava/net/Proxy$Type;", n).unwrap_or(Val::Ref(0));
        if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = v; }
    }
    Ok(Val::Ref(arr))
}

fn proxy_type_value_of(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let n = str_arg(vm, args, 0);
    let v = vm.get_static_field("Ljava/net/Proxy$Type;", &n).unwrap_or(Val::Ref(0));
    Ok(v)
}

fn proxy_type_ordinal(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let n = match vm.get_instance_field(r, "name") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let o = match n.as_str() { "DIRECT" => 0, "HTTP" => 1, "SOCKS" => 2, _ => -1 };
    Ok(Val::Int(o))
}

fn proxy_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let ty = ref_arg(args, 1);
    let addr = ref_arg(args, 2);
    vm.set_instance_field(recv, "type", Val::Ref(ty))?;
    vm.set_instance_field(recv, "address", Val::Ref(addr))?;
    Ok(Val::Int(0))
}

fn proxy_type(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "type") { Ok(Val::Ref(t)) => Ok(Val::Ref(t)), _ => Ok(Val::Ref(0)) }
}

fn proxy_address(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "address") { Ok(Val::Ref(a)) => Ok(Val::Ref(a)), _ => Ok(Val::Ref(0)) }
}

fn proxy_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let ty = match vm.get_instance_field(r, "type") { Ok(Val::Ref(t)) if t != 0 => vm.str_of(t).map(String::from).unwrap_or_default(), _ => String::from("DIRECT") };
    let s = format!("HTTP @ {}", ty);
    let sr = vm.alloc_string(&s);
    Ok(Val::Ref(sr))
}

fn proxy_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let a = match vm.get_instance_field(r, "address") { Ok(Val::Ref(x)) => x, _ => 0 };
    Ok(Val::Int(a as i32))
}

// ---------------------------------------------------------------------------
// java.net.Socket (host-backed)
// ---------------------------------------------------------------------------

fn socket_fd(vm: &Vm, r: u32) -> i64 {
    match vm.get_instance_field(r, "fd") { Ok(Val::Long(h)) => h, _ => 0 }
}

fn socket_init_empty(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    vm.set_instance_field(recv, "fd", Val::Long(0))?;
    vm.set_instance_field(recv, "closed", Val::Int(0))?;
    vm.set_instance_field(recv, "timeout", Val::Int(0))?;
    Ok(Val::Int(0))
}

fn socket_init_proxy(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let proxy = ref_arg(args, 1);
    vm.set_instance_field(recv, "fd", Val::Long(0))?;
    vm.set_instance_field(recv, "closed", Val::Int(0))?;
    vm.set_instance_field(recv, "timeout", Val::Int(0))?;
    vm.set_instance_field(recv, "proxy", Val::Ref(proxy))?;
    Ok(Val::Int(0))
}

fn socket_do_connect(vm: &mut Vm, r: u32, host: String, port: i32, timeout: i32) -> Result<(), VmError> {
    if host.is_empty() { return Err(vm.make_exception("Ljava/net/UnknownHostException;", "empty host")); }
    let h = vm.host.net_connect(&host, port, timeout);
    if h > 0 {
        vm.set_instance_field(r, "fd", Val::Long(h))?;
        vm.set_instance_field(r, "closed", Val::Int(0))?;
        let hs = vm.alloc_string(&host);
        vm.set_instance_field(r, "host", Val::Ref(hs))?;
        vm.set_instance_field(r, "port", Val::Int(port))?;
        Ok(())
    } else if h == -3 {
        Err(vm.make_exception("Ljava/net/UnknownHostException;", &host))
    } else if h == -2 {
        Err(vm.make_exception("Ljava/net/SocketTimeoutException;", "connect timed out"))
    } else {
        Err(vm.make_exception("Ljava/net/ConnectException;", &format!("Failed to connect to {}:{}", host, port)))
    }
}

fn socket_init_host_port(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    socket_init_empty(vm, args)?;
    let host = str_arg(vm, args, 1);
    let port = int_arg(args, 2);
    socket_do_connect(vm, recv, host, port, 0)?;
    Ok(Val::Int(0))
}

fn socket_connect(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let sa = ref_arg(args, 1);
    let timeout = int_arg(args, 2);
    if sa == 0 { return Err(vm.make_exception("Ljava/lang/IllegalArgumentException;", "null SocketAddress")); }
    let host = match vm.get_instance_field(sa, "hostName") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let port = match vm.get_instance_field(sa, "port") { Ok(Val::Int(p)) => p, _ => 0 };
    socket_do_connect(vm, recv, host, port, timeout)?;
    Ok(Val::Int(0))
}

fn socket_close(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let fd = socket_fd(vm, recv);
    if fd > 0 { vm.host.net_close(fd); }
    vm.set_instance_field(recv, "fd", Val::Long(0))?;
    vm.set_instance_field(recv, "closed", Val::Int(1))?;
    Ok(Val::Int(0))
}

fn socket_set_so_timeout(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    vm.set_instance_field(recv, "timeout", Val::Int(int_arg(args, 1)))?;
    Ok(Val::Int(0))
}

fn socket_get_so_timeout(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "timeout") { Ok(Val::Int(t)) => Ok(Val::Int(t)), _ => Ok(Val::Int(0)) }
}

fn socket_is_closed(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "closed") { Ok(Val::Int(c)) => Ok(Val::Int(if c != 0 { 1 } else { 0 })), _ => Ok(Val::Int(0)) }
}

fn socket_get_input_stream(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let existing = match vm.get_instance_field(recv, "input") { Ok(Val::Ref(x)) if x != 0 => x, _ => 0 };
    if existing != 0 { return Ok(Val::Ref(existing)); }
    let s = vm.alloc_obj("Ljava/net/SocketInputStream;")?;
    vm.set_instance_field(s, "socket", Val::Ref(recv))?;
    vm.set_instance_field(recv, "input", Val::Ref(s))?;
    Ok(Val::Ref(s))
}

fn socket_get_output_stream(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let existing = match vm.get_instance_field(recv, "output") { Ok(Val::Ref(x)) if x != 0 => x, _ => 0 };
    if existing != 0 { return Ok(Val::Ref(existing)); }
    let s = vm.alloc_obj("Ljava/net/SocketOutputStream;")?;
    vm.set_instance_field(s, "socket", Val::Ref(recv))?;
    vm.set_instance_field(recv, "output", Val::Ref(s))?;
    Ok(Val::Ref(s))
}

fn socket_shutdown_output(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    vm.set_instance_field(recv, "outputShutdown", Val::Int(1))?;
    Ok(Val::Int(0))
}

fn socket_shutdown_input(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    vm.set_instance_field(recv, "inputShutdown", Val::Int(1))?;
    Ok(Val::Int(0))
}

fn socket_is_output_shutdown(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "outputShutdown") { Ok(Val::Int(v)) => Ok(Val::Int(if v != 0 { 1 } else { 0 })), _ => Ok(Val::Int(0)) }
}

fn socket_is_input_shutdown(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "inputShutdown") { Ok(Val::Int(v)) => Ok(Val::Int(if v != 0 { 1 } else { 0 })), _ => Ok(Val::Int(0)) }
}

fn socket_get_inet_address(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let host = match vm.get_instance_field(recv, "host") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    if host.is_empty() { return Ok(Val::Ref(0)); }
    let mut addr = 0u32;
    if let Some(ip) = parse_ipv4(&host) { addr = inet_make(vm, host.clone(), ip)?; }
    else if let Some(ip) = vm.host.net_resolve(&host).into_iter().next() { addr = inet_make(vm, host.clone(), ip)?; }
    Ok(Val::Ref(addr))
}

fn socket_get_port(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "port") { Ok(Val::Int(p)) => Ok(Val::Int(p)), _ => Ok(Val::Int(0)) }
}

fn socket_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let host = match vm.get_instance_field(r, "host") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let port = match vm.get_instance_field(r, "port") { Ok(Val::Int(p)) => p, _ => 0 };
    let s = format!("Socket[addr={},port={}]", host, port);
    let sr = vm.alloc_string(&s);
    Ok(Val::Ref(sr))
}

// SocketInputStream (extends java.io.InputStream)
fn socket_in_read_byte(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = ref_arg(args, 0);
    let sock = match vm.get_instance_field(s, "socket") { Ok(Val::Ref(x)) => x, _ => 0 };
    let fd = socket_fd(vm, sock);
    if fd <= 0 { return Ok(Val::Int(-1)); }
    let mut buf = [0u8; 1];
    let n = vm.host.net_read(fd, &mut buf);
    if n <= 0 { Ok(Val::Int(-1)) } else { Ok(Val::Int(buf[0] as i32)) }
}

fn socket_in_read_arr_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = ref_arg(args, 0);
    let sock = match vm.get_instance_field(s, "socket") { Ok(Val::Ref(x)) => x, _ => 0 };
    let fd = socket_fd(vm, sock);
    if fd <= 0 { return Ok(Val::Int(-1)); }
    let arr = ref_arg(args, 1);
    let off = int_arg(args, 2).max(0) as usize;
    let len = int_arg(args, 3).max(0) as usize;
    if len == 0 { return Ok(Val::Int(0)); }
    let mut buf = alloc::vec![0u8; len];
    let n = vm.host.net_read(fd, &mut buf);
    if n < 0 { return Err(vm.make_exception("Ljava/io/IOException;", "socket read failed")); }
    if n == 0 { return Ok(Val::Int(-1)); }
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for i in 0..n as usize {
            if off + i < a.len() { a[off + i] = Val::Int(buf[i] as i8 as i32); }
        }
    }
    Ok(Val::Int(n))
}

fn socket_in_read_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = ref_arg(args, 1);
    let len = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
    socket_in_read_arr_range(vm, &[args[0], Val::Ref(arr), Val::Int(0), Val::Int(len)])
}

fn socket_in_available(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn socket_in_close(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = ref_arg(args, 0);
    let sock = match vm.get_instance_field(s, "socket") { Ok(Val::Ref(x)) => x, _ => 0 };
    if sock != 0 { socket_close(vm, &[Val::Ref(sock)])?; }
    Ok(Val::Int(0))
}

// SocketOutputStream (extends java.io.OutputStream)
fn socket_out_write_byte(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = ref_arg(args, 0);
    let sock = match vm.get_instance_field(s, "socket") { Ok(Val::Ref(x)) => x, _ => 0 };
    let fd = socket_fd(vm, sock);
    if fd <= 0 { return Err(vm.make_exception("Ljava/io/IOException;", "socket closed")); }
    let b = [int_arg(args, 1) as u8];
    let n = vm.host.net_write(fd, &b);
    if n < 0 { return Err(vm.make_exception("Ljava/io/IOException;", "socket write failed")); }
    Ok(Val::Int(0))
}

fn socket_out_write_range(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = ref_arg(args, 0);
    let sock = match vm.get_instance_field(s, "socket") { Ok(Val::Ref(x)) => x, _ => 0 };
    let fd = socket_fd(vm, sock);
    if fd <= 0 { return Err(vm.make_exception("Ljava/io/IOException;", "socket closed")); }
    let arr = ref_arg(args, 1);
    let off = int_arg(args, 2).max(0) as usize;
    let len = int_arg(args, 3).max(0) as usize;
    let data = read_byte_array(vm, arr);
    let end = (off + len).min(data.len());
    if off > data.len() { return Ok(Val::Int(0)); }
    let slice = &data[off..end];
    let mut written = 0usize;
    while written < slice.len() {
        let n = vm.host.net_write(fd, &slice[written..]);
        if n <= 0 { return Err(vm.make_exception("Ljava/io/IOException;", "socket write failed")); }
        written += n as usize;
    }
    Ok(Val::Int(0))
}

fn socket_out_write_arr(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = ref_arg(args, 1);
    let len = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.len() as i32, _ => 0 };
    socket_out_write_range(vm, &[args[0], Val::Ref(arr), Val::Int(0), Val::Int(len)])
}

fn socket_out_flush(_vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> { Ok(Val::Int(0)) }
fn socket_out_close(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = ref_arg(args, 0);
    let sock = match vm.get_instance_field(s, "socket") { Ok(Val::Ref(x)) => x, _ => 0 };
    if sock != 0 { socket_close(vm, &[Val::Ref(sock)])?; }
    Ok(Val::Int(0))
}

// ---------------------------------------------------------------------------
// javax.net.SocketFactory
// ---------------------------------------------------------------------------

fn socket_factory_get_default(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljavax/net/SocketFactory;")?;
    Ok(Val::Ref(o))
}

fn socket_factory_create_socket(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/net/Socket;")?;
    vm.set_instance_field(o, "fd", Val::Long(0))?;
    vm.set_instance_field(o, "closed", Val::Int(0))?;
    vm.set_instance_field(o, "timeout", Val::Int(0))?;
    Ok(Val::Ref(o))
}

fn socket_factory_create_socket_inet(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let addr = ref_arg(args, 1);
    let port = int_arg(args, 2);
    let host = inet_host_string(vm, addr);
    let o = vm.alloc_obj("Ljava/net/Socket;")?;
    vm.set_instance_field(o, "fd", Val::Long(0))?;
    vm.set_instance_field(o, "closed", Val::Int(0))?;
    vm.set_instance_field(o, "timeout", Val::Int(0))?;
    socket_do_connect(vm, o, host, port, 0)?;
    Ok(Val::Ref(o))
}
/// SSLSocketFactory.createSocket() (unconnected): AdvancedSslSocketFactory
/// binds/connects it later and casts the result to SSLSocket.
fn ssl_socket_factory_create_socket_empty(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let s = vm.alloc_obj("Ljavax/net/ssl/SSLSocket;")?;
    vm.set_instance_field(s, "fd", Val::Long(0))?;
    vm.set_instance_field(s, "closed", Val::Int(0))?;
    vm.set_instance_field(s, "timeout", Val::Int(0))?;
    vm.set_instance_field(s, "handshakeDone", Val::Int(0))?;
    Ok(Val::Ref(s))
}
fn inet_host_string(vm: &Vm, r: u32) -> String {
    if r == 0 { return String::new(); }
    match vm.get_instance_field(r, "hostName") {
        Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(),
        _ => String::new(),
    }
}
/// SSLSocketFactory.createSocket(InetAddress, int) -> a real SSLSocket
/// (AdvancedSslSocketFactory casts the result to SSLSocket for protocol setup).
fn ssl_socket_factory_create_socket_inet(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let addr = ref_arg(args, 1);
    let port = int_arg(args, 2);
    let host = inet_host_string(vm, addr);
    let s = vm.alloc_obj("Ljavax/net/ssl/SSLSocket;")?;
    let h = vm.host.net_connect(&host, port, 0);
    if h <= 0 { return Err(vm.make_exception("Ljava/net/ConnectException;", &format!("Failed to connect to {}:{}", host, port))); }
    vm.set_instance_field(s, "fd", Val::Long(h))?;
    vm.set_instance_field(s, "closed", Val::Int(0))?;
    vm.set_instance_field(s, "timeout", Val::Int(0))?;
    let hs = vm.alloc_string(&host);
    vm.set_instance_field(s, "host", Val::Ref(hs))?;
    vm.set_instance_field(s, "port", Val::Int(port))?;
    vm.set_instance_field(s, "handshakeDone", Val::Int(0))?;
    Ok(Val::Ref(s))
}
/// SSLSocketFactory.createSocket(String, int, InetAddress, int) / (InetAddress, int, InetAddress, int)
fn ssl_socket_factory_create_socket_host(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let host = str_arg(vm, args, 1);
    let port = int_arg(args, 2);
    let s = vm.alloc_obj("Ljavax/net/ssl/SSLSocket;")?;
    let h = vm.host.net_connect(&host, port, 0);
    if h <= 0 { return Err(vm.make_exception("Ljava/net/ConnectException;", &format!("Failed to connect to {}:{}", host, port))); }
    vm.set_instance_field(s, "fd", Val::Long(h))?;
    vm.set_instance_field(s, "closed", Val::Int(0))?;
    vm.set_instance_field(s, "timeout", Val::Int(0))?;
    let hs = vm.alloc_string(&host);
    vm.set_instance_field(s, "host", Val::Ref(hs))?;
    vm.set_instance_field(s, "port", Val::Int(port))?;
    vm.set_instance_field(s, "handshakeDone", Val::Int(0))?;
    Ok(Val::Ref(s))
}
fn socket_factory_create_socket_host(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let o = socket_factory_create_socket(vm, &[])?;
    let r = o.as_ref();
    let host = str_arg(vm, args, 1);
    let port = int_arg(args, 2);
    socket_do_connect(vm, r, host, port, 0)?;
    Ok(o)
}

// ---------------------------------------------------------------------------
// javax.net.ssl.*
// ---------------------------------------------------------------------------

fn ssl_context_get_instance(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljavax/net/ssl/SSLContext;")?;
    Ok(Val::Ref(o))
}

fn ssl_context_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    // Keep the trust managers (and thus the default X509TrustManager) if any.
    if let Some(tm) = args.get(2) {
        let _ = vm.set_instance_field(recv, "trustManagers", *tm);
    }
    Ok(Val::Int(0))
}

fn ssl_context_get_supported_params(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let p = vm.alloc_obj("Ljavax/net/ssl/SSLParameters;")?;
    let _ = vm.invoke_virtual(p, "<init>()V", &[]);
    Ok(Val::Ref(p))
}
fn ssl_context_create_engine(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljavax/net/ssl/SSLEngine;")?;
    Ok(Val::Ref(o))
}

fn ssl_context_get_socket_factory(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let o = vm.alloc_obj("Ljavax/net/ssl/SSLSocketFactory;")?;
    let tms = match vm.get_instance_field(recv, "trustManagers") { Ok(v) => v, Err(_) => Val::Ref(0) };
    vm.set_instance_field(o, "trustManagers", tms)?;
    Ok(Val::Ref(o))
}

fn ssl_socket_factory_create_socket(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let raw = ref_arg(args, 1);
    let host = str_arg(vm, args, 2);
    let port = int_arg(args, 3);
    let auto_close = int_arg(args, 4) != 0;
    // Create an SSLSocket wrapping the raw socket's handle.
    let s = vm.alloc_obj("Ljavax/net/ssl/SSLSocket;")?;
    let fd = socket_fd(vm, raw);
    vm.set_instance_field(s, "fd", Val::Long(fd))?;
    vm.set_instance_field(s, "closed", Val::Int(0))?;
    vm.set_instance_field(s, "timeout", Val::Int(0))?;
    vm.set_instance_field(s, "rawSocket", Val::Ref(raw))?;
    let hs = vm.alloc_string(&host);
    vm.set_instance_field(s, "host", Val::Ref(hs))?;
    vm.set_instance_field(s, "port", Val::Int(port))?;
    vm.set_instance_field(s, "autoClose", Val::Int(if auto_close { 1 } else { 0 }))?;
    vm.set_instance_field(s, "handshakeDone", Val::Int(0))?;
    let _ = recv;
    Ok(Val::Ref(s))
}

fn ssl_socket_start_handshake(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let done = match vm.get_instance_field(r, "handshakeDone") { Ok(Val::Int(v)) => v != 0, _ => false };
    if done { return Ok(Val::Int(0)); }
    let fd = socket_fd(vm, r);
    let host = match vm.get_instance_field(r, "host") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    if fd <= 0 { return Err(vm.make_exception("Ljavax/net/ssl/SSLException;", "socket not connected")); }
    let ok = vm.host.net_tls_start(fd, &host);
    if !ok {
        return Err(vm.make_exception("Ljavax/net/ssl/SSLHandshakeException;", "TLS handshake failed"));
    }
    vm.set_instance_field(r, "handshakeDone", Val::Int(1))?;
    Ok(Val::Int(0))
}

fn ssl_socket_get_session(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let existing = match vm.get_instance_field(r, "session") { Ok(Val::Ref(x)) if x != 0 => x, _ => 0 };
    if existing != 0 { return Ok(Val::Ref(existing)); }
    let sess = vm.alloc_obj("Ljavax/net/ssl/SSLSession;")?;
    let fd = socket_fd(vm, r);
    let mut proto = String::from("TLSv1.3");
    let mut cipher = String::from("TLS_AES_256_GCM_SHA384");
    let mut certs: Vec<Vec<u8>> = Vec::new();
    if fd > 0 {
        if let Some((p, c, cs)) = vm.host.net_tls_info(fd) {
            if !p.is_empty() { proto = p; }
            if !c.is_empty() { cipher = c; }
            certs = cs;
        }
    }
    let ps = vm.alloc_string(&proto);
    let cs = vm.alloc_string(&cipher);
    vm.set_instance_field(sess, "protocol", Val::Ref(ps))?;
    vm.set_instance_field(sess, "cipherSuite", Val::Ref(cs))?;
    // Peer certificates: build X509Certificate objects holding the DER bytes.
    // The host already verified the certificate chain and the hostname during
    // the TLS handshake, so present the verified host as the subject DN and as
    // a subjectAltName so OkHttp's OkHostnameVerifier accepts it.
    let host = match vm.get_instance_field(r, "host") { Ok(Val::Ref(hs)) if hs != 0 => vm.str_of(hs).map(String::from).unwrap_or_default(), _ => String::new() };
    let n = certs.len();
    let arr = vm.alloc_array("[Ljava/security/cert/Certificate;", n, Val::Ref(0))?;
    for (i, der) in certs.iter().enumerate() {
        let c = vm.alloc_obj("Ljava/security/cert/X509Certificate;")?;
        let ba = alloc_byte_array(vm, der)?;
        vm.set_instance_field(c, "encoded", Val::Ref(ba))?;
        let dn = format!("CN={}", host);
        let dns = vm.alloc_string(&dn);
        vm.set_instance_field(c, "subjectDN", Val::Ref(dns))?;
        let hn = vm.alloc_string(&host);
        vm.set_instance_field(c, "hostName", Val::Ref(hn))?;
        if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = Val::Ref(c); }
    }
    vm.set_instance_field(sess, "peerCertificates", Val::Ref(arr))?;
    let empty = vm.alloc_array("[Ljava/security/cert/Certificate;", 0, Val::Ref(0))?;
    vm.set_instance_field(sess, "localCertificates", Val::Ref(empty))?;
    vm.set_instance_field(r, "session", Val::Ref(sess))?;
    Ok(Val::Ref(sess))
}

fn ssl_socket_get_enabled_protocols(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let items = [String::from("TLSv1.3"), String::from("TLSv1.2")];
    let arr = alloc_string_array(vm, &items)?;
    Ok(Val::Ref(arr))
}

fn ssl_socket_get_enabled_cipher_suites(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let items = [String::from("TLS_AES_256_GCM_SHA384"), String::from("TLS_AES_128_GCM_SHA256"), String::from("TLS_CHACHA20_POLY1305_SHA256")];
    let arr = alloc_string_array(vm, &items)?;
    Ok(Val::Ref(arr))
}

fn ssl_socket_get_ssl_parameters(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let existing = match vm.get_instance_field(r, "params") { Ok(Val::Ref(x)) if x != 0 => x, _ => 0 };
    if existing != 0 { return Ok(Val::Ref(existing)); }
    let p = vm.alloc_obj("Ljavax/net/ssl/SSLParameters;")?;
    vm.set_instance_field(r, "params", Val::Ref(p))?;
    Ok(Val::Ref(p))
}

fn ssl_socket_set_ssl_parameters(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let p = ref_arg(args, 1);
    vm.set_instance_field(r, "params", Val::Ref(p))?;
    Ok(Val::Int(0))
}

fn ssl_socket_get_application_protocol(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let s = vm.alloc_string("http/1.1");
    Ok(Val::Ref(s))
}

fn ssl_params_set_application_protocols(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let arr = ref_arg(args, 1);
    vm.set_instance_field(r, "applicationProtocols", Val::Ref(arr))?;
    Ok(Val::Int(0))
}

fn ssl_params_get_application_protocols(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "applicationProtocols") { Ok(Val::Ref(a)) => Ok(Val::Ref(a)), _ => {
        let arr = vm.alloc_array("[Ljava/lang/String;", 0, Val::Ref(0))?;
        Ok(Val::Ref(arr))
    } }
}

fn ssl_session_get_cipher_suite(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "cipherSuite") { Ok(Val::Ref(s)) if s != 0 => Ok(Val::Ref(s)), _ => {
        let s = vm.alloc_string("TLS_AES_256_GCM_SHA384"); Ok(Val::Ref(s))
    } }
}

fn ssl_session_get_protocol(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "protocol") { Ok(Val::Ref(s)) if s != 0 => Ok(Val::Ref(s)), _ => {
        let s = vm.alloc_string("TLSv1.3"); Ok(Val::Ref(s))
    } }
}

fn ssl_session_get_peer_certificates(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "peerCertificates") { Ok(Val::Ref(a)) => Ok(Val::Ref(a)), _ => {
        let arr = vm.alloc_array("[Ljava/security/cert/Certificate;", 0, Val::Ref(0))?;
        Ok(Val::Ref(arr))
    } }
}

fn ssl_session_get_local_certificates(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "localCertificates") { Ok(Val::Ref(a)) => Ok(Val::Ref(a)), _ => {
        let arr = vm.alloc_array("[Ljava/security/cert/Certificate;", 0, Val::Ref(0))?;
        Ok(Val::Ref(arr))
    } }
}

fn x509_get_subject_dn(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    match vm.get_instance_field(r, "subjectDN") { Ok(Val::Ref(s)) if s != 0 => {
        let pr = vm.alloc_obj("Ljavax/security/auth/x500/X500Principal;")?;
        vm.set_instance_field(pr, "name", Val::Ref(s))?;
        Ok(Val::Ref(pr))
    }, _ => Ok(Val::Ref(0)) }
}

fn principal_get_name(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(ref_arg(args, 0), "name") { Ok(Val::Ref(s)) if s != 0 => Ok(Val::Ref(s)), _ => {
        let s = vm.alloc_string("CN=unknown"); Ok(Val::Ref(s))
    } }
}

fn x509_get_subject_alt_names(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let host = match vm.get_instance_field(r, "hostName") { Ok(Val::Ref(hs)) if hs != 0 => vm.str_of(hs).map(String::from).unwrap_or_default(), _ => String::new() };
    if host.is_empty() { return Ok(Val::Ref(0)); }
    // One SAN entry: List<Integer type, String value>. type 7 = iPAddress, 2 = dNSName.
    let ty = if parse_ipv4(&host).is_some() { 7 } else { 2 };
    let entry = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let t = vm.alloc_obj("Ljava/lang/Integer;")?;
    vm.set_instance_field(t, "value", Val::Int(ty))?;
    let vs = vm.alloc_string(&host);
    vm.set_instance_field(entry, "data", Val::Ref(0))?;
    let _ = vm.invoke_virtual(entry, "<init>()V", &[]);
    let _ = vm.invoke_virtual(entry, "add(Ljava/lang/Object;)Z", &[Val::Ref(t)]);
    let _ = vm.invoke_virtual(entry, "add(Ljava/lang/Object;)Z", &[Val::Ref(vs)]);
    let out = vm.alloc_obj("Ljava/util/ArrayList;")?;
    let _ = vm.invoke_virtual(out, "<init>()V", &[]);
    let _ = vm.invoke_virtual(out, "add(Ljava/lang/Object;)Z", &[Val::Ref(entry)]);
    Ok(Val::Ref(out))
}

fn x509_get_encoded(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    match vm.get_instance_field(r, "encoded") { Ok(Val::Ref(a)) if a != 0 => Ok(Val::Ref(a)), _ => {
        let arr = alloc_byte_array(vm, &[])?;
        Ok(Val::Ref(arr))
    } }
}

fn x509_get_public_key(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let o = vm.alloc_obj("Ljava/security/PublicKey;")?;
    // Copy the certificate's DER bytes as the "public key encoding" (only used
    // for CertificatePinner sha256 pins on custom clients; the default F-Droid
    // client uses an empty pin set).
    let der: Vec<u8> = match vm.get_instance_field(r, "encoded") { Ok(Val::Ref(a)) if a != 0 => read_byte_array(vm, a), _ => Vec::new() };
    let ba = alloc_byte_array(vm, &der)?;
    vm.set_instance_field(o, "encoded", Val::Ref(ba))?;
    Ok(Val::Ref(o))
}

fn cert_factory_get_instance(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/security/cert/CertificateFactory;")?;
    Ok(Val::Ref(o))
}
/// Read all bytes from an InputStream via read([BII)I until EOF.
fn read_stream_bytes(vm: &mut Vm, stream: u32) -> Result<Vec<u8>, VmError> {
    let mut out: Vec<u8> = Vec::new();
    if stream == 0 { return Ok(out); }
    let tmp = vm.alloc_array("[B", 4096, Val::Int(0))?;
    loop {
        let n = match vm.invoke_virtual(stream, "read([BII)I", &[Val::Ref(tmp), Val::Int(0), Val::Int(4096)]) {
            Ok(v) => v.as_int(),
            Err(_) => break,
        };
        if n <= 0 { break; }
        if let ObjData::Array(ref a) = vm.obj(tmp)?.data {
            for i in 0..(n as usize).min(a.len()) { out.push((a[i].as_int() & 0xff) as u8); }
        }
    }
    Ok(out)
}
fn cert_factory_generate_certificate(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let stream = ref_arg(args, 1);
    let der = read_stream_bytes(vm, stream)?;
    let c = vm.alloc_obj("Ljava/security/cert/X509Certificate;")?;
    let ba = alloc_byte_array(vm, &der)?;
    vm.set_instance_field(c, "encoded", Val::Ref(ba))?;
    let dn = vm.alloc_string("CN=unknown");
    vm.set_instance_field(c, "subjectDN", Val::Ref(dn))?;
    Ok(Val::Ref(c))
}

fn cert_get_type(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let s = vm.alloc_string("X.509"); Ok(Val::Ref(s))
}

fn cert_get_public_key(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    x509_get_public_key(vm, args)
}

fn cert_get_encoded(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    match vm.get_instance_field(r, "encoded") { Ok(Val::Ref(a)) if a != 0 => Ok(Val::Ref(a)), _ => {
        let arr = alloc_byte_array(vm, &[])?;
        Ok(Val::Ref(arr))
    } }
}

fn tmf_get_default_algorithm(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let s = vm.alloc_string("PKIX"); Ok(Val::Ref(s))
}

fn tmf_get_instance(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljavax/net/ssl/TrustManagerFactory;")?;
    Ok(Val::Ref(o))
}

fn tmf_get_trust_managers(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let tm = vm.alloc_obj("Ljavax/net/ssl/X509TrustManager;")?;
    let arr = vm.alloc_array("[Ljavax/net/ssl/TrustManager;", 1, Val::Ref(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[0] = Val::Ref(tm); }
    Ok(Val::Ref(arr))
}

fn tm_get_accepted_issuers(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[Ljava/security/cert/X509Certificate;", 0, Val::Ref(0))?;
    Ok(Val::Ref(arr))
}

fn kmf_get_default_algorithm(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let s = vm.alloc_string("PKIX"); Ok(Val::Ref(s))
}

fn kmf_get_instance(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljavax/net/ssl/KeyManagerFactory;")?;
    Ok(Val::Ref(o))
}

fn kmf_get_key_managers(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[Ljavax/net/ssl/KeyManager;", 0, Val::Ref(0))?;
    Ok(Val::Ref(arr))
}

fn hostname_verifier_verify(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    Ok(Val::Int(1))
}

// ---------------------------------------------------------------------------
// java.net.URL / URI / URLEncoder
// ---------------------------------------------------------------------------

fn url_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let s = str_arg(vm, args, 1);
    let sr = vm.alloc_string(&s);
    vm.set_instance_field(recv, "spec", Val::Ref(sr))?;
    Ok(Val::Int(0))
}

fn url_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    match vm.get_instance_field(r, "spec") { Ok(Val::Ref(s)) if s != 0 => Ok(Val::Ref(s)), _ => {
        let s = vm.alloc_string(""); Ok(Val::Ref(s))
    } }
}

fn url_spec(vm: &Vm, r: u32) -> String {
    match vm.get_instance_field(r, "spec") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() }
}
fn url_after_scheme(spec: &str) -> &str { spec.splitn(2, "://").nth(1).unwrap_or("") }
fn url_default_port_of(scheme: &str) -> i32 {
    match scheme { "http" => 80, "https" => 443, "ftp" => 21, _ => -1 }
}
fn url_init_parts(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let proto = str_arg(vm, args, 1);
    let host = str_arg(vm, args, 2);
    let port = int_arg(args, 3);
    let file = str_arg(vm, args, 4);
    let mut out = alloc::format!("{}://{}", proto, host);
    if port > 0 { out.push_str(&alloc::format!(":{}", port)); }
    if !file.starts_with('/') { out.push('/'); }
    out.push_str(&file);
    let sr = vm.alloc_string(&out);
    vm.set_instance_field(recv, "spec", Val::Ref(sr))?;
    Ok(Val::Int(0))
}
fn url_init_relative(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let base = ref_arg(args, 1);
    let rel = str_arg(vm, args, 2);
    let resolved = if rel.contains("://") {
        rel
    } else {
        let b = url_spec(vm, base);
        let scheme = b.split(':').next().unwrap_or("http");
        let rest = url_after_scheme(&b);
        let auth = rest.split('/').next().unwrap_or("");
        if rel.starts_with('/') { alloc::format!("{}://{}{}", scheme, auth, rel) }
        else {
            let path = match rest.find('/') { Some(i) => &rest[i..], None => "/" };
            let dir = match path.rfind('/') { Some(i) => &path[..=i], None => "/" };
            alloc::format!("{}://{}{}{}", scheme, auth, dir, rel)
        }
    };
    let sr = vm.alloc_string(&resolved);
    vm.set_instance_field(recv, "spec", Val::Ref(sr))?;
    Ok(Val::Int(0))
}
fn url_get_host(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = url_spec(vm, ref_arg(args, 0));
    let rest = url_after_scheme(&spec);
    let auth = rest.split('/').next().unwrap_or("");
    let auth = auth.split('?').next().unwrap_or("").split('#').next().unwrap_or("");
    let host = auth.rsplit('@').next().unwrap_or(auth).split(':').next().unwrap_or("");
    let sr = vm.alloc_string(host); Ok(Val::Ref(sr))
}
fn url_get_port(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = url_spec(vm, ref_arg(args, 0));
    let rest = url_after_scheme(&spec);
    let auth = rest.split('/').next().unwrap_or("");
    let auth = auth.split('?').next().unwrap_or("").split('#').next().unwrap_or("");
    let hostpart = auth.rsplit('@').next().unwrap_or(auth);
    let p = if hostpart.contains(':') { hostpart.rsplit(':').next().unwrap_or("").parse::<i32>().unwrap_or(-1) } else { -1 };
    Ok(Val::Int(p))
}
fn url_get_default_port(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = url_spec(vm, ref_arg(args, 0));
    let scheme = spec.split(':').next().unwrap_or("");
    Ok(Val::Int(url_default_port_of(scheme)))
}
fn url_get_path(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = url_spec(vm, ref_arg(args, 0));
    let rest = url_after_scheme(&spec);
    let path = match rest.find('/') { Some(i) => &rest[i..], None => "" };
    let path = path.split('?').next().unwrap_or("").split('#').next().unwrap_or("");
    let sr = vm.alloc_string(path); Ok(Val::Ref(sr))
}
fn url_get_query(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = url_spec(vm, ref_arg(args, 0));
    let q = match spec.find('?') { Some(i) => &spec[i + 1..], None => "" };
    let q = q.split('#').next().unwrap_or("");
    let sr = vm.alloc_string(q); Ok(Val::Ref(sr))
}
fn url_get_ref(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = url_spec(vm, ref_arg(args, 0));
    let f = match spec.find('#') { Some(i) => &spec[i + 1..], None => "" };
    let sr = vm.alloc_string(f); Ok(Val::Ref(sr))
}
fn url_get_protocol(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let spec = match vm.get_instance_field(r, "spec") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let p = spec.split(':').next().unwrap_or("").to_string();
    let sr = vm.alloc_string(&p);
    Ok(Val::Ref(sr))
}

fn url_get_file(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let spec = match vm.get_instance_field(r, "spec") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let rest = spec.splitn(2, "://").nth(1).unwrap_or("");
    let f = match rest.find('/') { Some(i) => rest[i..].to_string(), None => String::from("/") };
    let sr = vm.alloc_string(&f);
    Ok(Val::Ref(sr))
}

fn uri_init(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = ref_arg(args, 0);
    let s = str_arg(vm, args, 1);
    let sr = vm.alloc_string(&s);
    vm.set_instance_field(recv, "spec", Val::Ref(sr))?;
    Ok(Val::Int(0))
}

fn uri_create(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0);
    let r = vm.alloc_obj("Ljava/net/URI;")?;
    let sr = vm.alloc_string(&s);
    vm.set_instance_field(r, "spec", Val::Ref(sr))?;
    Ok(Val::Ref(r))
}

fn uri_to_string(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    url_to_string(vm, args)
}

fn uri_get_scheme(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    url_get_protocol(vm, args)
}

fn uri_get_host(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let spec = match vm.get_instance_field(r, "spec") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let rest = spec.splitn(2, "://").nth(1).unwrap_or("");
    let host = rest.split('/').next().unwrap_or("").split(':').next().unwrap_or("").to_string();
    let sr = vm.alloc_string(&host);
    Ok(Val::Ref(sr))
}

fn uri_to_url(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let spec = match vm.get_instance_field(r, "spec") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    let u = vm.alloc_obj("Ljava/net/URL;")?;
    let sr = vm.alloc_string(&spec);
    vm.set_instance_field(u, "spec", Val::Ref(sr))?;
    Ok(Val::Ref(u))
}

/// Open a `file:` URL (used for classpath resources returned by
/// Class.getResource) as a ByteArrayInputStream backed by host fs/APK entries.
fn url_open_stream(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let spec = match vm.get_instance_field(r, "spec") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
    if spec.starts_with("file:") {
        let path = spec.strip_prefix("file:").unwrap_or("").trim_start_matches("//").to_string();
        let path = path.trim_start_matches('/').to_string();
        let bytes = vm.host.class_resource(&path).or_else(|| vm.host.fs_read(&alloc::format!("/{}", path)));
        if let Some(b) = bytes {
            let arr = vm.alloc_array("[B", b.len(), Val::Int(0))?;
            if let crate::vm::ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
                for (i, x) in b.iter().enumerate() { v[i] = Val::Int(*x as i8 as i32); }
            }
            let s = vm.alloc_obj("Ljava/io/ByteArrayInputStream;")?;
            let _ = vm.invoke_virtual(s, "<init>([B)V", &[Val::Ref(arr)]);
            return Ok(Val::Ref(s));
        }
    }
    // http(s) / unknown: return an empty stream rather than null so callers
    // that do not null-check get a readable (empty) InputStream.
    let arr = vm.alloc_array("[B", 0, Val::Int(0))?;
    let s = vm.alloc_obj("Ljava/io/ByteArrayInputStream;")?;
    let _ = vm.invoke_virtual(s, "<init>([B)V", &[Val::Ref(arr)]);
    Ok(Val::Ref(s))
}
fn url_open_connection(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    // http(s) URLs yield an HttpURLConnection (apps cast openConnection() to it).
    let recv = args[0].as_ref();
    let spec = match vm.get_instance_field(recv, "spec") { Ok(Val::Ref(r)) if r != 0 => vm.str_of(r).map(String::from).unwrap_or_default(), _ => String::new() };
    let is_http = spec.starts_with("http://") || spec.starts_with("https://");
    let cls = if is_http { "Ljava/net/HttpURLConnection;" } else { "Ljava/net/URLConnection;" };
    vm.ensure_hierarchy(cls)?;
    // HttpURLConnection is declared abstract; allocate an instance directly so
    // check-cast to HttpURLConnection succeeds.
    let nfields = vm.instance_field_count(cls)?;
    let o = vm.alloc_raw(crate::vm::Obj { class: String::from(cls), fields: alloc::vec![Val::Int(0); nfields], data: crate::vm::ObjData::None });
    vm.set_instance_field(o, "urlSpec", Val::Ref(recv))?;
    let rc = vm.alloc_string("404"); vm.set_instance_field(o, "responseMessage", Val::Ref(rc))?;
    Ok(Val::Ref(o))
}
fn http_get_response_code(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = args[0].as_ref();
    // no host network in this runtime: report 503 Service Unavailable
    let _ = recv;
    Ok(Val::Int(503))
}
fn http_get_response_message(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    match vm.get_instance_field(args[0].as_ref(), "responseMessage") { Ok(Val::Ref(r)) if r != 0 => Ok(Val::Ref(r)), _ => { let s = vm.alloc_string("Service Unavailable"); Ok(Val::Ref(s)) } }
}
fn http_empty_stream(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[B", 0, Val::Int(0))?;
    let s = vm.alloc_obj("Ljava/io/ByteArrayInputStream;")?;
    let _ = vm.invoke_virtual(s, "<init>([B)V", &[Val::Ref(arr)]);
    Ok(Val::Ref(s))
}
fn url_get_output_stream(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let recv = args[0].as_ref();
    if let Ok(Val::Ref(b)) = vm.get_instance_field(recv, "body") {
        if b != 0 { return Ok(Val::Ref(b)); }
    }
    let b = vm.alloc_obj("Ljava/io/ByteArrayOutputStream;")?;
    vm.invoke_virtual(b, "<init>()V", &[])?;
    vm.set_instance_field(recv, "body", Val::Ref(b))?;
    Ok(Val::Ref(b))
}
fn url_to_uri(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    uri_to_url(vm, args)
}

fn url_encode(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0);
    let mut out = String::new();
    for b in s.bytes() {
        let c = b as char;
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '*') { out.push(c); }
        else if c == ' ' { out.push('+'); }
        else { out.push_str(&format!("%{:02X}", b)); }
    }
    let sr = vm.alloc_string(&out);
    Ok(Val::Ref(sr))
}

fn url_decode(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let s = str_arg(vm, args, 0);
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => { out.push(b' '); i += 1; }
            b'%' if i + 2 < bytes.len() => {
                let h = (bytes[i + 1] as char).to_digit(16);
                let l = (bytes[i + 2] as char).to_digit(16);
                if let (Some(h), Some(l)) = (h, l) { out.push((h * 16 + l) as u8); i += 3; }
                else { out.push(bytes[i]); i += 1; }
            }
            b => { out.push(b); i += 1; }
        }
    }
    let sr = vm.alloc_string(&String::from_utf8_lossy(&out));
    Ok(Val::Ref(sr))
}

// ---------------------------------------------------------------------------
// java.security.cert.Certificate etc.
// ---------------------------------------------------------------------------

fn secure_random_next_bytes(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let arr = ref_arg(args, 1);
    let n = match vm.obj(arr)?.data { ObjData::Array(ref a) => a.len(), _ => 0 };
    let mut seed = vm.host.wall_ms() as u64 ^ (vm.uuid_counter.wrapping_mul(0x9e3779b97f4a7c15));
    vm.uuid_counter = vm.uuid_counter.wrapping_add(1);
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for i in 0..n {
            seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
            a[i] = Val::Int((seed & 0xff) as i8 as i32);
        }
    }
    Ok(Val::Int(0))
}

fn md_id(vm: &mut Vm, r: u32) -> usize {
    if let Ok(Val::Int(id)) = vm.get_instance_field(r, "mdid") {
        if id >= 0 && (id as usize) < vm.md_table.len() { return id as usize; }
    }
    vm.md_table.push(Vec::new());
    let id = (vm.md_table.len() - 1) as i32;
    let _ = vm.set_instance_field(r, "mdid", Val::Int(id));
    id as usize
}
fn md_append(vm: &mut Vm, r: u32, bytes: &[u8]) {
    // Accumulate in a host-side Vec (the guest `buf` array append was O(n^2)
    // for large files like the 79 MB F-Droid index).
    if bytes.is_empty() { return; }
    let id = md_id(vm, r);
    vm.md_table[id].extend_from_slice(bytes);
}
fn md_bytes(vm: &mut Vm, r: u32) -> Vec<u8> {
    let id = md_id(vm, r);
    core::mem::take(&mut vm.md_table[id])
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
        0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
        0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
        0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
        0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
        0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
        0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
        0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes([chunk[4*i], chunk[4*i+1], chunk[4*i+2], chunk[4*i+3]]); }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) = (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1); d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b); h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e); h[5] = h[5].wrapping_add(f); h[6] = h[6].wrapping_add(g); h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for i in 0..8 { out[4*i..4*i+4].copy_from_slice(&h[i].to_be_bytes()); }
    out
}
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..16 { w[i] = u32::from_be_bytes([chunk[4*i], chunk[4*i+1], chunk[4*i+2], chunk[4*i+3]]); }
        for i in 16..80 { w[i] = (w[i-3] ^ w[i-8] ^ w[i-14] ^ w[i-16]).rotate_left(1); }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i { 0..=19 => ((b & c) | (!b & d), 0x5a827999), 20..=39 => (b ^ c ^ d, 0x6ed9eba1), 40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdc), _ => (b ^ c ^ d, 0xca62c1d6) };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(w[i]);
            e = d; d = c; c = b.rotate_left(30); b = a; a = t;
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b); h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d); h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for i in 0..5 { out[4*i..4*i+4].copy_from_slice(&h[i].to_be_bytes()); }
    out
}
pub fn sha384(data: &[u8]) -> [u8; 48] {
    // SHA-384 = SHA-512 with distinct IV, truncated to 48 bytes.
    let h = sha512_core(data, [0xcbbb9d5dc1059ed8u64,0x629a292a367cd507,0x9159015a3070dd17,0x152fecd8f70e5939,0x67332667ffc00b31,0x8eb44a8768581511,0xdb0c2e0d64f98fa7,0x47b5481dbefa4fa4]);
    let mut out = [0u8; 48];
    out.copy_from_slice(&h[..48]);
    out
}
pub fn sha512(data: &[u8]) -> [u8; 64] {
    sha512_core(data, [0x6a09e667f3bcc908,0xbb67ae8584caa73b,0x3c6ef372fe94f82b,0xa54ff53a5f1d36f1,0x510e527fade682d1,0x9b05688c2b3e6c1f,0x1f83d9abfb41bd6b,0x5be0cd19137e2179])
}
fn sha512_core(data: &[u8], mut h: [u64; 8]) -> [u8; 64] {
    const K: [u64; 80] = [
        0x428a2f98d728ae22,0x7137449123ef65cd,0xb5c0fbcfec4d3b2f,0xe9b5dba58189dbbc,0x3956c25bf348b538,0x59f111f1b605d019,0x923f82a4af194f9b,0xab1c5ed5da6d8118,
        0xd807aa98a3030242,0x12835b0145706fbe,0x243185be4ee4b28c,0x550c7dc3d5ffb4e2,0x72be5d74f27b896f,0x80deb1fe3b1696b1,0x9bdc06a725c71235,0xc19bf174cf692694,
        0xe49b69c19ef14ad2,0xefbe4786384f25e3,0x0fc19dc68b8cd5b5,0x240ca1cc77ac9c65,0x2de92c6f592b0275,0x4a7484aa6ea6e483,0x5cb0a9dcbd41fbd4,0x76f988da831153b5,
        0x983e5152ee66dfab,0xa831c66d2db43210,0xb00327c898fb213f,0xbf597fc7beef0ee4,0xc6e00bf33da88fc2,0xd5a79147930aa725,0x06ca6351e003826f,0x142929670a0e6e70,
        0x27b70a8546d22ffc,0x2e1b21385c26c926,0x4d2c6dfc5ac42aed,0x53380d139d95b3df,0x650a73548baf63de,0x766a0abb3c77b2a8,0x81c2c92e47edaee6,0x92722c851482353b,
        0xa2bfe8a14cf10364,0xa81a664bbc423001,0xc24b8b70d0f89791,0xc76c51a30654be30,0xd192e819d6ef5218,0xd69906245565a910,0xf40e35855771202a,0x106aa07032bbd1b8,
        0x19a4c116b8d2d0c8,0x1e376c085141ab53,0x2748774cdf8eeb99,0x34b0bcb5e19b48a8,0x391c0cb3c5c95a63,0x4ed8aa4ae3418acb,0x5b9cca4f7763e373,0x682e6ff3d6b2b8a3,
        0x748f82ee5defb2fc,0x78a5636f43172f60,0x84c87814a1f0ab72,0x8cc702081a6439ec,0x90befffa23631e28,0xa4506cebde82bde9,0xbef9a3f7b2c67915,0xc67178f2e372532b,
        0xca273eceea26619c,0xd186b8c721c0c207,0xeada7dd6cde0eb1e,0xf57d4f7fee6ed178,0x06f067aa72176fba,0x0a637dc5a2c898a6,0x113f9804bef90dae,0x1b710b35131c471b,
        0x28db77f523047d84,0x32caab7b40c72493,0x3c9ebe0a15c9bebc,0x431d67c49c100d4c,0x4cc5d4becb3e42b6,0x597f299cfc657e2a,0x5fcb6fab3ad6faec,0x6c44198c4a475817,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u128).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 128 != 112 { msg.push(0); }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks(128) {
        let mut w = [0u64; 80];
        for i in 0..16 { w[i] = u64::from_be_bytes([chunk[8*i],chunk[8*i+1],chunk[8*i+2],chunk[8*i+3],chunk[8*i+4],chunk[8*i+5],chunk[8*i+6],chunk[8*i+7]]); }
        for i in 16..80 {
            let s0 = w[i-15].rotate_right(1) ^ w[i-15].rotate_right(8) ^ (w[i-15] >> 7);
            let s1 = w[i-2].rotate_right(19) ^ w[i-2].rotate_right(61) ^ (w[i-2] >> 6);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) = (h[0],h[1],h[2],h[3],h[4],h[5],h[6],h[7]);
        for i in 0..80 {
            let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1); d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        let hv = [a,b,c,d,e,f,g,hh];
        for i in 0..8 { h[i] = h[i].wrapping_add(hv[i]); }
    }
    let mut out = [0u8; 64];
    for i in 0..8 { out[8*i..8*i+8].copy_from_slice(&h[i].to_be_bytes()); }
    out
}
pub fn md5(data: &[u8]) -> [u8; 16] {
    let s: [u32; 64] = [7,12,17,22,7,12,17,22,7,12,17,22,7,12,17,22,5,9,14,20,5,9,14,20,5,9,14,20,5,9,14,20,4,11,16,23,4,11,16,23,4,11,16,23,4,11,16,23,6,10,15,21,6,10,15,21,6,10,15,21,6,10,15,21];
    let kv: Vec<u32> = (0..64).map(|i| (crate::mathutil::sin((i as f64 + 1.0).abs()) * 4294967296.0).abs() as u32).collect(); let mut k = [0u32; 64]; k.copy_from_slice(&kv);
    let mut a0: u32 = 0x67452301; let mut b0: u32 = 0xefcdab89; let mut c0: u32 = 0x98badcfe; let mut d0: u32 = 0x10325476;
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bit_len.to_le_bytes());
    for chunk in msg.chunks(64) {
        let mut m = [0u32; 16];
        for i in 0..16 { m[i] = u32::from_le_bytes([chunk[4*i], chunk[4*i+1], chunk[4*i+2], chunk[4*i+3]]); }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i { 0..=15 => ((b & c) | (!b & d), i), 16..=31 => ((d & b) | (!d & c), (5*i + 1) % 16), 32..=47 => (b ^ c ^ d, (3*i + 5) % 16), _ => (c ^ (b | !d), (7*i) % 16) };
            let f = f.wrapping_add(a).wrapping_add(k[i]).wrapping_add(m[g]);
            a = d; d = c; c = b; b = b.wrapping_add(f.rotate_left(s[i]));
        }
        a0 = a0.wrapping_add(a); b0 = b0.wrapping_add(b); c0 = c0.wrapping_add(c); d0 = d0.wrapping_add(d);
    }
    let mut out = [0u8; 16];
    out[0..4].copy_from_slice(&a0.to_le_bytes()); out[4..8].copy_from_slice(&b0.to_le_bytes());
    out[8..12].copy_from_slice(&c0.to_le_bytes()); out[12..16].copy_from_slice(&d0.to_le_bytes());
    out
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub fn register(vm: &mut Vm) {
    vm.reg_class("Ljava/net/CookiePolicy;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    for f in ["ACCEPT_ALL", "ACCEPT_NONE", "ACCEPT_ORIGINAL_SERVER"] {
        vm.reg_static_field("Ljava/net/CookiePolicy;", f, "Ljava/net/CookiePolicy;");
        let o = vm.alloc_obj("Ljava/net/CookiePolicy;").unwrap_or(0);
        if o != 0 { let _ = vm.set_static_field("Ljava/net/CookiePolicy;", f, Val::Ref(o)); }
    }
    vm.reg_class("Ljava/net/CookieManager;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/net/CookieHandler;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/net/CookieStore;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/net/HttpCookie;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/net/ProxySelector;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/net/Authenticator;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_class("Ljava/net/InterfaceAddress;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/net/NetworkInterface;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/net/NetworkInterface;", "getNetworkInterfaces", "()Ljava/util/Enumeration;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let r = vm.alloc_obj("Ljava/util/EmptyEnumeration;")?; Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/net/NetworkInterface;", "getByName", "(Ljava/lang/String;)Ljava/net/NetworkInterface;", ACC_PUBLIC | ACC_STATIC, null_v);
    vm.reg_method("Ljava/net/NetworkInterface;", "getByInetAddress", "(Ljava/net/InetAddress;)Ljava/net/NetworkInterface;", ACC_PUBLIC | ACC_STATIC, null_v);
    vm.reg_method("Ljava/net/NetworkInterface;", "getDisplayName", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(vm.alloc_string("eth0"))));
    vm.reg_method("Ljava/net/NetworkInterface;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(vm.alloc_string("eth0"))));
    vm.reg_method("Ljava/net/NetworkInterface;", "isUp", "()Z", ACC_PUBLIC, true_v);
    vm.reg_method("Ljava/net/NetworkInterface;", "isLoopback", "()Z", ACC_PUBLIC, false_v);
    vm.reg_method("Ljava/net/NetworkInterface;", "isVirtual", "()Z", ACC_PUBLIC, false_v);
    vm.reg_method("Ljava/net/NetworkInterface;", "getHardwareAddress", "()[B", ACC_PUBLIC, |vm, _a| { let r = vm.alloc_array("[B", 0, Val::Int(0))?; Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/net/NetworkInterface;", "getMTU", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(1500)));
    vm.reg_method("Ljava/net/NetworkInterface;", "getInetAddresses", "()Ljava/util/Enumeration;", ACC_PUBLIC, |vm, _a| { let r = vm.alloc_obj("Ljava/util/EmptyEnumeration;")?; Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/net/NetworkInterface;", "getInterfaceAddresses", "()Ljava/util/List;", ACC_PUBLIC, |vm, _a| { let r = vm.alloc_obj("Ljava/util/ArrayList;")?; let _ = vm.invoke_virtual(r, "<init>()V", &[]); Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/net/CookieManager;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/CookieManager;", "<init>", "(Ljava/net/CookieStore;Ljava/net/CookiePolicy;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/CookieManager;", "get", "(Ljava/net/URI;)Ljava/util/Map;", ACC_PUBLIC, |vm, _a| { let r = vm.alloc_obj("Ljava/util/HashMap;")?; let _ = vm.invoke_virtual(r, "<init>()V", &[]); Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/net/CookieManager;", "put", "(Ljava/net/URI;Ljava/util/Map;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/CookieManager;", "setCookiePolicy", "(Ljava/net/CookiePolicy;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/CookieManager;", "getCookieStore", "()Ljava/net/CookieStore;", ACC_PUBLIC, null_v);
    vm.reg_static_field("Ljava/net/CookieHandler;", "defaultHandler", "Ljava/net/CookieHandler;");
    vm.reg_method("Ljava/net/CookieHandler;", "getDefault", "()Ljava/net/CookieHandler;", ACC_PUBLIC | ACC_STATIC, |vm, _a| {
        let cur = vm.get_static_field("Ljava/net/CookieHandler;", "defaultHandler").unwrap_or(Val::Ref(0));
        if cur.as_ref() != 0 { return Ok(cur); }
        Ok(Val::Ref(0))
    });
    vm.reg_method("Ljava/net/CookieHandler;", "setDefault", "(Ljava/net/CookieHandler;)V", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let v = a.get(1).copied().unwrap_or(Val::Ref(0));
        let _ = vm.set_static_field("Ljava/net/CookieHandler;", "defaultHandler", v);
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/net/CookieHandler;", "get", "(Ljava/net/URI;)Ljava/util/Map;", ACC_PUBLIC, |vm, _a| { let r = vm.alloc_obj("Ljava/util/HashMap;")?; let _ = vm.invoke_virtual(r, "<init>()V", &[]); Ok(Val::Ref(r)) });
    vm.reg_method("Ljava/net/CookieHandler;", "put", "(Ljava/net/URI;Ljava/util/Map;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/CookieManager;", "setCookiePolicy", "(Ljava/net/CookiePolicy;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/CookieManager;", "setCookies", "(Ljava/net/URI;[Ljava/net/HttpCookie;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/CookieManager;", "getCookieStore", "()Ljava/net/CookieStore;", ACC_PUBLIC, null_v);
    vm.reg_method("Ljava/net/ProxySelector;", "getDefault", "()Ljava/net/ProxySelector;", ACC_PUBLIC | ACC_STATIC, null_v);
    vm.reg_method("Ljava/net/ProxySelector;", "setDefault", "(Ljava/net/ProxySelector;)V", ACC_PUBLIC | ACC_STATIC, noop);
    vm.reg_method("Ljava/net/Authenticator;", "setDefault", "(Ljava/net/Authenticator;)V", ACC_PUBLIC | ACC_STATIC, noop);
    vm.reg_method("Ljava/net/Authenticator;", "getDefault", "()Ljava/net/Authenticator;", ACC_PUBLIC | ACC_STATIC, null_v);
    // ---- exceptions ----
    for (cls, sup) in [
        ("Ljava/net/SocketException;", "Ljava/io/IOException;"),
        ("Ljava/net/ConnectException;", "Ljava/net/SocketException;"),
        ("Ljava/net/UnknownHostException;", "Ljava/io/IOException;"),
        ("Ljava/net/SocketTimeoutException;", "Ljava/io/InterruptedIOException;"),
        ("Ljava/net/ProtocolException;", "Ljava/io/IOException;"),
        ("Ljava/net/UnknownServiceException;", "Ljava/io/IOException;"),
        ("Ljava/net/URISyntaxException;", "Ljava/lang/Exception;"),
        ("Ljavax/net/ssl/SSLException;", "Ljava/io/IOException;"),
        ("Ljavax/net/ssl/SSLHandshakeException;", "Ljavax/net/ssl/SSLException;"),
        ("Ljavax/net/ssl/SSLPeerUnverifiedException;", "Ljavax/net/ssl/SSLException;"),
    ] {
        vm.reg_class(cls, Some(sup), &[], ACC_PUBLIC);
        vm.reg_method(cls, "<init>", "()V", ACC_PUBLIC, noop);
        vm.reg_method(cls, "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
        vm.reg_method(cls, "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
        vm.reg_method(cls, "<init>", "(Ljava/lang/Throwable;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
    }
    vm.reg_class("Ljava/io/InterruptedIOException;", Some("Ljava/io/IOException;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/io/InterruptedIOException;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/io/InterruptedIOException;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);

    // ---- InetAddress ----
    vm.reg_class("Ljava/net/InetAddress;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/net/InetAddress;", "hostName", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/net/InetAddress;", "address", "[B");
    vm.reg_method("Ljava/net/InetAddress;", "getByName", "(Ljava/lang/String;)Ljava/net/InetAddress;", ACC_PUBLIC | ACC_STATIC, inet_get_by_name);
    vm.reg_method("Ljava/net/InetAddress;", "getAllByName", "(Ljava/lang/String;)[Ljava/net/InetAddress;", ACC_PUBLIC | ACC_STATIC, inet_get_all_by_name);
    vm.reg_method("Ljava/net/InetAddress;", "getByAddress", "([B)Ljava/net/InetAddress;", ACC_PUBLIC | ACC_STATIC, inet_get_by_address);
    vm.reg_method("Ljava/net/InetAddress;", "getByAddress", "(Ljava/lang/String;[B)Ljava/net/InetAddress;", ACC_PUBLIC | ACC_STATIC, inet_get_by_address2);
    vm.reg_method("Ljava/net/InetAddress;", "getLocalHost", "()Ljava/net/InetAddress;", ACC_PUBLIC | ACC_STATIC, inet_get_local_host);
    vm.reg_method("Ljava/net/InetAddress;", "getHostAddress", "()Ljava/lang/String;", ACC_PUBLIC, inet_get_host_address);
    vm.reg_method("Ljava/net/InetAddress;", "getHostName", "()Ljava/lang/String;", ACC_PUBLIC, inet_get_host_name);
    vm.reg_method("Ljava/net/InetAddress;", "getAddress", "()[B", ACC_PUBLIC, inet_get_address);
    vm.reg_method("Ljava/net/InetAddress;", "isLoopbackAddress", "()Z", ACC_PUBLIC, inet_is_loopback);
    vm.reg_method("Ljava/net/InetAddress;", "isAnyLocalAddress", "()Z", ACC_PUBLIC, inet_is_any_local);
    vm.reg_method("Ljava/net/InetAddress;", "isLinkLocalAddress", "()Z", ACC_PUBLIC, inet_is_link_local);
    vm.reg_method("Ljava/net/InetAddress;", "isMCLinkLocal", "()Z", ACC_PUBLIC, false_v);
    vm.reg_method("Ljava/net/InetAddress;", "isSiteLocalAddress", "()Z", ACC_PUBLIC, false_v);
    vm.reg_method("Ljava/net/InetAddress;", "isMulticastAddress", "()Z", ACC_PUBLIC, false_v);
    vm.reg_method("Ljava/net/InetAddress;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, inet_equals);
    vm.reg_method("Ljava/net/InetAddress;", "hashCode", "()I", ACC_PUBLIC, inet_hash);
    vm.reg_method("Ljava/net/InetAddress;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, inet_to_string);
    vm.reg_class("Ljava/net/Inet4Address;", Some("Ljava/net/InetAddress;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_class("Ljava/net/Inet6Address;", Some("Ljava/net/InetAddress;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_method("Ljava/net/Inet4Address;", "getAddress", "()[B", ACC_PUBLIC, inet_get_address);
    vm.reg_method("Ljava/net/Inet6Address;", "getAddress", "()[B", ACC_PUBLIC, inet_get_address);

    // ---- InetSocketAddress ----
    vm.reg_class("Ljava/net/InetSocketAddress;", Some("Ljava/net/SocketAddress;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/net/InetSocketAddress;", "hostName", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/net/InetSocketAddress;", "port", "I");
    vm.reg_inst_field("Ljava/net/InetSocketAddress;", "address", "Ljava/net/InetAddress;");
    vm.reg_inst_field("Ljava/net/InetSocketAddress;", "resolved", "Z");
    vm.reg_method("Ljava/net/InetSocketAddress;", "<init>", "(Ljava/lang/String;I)V", ACC_PUBLIC, isa_init_str);
    vm.reg_method("Ljava/net/InetSocketAddress;", "<init>", "(Ljava/net/InetAddress;I)V", ACC_PUBLIC, isa_init_addr);
    vm.reg_method("Ljava/net/InetSocketAddress;", "<init>", "(I)V", ACC_PUBLIC, isa_init_port);
    vm.reg_method("Ljava/net/InetSocketAddress;", "createUnresolved", "(Ljava/lang/String;I)Ljava/net/InetSocketAddress;", ACC_PUBLIC | ACC_STATIC, isa_create_unresolved);
    vm.reg_method("Ljava/net/InetSocketAddress;", "getPort", "()I", ACC_PUBLIC, isa_get_port);
    vm.reg_method("Ljava/net/InetSocketAddress;", "getAddress", "()Ljava/net/InetAddress;", ACC_PUBLIC, isa_get_address);
    vm.reg_method("Ljava/net/InetSocketAddress;", "getHostName", "()Ljava/lang/String;", ACC_PUBLIC, isa_get_host_name);
    vm.reg_method("Ljava/net/InetSocketAddress;", "getHostString", "()Ljava/lang/String;", ACC_PUBLIC, isa_get_host_string);
    vm.reg_method("Ljava/net/InetSocketAddress;", "isUnresolved", "()Z", ACC_PUBLIC, isa_is_unresolved);
    vm.reg_method("Ljava/net/InetSocketAddress;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, isa_to_string);
    vm.reg_class("Ljava/net/SocketAddress;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC | ACC_ABSTRACT);

    // ---- Proxy ----
    vm.reg_class("Ljava/net/Proxy$Type;", Some("Ljava/lang/Enum;"), &[], ACC_PUBLIC | ACC_FINAL);
    for n in ["DIRECT", "HTTP", "SOCKS"] {
        vm.reg_static_field("Ljava/net/Proxy$Type;", n, "Ljava/net/Proxy$Type;");
        let o = vm.alloc_obj("Ljava/net/Proxy$Type;").unwrap_or(0);
        let ns = vm.alloc_string(n);
        let _ = vm.set_instance_field(o, "name", Val::Ref(ns));
        let _ = vm.set_static_field("Ljava/net/Proxy$Type;", n, Val::Ref(o));
    }
    vm.reg_method("Ljava/net/Proxy$Type;", "values", "()[Ljava/net/Proxy$Type;", ACC_PUBLIC | ACC_STATIC, proxy_type_values);
    vm.reg_method("Ljava/net/Proxy$Type;", "valueOf", "(Ljava/lang/String;)Ljava/net/Proxy$Type;", ACC_PUBLIC | ACC_STATIC, proxy_type_value_of);
    vm.reg_method("Ljava/net/Proxy$Type;", "ordinal", "()I", ACC_PUBLIC, proxy_type_ordinal);
    vm.reg_method("Ljava/net/Proxy$Type;", "name", "()Ljava/lang/String;", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        match vm.get_instance_field(r, "name") { Ok(Val::Ref(s)) if s != 0 => Ok(Val::Ref(s)), _ => { let s = vm.alloc_string("DIRECT"); Ok(Val::Ref(s)) } }
    });
    vm.reg_method("Ljava/net/Proxy$Type;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, args| {
        let r = ref_arg(args, 0);
        match vm.get_instance_field(r, "name") { Ok(Val::Ref(s)) if s != 0 => Ok(Val::Ref(s)), _ => { let s = vm.alloc_string("DIRECT"); Ok(Val::Ref(s)) } }
    });
    vm.reg_class("Ljava/net/Proxy;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/net/Proxy;", "type", "Ljava/net/Proxy$Type;");
    vm.reg_inst_field("Ljava/net/Proxy;", "address", "Ljava/net/SocketAddress;");
    vm.reg_method("Ljava/net/Proxy;", "<init>", "(Ljava/net/Proxy$Type;Ljava/net/SocketAddress;)V", ACC_PUBLIC, proxy_init);
    vm.reg_method("Ljava/net/Proxy;", "type", "()Ljava/net/Proxy$Type;", ACC_PUBLIC, proxy_type);
    vm.reg_method("Ljava/net/Proxy;", "address", "()Ljava/net/SocketAddress;", ACC_PUBLIC, proxy_address);
    vm.reg_method("Ljava/net/Proxy;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, proxy_to_string);
    vm.reg_method("Ljava/net/Proxy;", "hashCode", "()I", ACC_PUBLIC, proxy_hash);
    vm.reg_static_field("Ljava/net/Proxy;", "NO_PROXY", "Ljava/net/Proxy;");
    let direct = vm.get_static_field("Ljava/net/Proxy$Type;", "DIRECT").unwrap_or(Val::Ref(0));
    let no_proxy = vm.alloc_obj("Ljava/net/Proxy;").unwrap_or(0);
    let _ = vm.set_instance_field(no_proxy, "type", direct);
    let _ = vm.set_instance_field(no_proxy, "address", Val::Ref(0));
    let _ = vm.set_static_field("Ljava/net/Proxy;", "NO_PROXY", Val::Ref(no_proxy));

    // ---- Socket / streams ----
    vm.reg_class("Ljava/net/Socket;", Some("Ljava/lang/Object;"), &["Ljava/io/Closeable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/net/Socket;", "fd", "J");
    vm.reg_inst_field("Ljava/net/Socket;", "closed", "Z");
    vm.reg_inst_field("Ljava/net/Socket;", "timeout", "I");
    vm.reg_inst_field("Ljava/net/Socket;", "host", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/net/Socket;", "port", "I");
    vm.reg_inst_field("Ljava/net/Socket;", "proxy", "Ljava/net/Proxy;");
    vm.reg_inst_field("Ljava/net/Socket;", "input", "Ljava/io/InputStream;");
    vm.reg_inst_field("Ljava/net/Socket;", "output", "Ljava/io/OutputStream;");
    vm.reg_inst_field("Ljava/net/Socket;", "inputShutdown", "Z");
    vm.reg_inst_field("Ljava/net/Socket;", "outputShutdown", "Z");
    vm.reg_method("Ljava/net/Socket;", "<init>", "()V", ACC_PUBLIC, socket_init_empty);
    vm.reg_method("Ljava/net/Socket;", "<init>", "(Ljava/net/Proxy;)V", ACC_PUBLIC, socket_init_proxy);
    vm.reg_method("Ljava/net/Socket;", "<init>", "(Ljava/lang/String;I)V", ACC_PUBLIC, socket_init_host_port);
    vm.reg_method("Ljava/net/Socket;", "<init>", "(Ljava/lang/String;ILjava/net/InetAddress;I)V", ACC_PUBLIC, socket_init_host_port);
    vm.reg_method("Ljava/net/Socket;", "<init>", "(Ljava/lang/String;IZ)V", ACC_PUBLIC, socket_init_host_port);
    vm.reg_method("Ljava/net/Socket;", "<init>", "(Ljava/lang/String;ILjava/net/InetAddress;IZ)V", ACC_PUBLIC, socket_init_host_port);
    vm.reg_method("Ljava/net/Socket;", "setPerformancePreferences", "(III)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/Socket;", "getLocalAddress", "()Ljava/net/InetAddress;", ACC_PUBLIC, socket_get_inet_address);
    vm.reg_method("Ljava/net/Socket;", "getLocalPort", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljava/net/Socket;", "getRemoteSocketAddress", "()Ljava/net/SocketAddress;", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        let host = match vm.get_instance_field(r, "host") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
        let port = match vm.get_instance_field(r, "port") { Ok(Val::Int(p)) => p, _ => 0 };
        let ia = vm.alloc_obj("Ljava/net/InetAddress;")?;
        let hs = vm.alloc_string(&host); vm.set_instance_field(ia, "hostName", Val::Ref(hs))?;
        let sa = vm.alloc_obj("Ljava/net/InetSocketAddress;")?;
        vm.set_instance_field(sa, "hostName", Val::Ref(hs))?;
        vm.set_instance_field(sa, "port", Val::Int(port))?;
        vm.set_instance_field(sa, "addr", Val::Ref(ia))?;
        Ok(Val::Ref(sa))
    });
    vm.reg_method("Ljava/net/Socket;", "connect", "(Ljava/net/SocketAddress;)V", ACC_PUBLIC, socket_connect);
    vm.reg_method("Ljava/net/Socket;", "connect", "(Ljava/net/SocketAddress;I)V", ACC_PUBLIC, socket_connect);
    vm.reg_method("Ljava/net/Socket;", "bind", "(Ljava/net/SocketAddress;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/Socket;", "bind", "(Ljava/net/SocketAddress;I)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/Socket;", "close", "()V", ACC_PUBLIC, socket_close);
    vm.reg_method("Ljava/net/Socket;", "setSoTimeout", "(I)V", ACC_PUBLIC, socket_set_so_timeout);
    vm.reg_method("Ljava/net/Socket;", "getSoTimeout", "()I", ACC_PUBLIC, socket_get_so_timeout);
    vm.reg_method("Ljava/net/Socket;", "isClosed", "()Z", ACC_PUBLIC, socket_is_closed);
    vm.reg_method("Ljava/net/Socket;", "isConnected", "()Z", ACC_PUBLIC, |vm, args| {
        let fd = socket_fd(vm, ref_arg(args, 0));
        Ok(Val::Int(if fd > 0 { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/net/Socket;", "isBound", "()Z", ACC_PUBLIC, |vm, args| {
        let fd = socket_fd(vm, ref_arg(args, 0));
        Ok(Val::Int(if fd > 0 { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/net/Socket;", "getInputStream", "()Ljava/io/InputStream;", ACC_PUBLIC, socket_get_input_stream);
    vm.reg_method("Ljava/net/Socket;", "getOutputStream", "()Ljava/io/OutputStream;", ACC_PUBLIC, socket_get_output_stream);
    vm.reg_method("Ljava/net/Socket;", "shutdownOutput", "()V", ACC_PUBLIC, socket_shutdown_output);
    vm.reg_method("Ljava/net/Socket;", "shutdownInput", "()V", ACC_PUBLIC, socket_shutdown_input);
    vm.reg_method("Ljava/net/Socket;", "isOutputShutdown", "()Z", ACC_PUBLIC, socket_is_output_shutdown);
    vm.reg_method("Ljava/net/Socket;", "isInputShutdown", "()Z", ACC_PUBLIC, socket_is_input_shutdown);
    vm.reg_method("Ljava/net/Socket;", "getInetAddress", "()Ljava/net/InetAddress;", ACC_PUBLIC, socket_get_inet_address);
    vm.reg_method("Ljava/net/Socket;", "getPort", "()I", ACC_PUBLIC, socket_get_port);
    vm.reg_method("Ljava/net/Socket;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, socket_to_string);
    vm.reg_method("Ljava/net/Socket;", "setTcpNoDelay", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/Socket;", "setKeepAlive", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/Socket;", "setReuseAddress", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/Socket;", "setSoLinger", "(ZI)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/Socket;", "setReceiveBufferSize", "(I)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/Socket;", "setSendBufferSize", "(I)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/Socket;", "getSendBufferSize", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(8192)));
    vm.reg_method("Ljava/net/Socket;", "getReceiveBufferSize", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(8192)));
    vm.reg_method("Ljava/net/Socket;", "getTcpNoDelay", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljava/net/Socket;", "getKeepAlive", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljava/net/Socket;", "getReuseAddress", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljava/net/Socket;", "getOOBInline", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljava/net/Socket;", "getTrafficClass", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljava/net/Socket;", "getSoLinger", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(-1)));
    vm.reg_method("Ljava/net/Socket;", "setOOBInline", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/Socket;", "setTrafficClass", "(I)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/Socket;", "sendUrgentData", "(I)V", ACC_PUBLIC, noop);

    vm.reg_class("Ljava/net/SocketInputStream;", Some("Ljava/io/InputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/net/SocketInputStream;", "socket", "Ljava/net/Socket;");
    vm.reg_method("Ljava/net/SocketInputStream;", "read", "()I", ACC_PUBLIC, socket_in_read_byte);
    vm.reg_method("Ljava/net/SocketInputStream;", "read", "([B)I", ACC_PUBLIC, socket_in_read_arr);
    vm.reg_method("Ljava/net/SocketInputStream;", "read", "([BII)I", ACC_PUBLIC, socket_in_read_arr_range);
    vm.reg_method("Ljava/net/SocketInputStream;", "available", "()I", ACC_PUBLIC, socket_in_available);
    vm.reg_method("Ljava/net/SocketInputStream;", "close", "()V", ACC_PUBLIC, socket_in_close);

    vm.reg_class("Ljava/net/SocketOutputStream;", Some("Ljava/io/OutputStream;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/net/SocketOutputStream;", "socket", "Ljava/net/Socket;");
    vm.reg_method("Ljava/net/SocketOutputStream;", "write", "(I)V", ACC_PUBLIC, socket_out_write_byte);
    vm.reg_method("Ljava/net/SocketOutputStream;", "write", "([B)V", ACC_PUBLIC, socket_out_write_arr);
    vm.reg_method("Ljava/net/SocketOutputStream;", "write", "([BII)V", ACC_PUBLIC, socket_out_write_range);
    vm.reg_method("Ljava/net/SocketOutputStream;", "flush", "()V", ACC_PUBLIC, socket_out_flush);
    vm.reg_method("Ljava/net/SocketOutputStream;", "close", "()V", ACC_PUBLIC, socket_out_close);

    // ---- SocketFactory ----
    vm.reg_class("Ljavax/net/SocketFactory;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljavax/net/SocketFactory;", "getDefault", "()Ljavax/net/SocketFactory;", ACC_PUBLIC | ACC_STATIC, socket_factory_get_default);
    vm.reg_method("Ljavax/net/SocketFactory;", "createSocket", "()Ljava/net/Socket;", ACC_PUBLIC, socket_factory_create_socket);
    vm.reg_method("Ljavax/net/SocketFactory;", "createSocket", "(Ljava/lang/String;I)Ljava/net/Socket;", ACC_PUBLIC, socket_factory_create_socket_host);

    // ---- SSLContext / SSLSocketFactory / SSLSocket / SSLSession / SSLParameters ----
    vm.reg_class("Ljavax/net/ssl/SSLContext;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljavax/net/ssl/SSLContext;", "trustManagers", "[Ljavax/net/ssl/TrustManager;");
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "getInstance", "(Ljava/lang/String;)Ljavax/net/ssl/SSLContext;", ACC_PUBLIC | ACC_STATIC, ssl_context_get_instance);
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/net/ssl/SSLContext;", ACC_PUBLIC | ACC_STATIC, ssl_context_get_instance);
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "getDefault", "()Ljavax/net/ssl/SSLContext;", ACC_PUBLIC | ACC_STATIC, ssl_context_get_instance);
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "init", "([Ljavax/net/ssl/KeyManager;[Ljavax/net/ssl/TrustManager;Ljava/security/SecureRandom;)V", ACC_PUBLIC, ssl_context_init);
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "getSocketFactory", "()Ljavax/net/ssl/SSLSocketFactory;", ACC_PUBLIC, ssl_context_get_socket_factory);
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "createSSLEngine", "()Ljavax/net/ssl/SSLEngine;", ACC_PUBLIC, ssl_context_create_engine);
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "createSSLEngine", "(Ljava/lang/String;I)Ljavax/net/ssl/SSLEngine;", ACC_PUBLIC, ssl_context_create_engine);
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "getSupportedSSLParameters", "()Ljavax/net/ssl/SSLParameters;", ACC_PUBLIC, ssl_context_get_supported_params);
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "getDefaultSSLParameters", "()Ljavax/net/ssl/SSLParameters;", ACC_PUBLIC, ssl_context_get_supported_params);
    vm.reg_class("Ljavax/net/ssl/SSLEngine;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "getEnabledProtocols", "()[Ljava/lang/String;", ACC_PUBLIC, ssl_socket_get_enabled_protocols);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "getSupportedProtocols", "()[Ljava/lang/String;", ACC_PUBLIC, ssl_socket_get_enabled_protocols);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "setEnabledProtocols", "([Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "getEnabledCipherSuites", "()[Ljava/lang/String;", ACC_PUBLIC, ssl_socket_get_enabled_cipher_suites);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "getSupportedCipherSuites", "()[Ljava/lang/String;", ACC_PUBLIC, ssl_socket_get_enabled_cipher_suites);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "setEnabledCipherSuites", "([Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "setUseClientMode", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "getUseClientMode", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(1)));
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "setNeedClientAuth", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "getNeedClientAuth", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "setWantClientAuth", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "getWantClientAuth", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "beginHandshake", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "closeInbound", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "closeOutbound", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "isInboundDone", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(1)));
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "isOutboundDone", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(1)));
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "getDelegatedTask", "()Ljava/lang/Runnable;", ACC_PUBLIC, |_vm, _a| Ok(Val::Ref(0)));
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "getSSLParameters", "()Ljavax/net/ssl/SSLParameters;", ACC_PUBLIC, ssl_socket_get_ssl_parameters);
    vm.reg_method("Ljavax/net/ssl/SSLEngine;", "setSSLParameters", "(Ljavax/net/ssl/SSLParameters;)V", ACC_PUBLIC, ssl_socket_set_ssl_parameters);
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "getProtocol", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _args| { let s = vm.alloc_string("TLS"); Ok(Val::Ref(s)) });
    vm.reg_class("Ljavax/net/ssl/SSLSocketFactory;", Some("Ljavax/net/SocketFactory;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljavax/net/ssl/SSLSocketFactory;", "trustManagers", "[Ljavax/net/ssl/TrustManager;");
    vm.reg_method("Ljavax/net/ssl/SSLSocketFactory;", "getDefault", "()Ljavax/net/ssl/SSLSocketFactory;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let o = vm.alloc_obj("Ljavax/net/ssl/SSLSocketFactory;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljavax/net/ssl/SSLSocketFactory;", "createSocket", "()Ljava/net/Socket;", ACC_PUBLIC, ssl_socket_factory_create_socket_empty);
    vm.reg_method("Ljavax/net/ssl/SSLSocketFactory;", "createSocket", "(Ljava/lang/String;I)Ljava/net/Socket;", ACC_PUBLIC, ssl_socket_factory_create_socket_host);
    vm.reg_method("Ljavax/net/ssl/SSLSocketFactory;", "createSocket", "(Ljava/net/InetAddress;I)Ljava/net/Socket;", ACC_PUBLIC, ssl_socket_factory_create_socket_inet);
    vm.reg_method("Ljavax/net/ssl/SSLSocketFactory;", "createSocket", "(Ljava/lang/String;ILjava/net/InetAddress;I)Ljava/net/Socket;", ACC_PUBLIC, ssl_socket_factory_create_socket_host);
    vm.reg_method("Ljavax/net/ssl/SSLSocketFactory;", "createSocket", "(Ljava/net/InetAddress;ILjava/net/InetAddress;I)Ljava/net/Socket;", ACC_PUBLIC, ssl_socket_factory_create_socket_inet);
    vm.reg_method("Ljavax/net/SocketFactory;", "createSocket", "(Ljava/net/InetAddress;I)Ljava/net/Socket;", ACC_PUBLIC, socket_factory_create_socket_inet);
    vm.reg_method("Ljavax/net/SocketFactory;", "createSocket", "(Ljava/lang/String;ILjava/net/InetAddress;I)Ljava/net/Socket;", ACC_PUBLIC, socket_factory_create_socket_host);
    vm.reg_method("Ljavax/net/SocketFactory;", "createSocket", "(Ljava/net/InetAddress;ILjava/net/InetAddress;I)Ljava/net/Socket;", ACC_PUBLIC, socket_factory_create_socket_inet);
    vm.reg_method("Ljavax/net/ssl/SSLSocketFactory;", "createSocket", "(Ljava/net/Socket;Ljava/lang/String;IZ)Ljava/net/Socket;", ACC_PUBLIC, ssl_socket_factory_create_socket);

    vm.reg_class("Ljavax/net/ssl/SSLSocket;", Some("Ljava/net/Socket;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljavax/net/ssl/SSLSocket;", "rawSocket", "Ljava/net/Socket;");
    vm.reg_inst_field("Ljavax/net/ssl/SSLSocket;", "handshakeDone", "Z");
    vm.reg_inst_field("Ljavax/net/ssl/SSLSocket;", "session", "Ljavax/net/ssl/SSLSession;");
    vm.reg_inst_field("Ljavax/net/ssl/SSLSocket;", "params", "Ljavax/net/ssl/SSLParameters;");
    vm.reg_inst_field("Ljavax/net/ssl/SSLSocket;", "autoClose", "Z");
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "startHandshake", "()V", ACC_PUBLIC, ssl_socket_start_handshake);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "getSession", "()Ljavax/net/ssl/SSLSession;", ACC_PUBLIC, ssl_socket_get_session);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "getEnabledProtocols", "()[Ljava/lang/String;", ACC_PUBLIC, ssl_socket_get_enabled_protocols);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "getSupportedProtocols", "()[Ljava/lang/String;", ACC_PUBLIC, ssl_socket_get_enabled_protocols);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "setEnabledProtocols", "([Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "getEnabledCipherSuites", "()[Ljava/lang/String;", ACC_PUBLIC, ssl_socket_get_enabled_cipher_suites);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "getSupportedCipherSuites", "()[Ljava/lang/String;", ACC_PUBLIC, ssl_socket_get_enabled_cipher_suites);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "setEnabledCipherSuites", "([Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "getSSLParameters", "()Ljavax/net/ssl/SSLParameters;", ACC_PUBLIC, ssl_socket_get_ssl_parameters);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "setSSLParameters", "(Ljavax/net/ssl/SSLParameters;)V", ACC_PUBLIC, ssl_socket_set_ssl_parameters);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "getApplicationProtocol", "()Ljava/lang/String;", ACC_PUBLIC, ssl_socket_get_application_protocol);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "setUseClientMode", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLSocket;", "setHostname", "(Ljava/lang/String;)V", ACC_PUBLIC, noop);

    vm.reg_class("Ljavax/net/ssl/SSLParameters;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljavax/net/ssl/SSLParameters;", "applicationProtocols", "[Ljava/lang/String;");
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "setApplicationProtocols", "([Ljava/lang/String;)V", ACC_PUBLIC, ssl_params_set_application_protocols);
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "getApplicationProtocols", "()[Ljava/lang/String;", ACC_PUBLIC, ssl_params_get_application_protocols);
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "setEndpointIdentificationAlgorithm", "(Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "setUseCipherSuitesOrder", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "getProtocols", "()[Ljava/lang/String;", ACC_PUBLIC, ssl_params_get_protocols);
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "setProtocols", "([Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "getCipherSuites", "()[Ljava/lang/String;", ACC_PUBLIC, ssl_params_get_cipher_suites);
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "setCipherSuites", "([Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "getEndpointIdentificationAlgorithm", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _a| { let r = vm.alloc_string("HTTPS"); Ok(Val::Ref(r)) });
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "getNeedClientAuth", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "getWantClientAuth", "()Z", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(0)));
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "setNeedClientAuth", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/SSLParameters;", "setWantClientAuth", "(Z)V", ACC_PUBLIC, noop);

    vm.reg_class("Ljavax/net/ssl/SSLSession;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_inst_field("Ljavax/net/ssl/SSLSession;", "protocol", "Ljava/lang/String;");
    vm.reg_inst_field("Ljavax/net/ssl/SSLSession;", "cipherSuite", "Ljava/lang/String;");
    vm.reg_inst_field("Ljavax/net/ssl/SSLSession;", "peerCertificates", "[Ljava/security/cert/Certificate;");
    vm.reg_inst_field("Ljavax/net/ssl/SSLSession;", "localCertificates", "[Ljava/security/cert/Certificate;");
    vm.reg_method("Ljavax/net/ssl/SSLSession;", "getCipherSuite", "()Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, ssl_session_get_cipher_suite);
    vm.reg_method("Ljavax/net/ssl/SSLSession;", "getProtocol", "()Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, ssl_session_get_protocol);
    vm.reg_method("Ljavax/net/ssl/SSLSession;", "getPeerCertificates", "()[Ljava/security/cert/Certificate;", ACC_PUBLIC | ACC_ABSTRACT, ssl_session_get_peer_certificates);
    vm.reg_method("Ljavax/net/ssl/SSLSession;", "getLocalCertificates", "()[Ljava/security/cert/Certificate;", ACC_PUBLIC | ACC_ABSTRACT, ssl_session_get_local_certificates);
    vm.reg_method("Ljavax/net/ssl/SSLSession;", "getSessionContext", "()Ljavax/net/ssl/SSLSessionContext;", ACC_PUBLIC | ACC_ABSTRACT, |vm, _args| {
        let o = vm.alloc_obj("Ljavax/net/ssl/SSLSessionContext;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_class("Ljavax/net/ssl/SSLSessionContext;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljavax/net/ssl/SSLSessionContext;", "setSessionTimeout", "(I)V", ACC_PUBLIC | ACC_ABSTRACT, noop);

    // ---- TrustManagerFactory / KeyManagerFactory / trust managers ----
    vm.reg_class("Ljavax/net/ssl/TrustManagerFactory;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljavax/net/ssl/TrustManagerFactory;", "getDefaultAlgorithm", "()Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, tmf_get_default_algorithm);
    vm.reg_method("Ljavax/net/ssl/TrustManagerFactory;", "getInstance", "(Ljava/lang/String;)Ljavax/net/ssl/TrustManagerFactory;", ACC_PUBLIC | ACC_STATIC, tmf_get_instance);
    vm.reg_method("Ljavax/net/ssl/TrustManagerFactory;", "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/net/ssl/TrustManagerFactory;", ACC_PUBLIC | ACC_STATIC, tmf_get_instance);
    vm.reg_method("Ljavax/net/ssl/TrustManagerFactory;", "init", "(Ljava/security/KeyStore;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/TrustManagerFactory;", "getTrustManagers", "()[Ljavax/net/ssl/TrustManager;", ACC_PUBLIC, tmf_get_trust_managers);
    vm.reg_class("Ljavax/net/ssl/KeyManagerFactory;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljavax/net/ssl/KeyManagerFactory;", "getDefaultAlgorithm", "()Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, kmf_get_default_algorithm);
    vm.reg_method("Ljavax/net/ssl/KeyManagerFactory;", "getInstance", "(Ljava/lang/String;)Ljavax/net/ssl/KeyManagerFactory;", ACC_PUBLIC | ACC_STATIC, kmf_get_instance);
    vm.reg_method("Ljavax/net/ssl/KeyManagerFactory;", "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/net/ssl/KeyManagerFactory;", ACC_PUBLIC | ACC_STATIC, kmf_get_instance);
    vm.reg_method("Ljavax/net/ssl/KeyManagerFactory;", "init", "(Ljava/security/KeyStore;[C)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/KeyManagerFactory;", "getKeyManagers", "()[Ljavax/net/ssl/KeyManager;", ACC_PUBLIC, kmf_get_key_managers);
    vm.reg_class("Ljavax/net/ssl/TrustManager;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljavax/net/ssl/X509TrustManager;", Some("Ljava/lang/Object;"), &["Ljavax/net/ssl/TrustManager;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljavax/net/ssl/X509TrustManager;", "getAcceptedIssuers", "()[Ljava/security/cert/X509Certificate;", ACC_PUBLIC | ACC_ABSTRACT, tm_get_accepted_issuers);
    vm.reg_method("Ljavax/net/ssl/X509TrustManager;", "checkServerTrusted", "([Ljava/security/cert/X509Certificate;Ljava/lang/String;)V", ACC_PUBLIC | ACC_ABSTRACT, noop);
    vm.reg_method("Ljavax/net/ssl/X509TrustManager;", "checkClientTrusted", "([Ljava/security/cert/X509Certificate;Ljava/lang/String;)V", ACC_PUBLIC | ACC_ABSTRACT, noop);
    vm.reg_class("Ljavax/net/ssl/KeyManager;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljavax/net/ssl/X509KeyManager;", Some("Ljava/lang/Object;"), &["Ljavax/net/ssl/KeyManager;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljavax/net/ssl/X509KeyManager;", "getCertificateChain", "(Ljava/lang/String;)[Ljava/security/cert/X509Certificate;", ACC_PUBLIC | ACC_ABSTRACT, |_vm, _a| Ok(Val::Ref(0)));
    vm.reg_method("Ljavax/net/ssl/X509KeyManager;", "getPrivateKey", "(Ljava/lang/String;)Ljava/security/PrivateKey;", ACC_PUBLIC | ACC_ABSTRACT, |_vm, _a| Ok(Val::Ref(0)));
    vm.reg_method("Ljavax/net/ssl/X509KeyManager;", "chooseClientAlias", "([Ljava/lang/String;[Ljava/security/Principal;Ljava/net/Socket;)Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, |_vm, _a| Ok(Val::Ref(0)));
    vm.reg_method("Ljavax/net/ssl/X509KeyManager;", "chooseServerAlias", "(Ljava/lang/String;[Ljava/security/Principal;Ljava/net/Socket;)Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, |_vm, _a| Ok(Val::Ref(0)));
    vm.reg_method("Ljavax/net/ssl/X509KeyManager;", "getClientAliases", "(Ljava/lang/String;[Ljava/security/Principal;)[Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, |_vm, _a| Ok(Val::Ref(0)));
    vm.reg_method("Ljavax/net/ssl/X509KeyManager;", "getServerAliases", "(Ljava/lang/String;[Ljava/security/Principal;)[Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, |_vm, _a| Ok(Val::Ref(0)));
    vm.reg_class("Ljavax/net/ssl/X509ExtendedKeyManager;", Some("Ljava/lang/Object;"), &["Ljavax/net/ssl/X509KeyManager;"], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljavax/net/ssl/X509ExtendedKeyManager;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/net/ssl/X509ExtendedKeyManager;", "chooseEngineClientAlias", "([Ljava/lang/String;[Ljava/security/Principal;Ljavax/net/ssl/SSLEngine;)Ljava/lang/String;", ACC_PUBLIC, |_vm, _a| Ok(Val::Ref(0)));
    vm.reg_method("Ljavax/net/ssl/X509ExtendedKeyManager;", "chooseEngineServerAlias", "(Ljava/lang/String;[Ljava/security/Principal;Ljavax/net/ssl/SSLEngine;)Ljava/lang/String;", ACC_PUBLIC, |_vm, _a| Ok(Val::Ref(0)));
    // Legacy Apache HttpClient SSL hostname verifiers (bundled by Nextcloud
    // for AdvancedSslSocketFactory).
    vm.reg_class("Lorg/apache/http/conn/ssl/X509HostnameVerifier;", Some("Ljava/lang/Object;"), &["Ljavax/net/ssl/HostnameVerifier;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Lorg/apache/http/conn/ssl/X509HostnameVerifier;", "verify", "(Ljava/lang/String;Ljavax/net/ssl/SSLSocket;)V", ACC_PUBLIC | ACC_ABSTRACT, noop);
    vm.reg_method("Lorg/apache/http/conn/ssl/X509HostnameVerifier;", "verify", "(Ljava/lang/String;Ljava/security/cert/X509Certificate;)V", ACC_PUBLIC | ACC_ABSTRACT, noop);
    vm.reg_method("Lorg/apache/http/conn/ssl/X509HostnameVerifier;", "verify", "(Ljava/lang/String;[Ljava/lang/String;[Ljava/lang/String;)V", ACC_PUBLIC | ACC_ABSTRACT, noop);
    vm.reg_class("Lorg/apache/http/conn/ssl/BrowserCompatHostnameVerifier;", Some("Ljava/lang/Object;"), &["Lorg/apache/http/conn/ssl/X509HostnameVerifier;"], ACC_PUBLIC);
    vm.reg_method("Lorg/apache/http/conn/ssl/BrowserCompatHostnameVerifier;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Lorg/apache/http/conn/ssl/BrowserCompatHostnameVerifier;", "verify", "(Ljava/lang/String;Ljavax/net/ssl/SSLSocket;)V", ACC_PUBLIC, noop);
    vm.reg_method("Lorg/apache/http/conn/ssl/BrowserCompatHostnameVerifier;", "verify", "(Ljava/lang/String;Ljava/security/cert/X509Certificate;)V", ACC_PUBLIC, noop);
    vm.reg_method("Lorg/apache/http/conn/ssl/BrowserCompatHostnameVerifier;", "verify", "(Ljava/lang/String;[Ljava/lang/String;[Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_method("Lorg/apache/http/conn/ssl/BrowserCompatHostnameVerifier;", "verify", "(Ljava/lang/String;Ljavax/net/ssl/SSLSession;)Z", ACC_PUBLIC, hostname_verifier_verify);
    vm.reg_class("Ljavax/net/ssl/HostnameVerifier;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljavax/net/ssl/HostnameVerifier;", "verify", "(Ljava/lang/String;Ljavax/net/ssl/SSLSession;)Z", ACC_PUBLIC | ACC_ABSTRACT, hostname_verifier_verify);
    vm.reg_class("Ljavax/net/ssl/HttpsURLConnection;", Some("Ljava/net/HttpURLConnection;"), &[], ACC_PUBLIC | ACC_ABSTRACT);

    // ---- security.cert.Certificate ----
    vm.reg_class("Ljava/security/cert/Certificate;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/security/cert/Certificate;", "encoded", "[B");
    vm.reg_method("Ljava/security/cert/Certificate;", "getType", "()Ljava/lang/String;", ACC_PUBLIC, cert_get_type);
    vm.reg_method("Ljava/security/cert/Certificate;", "getPublicKey", "()Ljava/security/PublicKey;", ACC_PUBLIC, cert_get_public_key);
    vm.reg_method("Ljava/security/cert/Certificate;", "getEncoded", "()[B", ACC_PUBLIC, cert_get_encoded);
    vm.reg_method("Ljava/security/cert/Certificate;", "verify", "(Ljava/security/PublicKey;)V", ACC_PUBLIC, noop);
    vm.reg_class("Ljava/security/cert/CertificateFactory;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/security/cert/CertificateFactory;", "getInstance", "(Ljava/lang/String;)Ljava/security/cert/CertificateFactory;", ACC_PUBLIC | ACC_STATIC, cert_factory_get_instance);
    vm.reg_method("Ljava/security/cert/CertificateFactory;", "generateCertificate", "(Ljava/io/InputStream;)Ljava/security/cert/Certificate;", ACC_PUBLIC, cert_factory_generate_certificate);
    vm.reg_class("Ljava/security/cert/X509Certificate;", Some("Ljava/security/cert/Certificate;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/security/cert/X509Certificate;", "subjectDN", "Ljava/security/Principal;");
    vm.reg_inst_field("Ljava/security/cert/X509Certificate;", "hostName", "Ljava/lang/String;");
    vm.reg_method("Ljava/security/cert/X509Certificate;", "getSubjectDN", "()Ljava/security/Principal;", ACC_PUBLIC, x509_get_subject_dn);
    vm.reg_method("Ljava/security/cert/X509Certificate;", "getSubjectAlternativeNames", "()Ljava/util/Collection;", ACC_PUBLIC, x509_get_subject_alt_names);
    vm.reg_method("Ljava/security/cert/X509Certificate;", "getEncoded", "()[B", ACC_PUBLIC, x509_get_encoded);
    vm.reg_method("Ljava/security/cert/X509Certificate;", "getPublicKey", "()Ljava/security/PublicKey;", ACC_PUBLIC, x509_get_public_key);
    vm.reg_method("Ljava/security/cert/X509Certificate;", "checkValidity", "()V", ACC_PUBLIC, noop);
    vm.reg_class("Ljava/security/Principal;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/security/Principal;", "getName", "()Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, principal_get_name);
    vm.reg_class("Ljavax/security/auth/x500/X500Principal;", Some("Ljava/lang/Object;"), &["Ljava/security/Principal;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljavax/security/auth/x500/X500Principal;", "name", "Ljava/lang/String;");
    vm.reg_method("Ljavax/security/auth/x500/X500Principal;", "getName", "()Ljava/lang/String;", ACC_PUBLIC, principal_get_name);
    vm.reg_class("Ljava/security/PublicKey;", Some("Ljava/lang/Object;"), &["Ljava/security/Key;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/security/PublicKey;", "encoded", "[B");
    vm.reg_method("Ljava/security/PublicKey;", "getEncoded", "()[B", ACC_PUBLIC, cert_get_encoded);
    vm.reg_class("Ljava/security/Key;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljava/security/Key;", "getEncoded", "()[B", ACC_PUBLIC | ACC_ABSTRACT, cert_get_encoded);
    vm.reg_class("Ljava/security/KeyStore;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/security/KeyStore;", "certMap", "Ljava/util/HashMap;");
    vm.reg_method("Ljava/security/KeyStore;", "getDefaultType", "()Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let s = vm.alloc_string("BKS"); Ok(Val::Ref(s)) });
    let ks_get_instance = |vm: &mut Vm, _a: &[Val]| -> Result<Val, VmError> {
        let o = vm.alloc_obj("Ljava/security/KeyStore;")?;
        let hm = vm.alloc_obj("Ljava/util/HashMap;")?;
        let _ = vm.invoke_virtual(hm, "<init>()V", &[]);
        vm.set_instance_field(o, "certMap", Val::Ref(hm))?;
        Ok(Val::Ref(o))
    };
    vm.reg_method("Ljava/security/KeyStore;", "getInstance", "(Ljava/lang/String;)Ljava/security/KeyStore;", ACC_PUBLIC | ACC_STATIC, ks_get_instance);
    vm.reg_method("Ljava/security/KeyStore;", "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/KeyStore;", ACC_PUBLIC | ACC_STATIC, ks_get_instance);
    vm.reg_method("Ljava/security/KeyStore;", "getInstance", "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/KeyStore;", ACC_PUBLIC | ACC_STATIC, ks_get_instance);
    vm.reg_method("Ljava/security/KeyStore;", "load", "(Ljava/io/InputStream;[C)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/KeyStore;", "load", "(Ljava/io/InputStream;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/KeyStore;", "store", "(Ljava/io/OutputStream;[C)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/KeyStore;", "store", "(Ljava/io/OutputStream;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/KeyStore;", "size", "()I", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        let n = match vm.get_instance_field(r, "certMap") { Ok(Val::Ref(h)) if h != 0 => vm.invoke_virtual(h, "size()I", &[]).map(|v| v.as_int()).unwrap_or(0), _ => 0 };
        Ok(Val::Int(n))
    });
    vm.reg_method("Ljava/security/KeyStore;", "setCertificateEntry", "(Ljava/lang/String;Ljava/security/cert/Certificate;)V", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        if let Ok(Val::Ref(h)) = vm.get_instance_field(r, "certMap") { if h != 0 { let _ = vm.invoke_virtual(h, "put(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[a[1], a[2]]); } }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/security/KeyStore;", "isCertificateEntry", "(Ljava/lang/String;)Z", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        let b = match vm.get_instance_field(r, "certMap") { Ok(Val::Ref(h)) if h != 0 => vm.invoke_virtual(h, "containsKey(Ljava/lang/Object;)Z", &[a[1]]).map(|v| v.as_int() != 0).unwrap_or(false), _ => false };
        Ok(Val::Int(b as i32))
    });
    vm.reg_method("Ljava/security/KeyStore;", "getCertificate", "(Ljava/lang/String;)Ljava/security/cert/Certificate;", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        if let Ok(Val::Ref(h)) = vm.get_instance_field(r, "certMap") { if h != 0 { if let Ok(v) = vm.invoke_virtual(h, "get(Ljava/lang/Object;)Ljava/lang/Object;", &[a[1]]) { return Ok(v); } } }
        Ok(Val::Ref(0))
    });
    vm.reg_method("Ljava/security/KeyStore;", "containsAlias", "(Ljava/lang/String;)Z", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        let b = match vm.get_instance_field(r, "certMap") { Ok(Val::Ref(h)) if h != 0 => vm.invoke_virtual(h, "containsKey(Ljava/lang/Object;)Z", &[a[1]]).map(|v| v.as_int() != 0).unwrap_or(false), _ => false };
        Ok(Val::Int(b as i32))
    });
    vm.reg_method("Ljava/security/KeyStore;", "deleteEntry", "(Ljava/lang/String;)V", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        if let Ok(Val::Ref(h)) = vm.get_instance_field(r, "certMap") { if h != 0 { let _ = vm.invoke_virtual(h, "remove(Ljava/lang/Object;)Ljava/lang/Object;", &[a[1]]); } }
        Ok(Val::Int(0))
    });
    // ---- MessageDigest (SHA-256 / SHA-1 / MD5) ----
    vm.reg_class("Ljava/security/MessageDigest;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/security/MessageDigest;", "alg", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/security/MessageDigest;", "buf", "[B");
    vm.reg_inst_field("Ljava/security/MessageDigest;", "len", "I");
    vm.reg_inst_field("Ljava/security/MessageDigest;", "mdid", "I");
    vm.reg_method("Ljava/security/MessageDigest;", "getInstance", "(Ljava/lang/String;)Ljava/security/MessageDigest;", ACC_PUBLIC | ACC_STATIC, |vm, args| {
        let alg = vm.str_of(args.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default().to_uppercase();
        let o = vm.alloc_obj("Ljava/security/MessageDigest;")?;
        let a = vm.alloc_string(&alg);
        vm.set_instance_field(o, "alg", Val::Ref(a))?;
        let buf = alloc_byte_array(vm, &[])?;
        vm.set_instance_field(o, "buf", Val::Ref(buf))?;
        vm.set_instance_field(o, "len", Val::Int(0))?;
        let id = md_id(vm, o) as i32;
        vm.set_instance_field(o, "mdid", Val::Int(id))?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/security/MessageDigest;", "update", "(B)V", ACC_PUBLIC, |vm, args| { md_append(vm, args[0].as_ref(), &[args[1].as_int() as u8]); Ok(Val::Int(0)) });
    vm.reg_method("Ljava/security/MessageDigest;", "update", "([B)V", ACC_PUBLIC, |vm, args| {
        let bytes = read_byte_array(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
        md_append(vm, args[0].as_ref(), &bytes); Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/security/MessageDigest;", "update", "([BII)V", ACC_PUBLIC, |vm, args| {
        let all = read_byte_array(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
        let off = args.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let len = args.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let end = (off + len).min(all.len());
        if off <= end { md_append(vm, args[0].as_ref(), &all[off..end]); }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/security/MessageDigest;", "update", "(Ljava/nio/ByteBuffer;)V", ACC_PUBLIC, |vm, args| {
        // Read remaining bytes from a ByteBuffer (backing array + position/limit).
        let bb = args.get(1).map(|v| v.as_ref()).unwrap_or(0);
        if bb != 0 {
            let arr = match vm.get_instance_field(bb, "array") { Ok(Val::Ref(a)) if a != 0 => a, _ => 0 };
            let pos = match vm.get_instance_field(bb, "position") { Ok(Val::Int(p)) => p.max(0) as usize, _ => 0 };
            let lim = match vm.get_instance_field(bb, "limit") { Ok(Val::Int(l)) if l > 0 => l as usize, _ => 0 };
            let all = if arr != 0 { read_byte_array(vm, arr) } else { Vec::new() };
            let end = if lim > 0 { lim.min(all.len()) } else { all.len() };
            if pos < end { md_append(vm, args[0].as_ref(), &all[pos..end]); }
            let _ = vm.set_instance_field(bb, "position", Val::Int(end as i32));
        }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/security/MessageDigest;", "digest", "()[B", ACC_PUBLIC, |vm, args| {
        let r = args[0].as_ref();
        let alg = match vm.get_instance_field(r, "alg") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
        let data = md_bytes(vm, r);
        let out = match alg.as_str() {
            "SHA-256" | "SHA256" => sha256(&data).to_vec(),
            "MD5" => md5(&data).to_vec(),
            "SHA-1" | "SHA1" => sha1(&data).to_vec(),
            _ => sha256(&data).to_vec(),
        };
        let empty = alloc_byte_array(vm, &[])?;
        let _ = vm.set_instance_field(r, "buf", Val::Ref(empty));
        let _ = vm.set_instance_field(r, "len", Val::Int(0));
        let ba = alloc_byte_array(vm, &out)?;
        Ok(Val::Ref(ba))
    });
    vm.reg_method("Ljava/security/MessageDigest;", "digest", "([B)[B", ACC_PUBLIC, |vm, args| {
        let bytes = read_byte_array(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
        md_append(vm, args[0].as_ref(), &bytes);
        let r = args[0].as_ref();
        let alg = match vm.get_instance_field(r, "alg") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() };
        let data = md_bytes(vm, r);
        let out = match alg.as_str() {
            "SHA-256" | "SHA256" => sha256(&data).to_vec(),
            "MD5" => md5(&data).to_vec(),
            "SHA-1" | "SHA1" => sha1(&data).to_vec(),
            _ => sha256(&data).to_vec(),
        };
        let empty = alloc_byte_array(vm, &[])?;
        let _ = vm.set_instance_field(r, "buf", Val::Ref(empty));
        let _ = vm.set_instance_field(r, "len", Val::Int(0));
        let ba = alloc_byte_array(vm, &out)?;
        Ok(Val::Ref(ba))
    });
    vm.reg_method("Ljava/security/MessageDigest;", "reset", "()V", ACC_PUBLIC, |vm, args| {
        let r = args[0].as_ref();
        let id = md_id(vm, r);
        vm.md_table[id].clear();
        let empty = alloc_byte_array(vm, &[])?;
        let _ = vm.set_instance_field(r, "buf", Val::Ref(empty));
        let _ = vm.set_instance_field(r, "len", Val::Int(0));
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/security/MessageDigest;", "isEqual", "([B[B)Z", ACC_PUBLIC | ACC_STATIC, |vm, args| {
        let a = read_byte_array(vm, args.get(0).map(|v| v.as_ref()).unwrap_or(0));
        let b = read_byte_array(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
        Ok(Val::Int(if a == b { 1 } else { 0 }))
    });
    vm.reg_class("Ljava/security/NoSuchAlgorithmException;", Some("Ljava/security/GeneralSecurityException;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/security/NoSuchAlgorithmException;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
    vm.reg_class("Ljava/security/GeneralSecurityException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);
    for ctor in ["(Ljava/lang/String;)V", "(Ljava/lang/String;Ljava/lang/Throwable;)V", "(Ljava/lang/Throwable;)V"] {
        vm.reg_method("Ljava/security/GeneralSecurityException;", "<init>", ctor, ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
    }
    vm.reg_class("Ljava/security/SignatureException;", Some("Ljava/security/GeneralSecurityException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/security/InvalidKeyException;", Some("Ljava/security/GeneralSecurityException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/security/DigestException;", Some("Ljava/security/GeneralSecurityException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/security/InvalidParameterException;", Some("Ljava/lang/IllegalArgumentException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/security/InvalidAlgorithmParameterException;", Some("Ljava/security/GeneralSecurityException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/security/KeyManagementException;", Some("Ljava/security/GeneralSecurityException;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/security/ProviderException;", Some("Ljava/lang/RuntimeException;"), &[], ACC_PUBLIC);
    for c in ["Ljava/security/DigestException;", "Ljava/security/InvalidParameterException;", "Ljava/security/InvalidAlgorithmParameterException;", "Ljava/security/KeyManagementException;", "Ljava/security/ProviderException;"] {
        for ctor in ["()V", "(Ljava/lang/String;)V", "(Ljava/lang/String;Ljava/lang/Throwable;)V", "(Ljava/lang/Throwable;)V"] {
            vm.reg_method(c, "<init>", ctor, ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
        }
    }
    // ---- java.security.Provider / Security ----
    vm.reg_class("Ljava/security/Provider;", Some("Ljava/util/Properties;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljava/security/Provider;", "name", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/security/Provider;", "info", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/security/Provider;", "version", "D");
    vm.reg_inst_field("Ljava/security/Provider;", "provId", "I");
    vm.reg_method("Ljava/security/Provider;", "<init>", "(Ljava/lang/String;DLjava/lang/String;)V", ACC_PUBLIC, |vm, args| {
        let r = args[0].as_ref();
        let nm = args.get(1).copied().unwrap_or(Val::Ref(0));
        vm.set_instance_field(r, "name", nm)?;
        vm.set_instance_field(r, "info", args.get(3).copied().unwrap_or(Val::Ref(0)))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/security/Security;", "getProviders", "()[Ljava/security/Provider;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let arr = vm.alloc_array("[Ljava/security/Provider;", 0, Val::Ref(0))?;
        Ok(Val::Ref(arr))
    });
    vm.reg_method("Ljava/security/Security;", "getProviders", "(Ljava/lang/String;)[Ljava/security/Provider;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let arr = vm.alloc_array("[Ljava/security/Provider;", 0, Val::Ref(0))?;
        Ok(Val::Ref(arr))
    });
    vm.reg_method("Ljava/security/Security;", "insertProviderAt", "(Ljava/security/Provider;I)I", ACC_PUBLIC | ACC_STATIC, |_vm, _args| Ok(Val::Int(-1)));
    vm.reg_method("Ljava/security/Security;", "removeProvider", "(Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, noop);
    vm.reg_method("Ljava/security/Security;", "getAlgorithmProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, |vm, _args| Ok(Val::Ref(0)));
    vm.reg_method("Ljava/security/Security;", "setProperty", "(Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, noop);
    // ---- KeyPair / KeyFactory / KeyPairGenerator / Signature / AlgorithmParameters ----
    vm.reg_class("Ljava/security/KeyPair;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/security/KeyPair;", "publicKey", "Ljava/security/PublicKey;");
    vm.reg_inst_field("Ljava/security/KeyPair;", "privateKey", "Ljava/security/PrivateKey;");
    vm.reg_method("Ljava/security/KeyPair;", "<init>", "(Ljava/security/PublicKey;Ljava/security/PrivateKey;)V", ACC_PUBLIC, |vm, args| {
        let r = args[0].as_ref();
        vm.set_instance_field(r, "publicKey", args.get(1).copied().unwrap_or(Val::Ref(0)))?;
        vm.set_instance_field(r, "privateKey", args.get(2).copied().unwrap_or(Val::Ref(0)))?;
        Ok(Val::Int(0))
    });
    vm.reg_class("Ljava/security/PrivateKey;", Some("Ljava/lang/Object;"), &["Ljava/security/Key;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/security/KeyFactory;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/security/KeyFactory;", "algorithm", "Ljava/lang/String;");
    for sig in ["(Ljava/lang/String;)Ljava/security/KeyFactory;", "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/KeyFactory;", "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/KeyFactory;"] {
        vm.reg_method("Ljava/security/KeyFactory;", "getInstance", sig, ACC_PUBLIC | ACC_STATIC, |vm, args| {
            let o = vm.alloc_obj("Ljava/security/KeyFactory;")?;
            let alg = args.get(0).copied().unwrap_or(Val::Ref(0));
            vm.set_instance_field(o, "algorithm", alg)?;
            Ok(Val::Ref(o))
        });
    }
    vm.reg_class("Ljava/security/KeyPairGenerator;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/security/KeyPairGenerator;", "algorithm", "Ljava/lang/String;");
    for sig in ["(Ljava/lang/String;)Ljava/security/KeyPairGenerator;", "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/KeyPairGenerator;", "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/KeyPairGenerator;"] {
        vm.reg_method("Ljava/security/KeyPairGenerator;", "getInstance", sig, ACC_PUBLIC | ACC_STATIC, |vm, args| {
            let o = vm.alloc_obj("Ljava/security/KeyPairGenerator;")?;
            let alg = args.get(0).copied().unwrap_or(Val::Ref(0));
            vm.set_instance_field(o, "algorithm", alg)?;
            Ok(Val::Ref(o))
        });
    }
    vm.reg_class("Ljava/security/Signature;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/security/Signature;", "algorithm", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/security/Signature;", "provider", "Ljava/security/Provider;");
    for sig in ["(Ljava/lang/String;)Ljava/security/Signature;", "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/Signature;", "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/Signature;"] {
        vm.reg_method("Ljava/security/Signature;", "getInstance", sig, ACC_PUBLIC | ACC_STATIC, |vm, args| {
            let o = vm.alloc_obj("Ljava/security/Signature;")?;
            let alg = args.get(0).copied().unwrap_or(Val::Ref(0));
            vm.set_instance_field(o, "algorithm", alg)?;
            Ok(Val::Ref(o))
        });
    }
    vm.reg_class("Ljava/security/AlgorithmParameters;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    // JCA SPI base classes and the exception/parameter types real APKs link
    // against (BouncyCastle, Conscrypt, OkHttp keystore code). They are plain
    // abstract classes in the JDK; register them so the VM does not fail with
    // "class not found" when an app's provider classes extend them.
    for spi in ["KeyFactorySpi", "KeyPairGeneratorSpi", "SignatureSpi", "MessageDigestSpi",
                "AlgorithmParametersSpi", "AlgorithmParameterGeneratorSpi", "KeyStoreSpi",
                "SecureRandomSpi"] {
        let d = alloc::format!("Ljava/security/{};", spi);
        vm.reg_class(&d, Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    }
    vm.reg_class("Ljava/security/KeyStore$LoadStoreParameter;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/security/KeyStore$ProtectionParameter;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/security/KeyStore$PasswordProtection;", Some("Ljava/lang/Object;"), &["Ljava/security/KeyStore$ProtectionParameter;"], ACC_PUBLIC);
    vm.reg_class("Ljava/security/KeyStore$CallbackHandlerProtection;", Some("Ljava/lang/Object;"), &["Ljava/security/KeyStore$ProtectionParameter;"], ACC_PUBLIC);
    vm.reg_class("Ljava/security/Provider$Service;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/security/KeyStoreException;", Some("Ljava/security/GeneralSecurityException;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/security/KeyStoreException;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/KeyStoreException;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
    vm.reg_class("Ljava/security/UnrecoverableKeyException;", Some("Ljava/security/GeneralSecurityException;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/security/UnrecoverableKeyException;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/UnrecoverableKeyException;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
    vm.reg_class("Ljava/security/NoSuchProviderException;", Some("Ljava/security/GeneralSecurityException;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/security/NoSuchProviderException;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/NoSuchProviderException;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
    vm.reg_class("Ljava/security/AccessControlException;", Some("Ljava/lang/SecurityException;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/security/AccessControlException;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/AccessControlException;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, crate::javautil::native_throwable_init_msg_pub);
    vm.reg_class("Ljava/security/PrivilegedActionException;", Some("Ljava/lang/Exception;"), &[], ACC_PUBLIC);

    vm.reg_class("Ljava/security/SecureRandom;", Some("Ljava/util/Random;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/security/SecureRandom;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/SecureRandom;", "<init>", "(Ljava/security/SecureRandomSpi;Ljava/security/Provider;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/SecureRandom;", "getInstance", "(Ljava/lang/String;)Ljava/security/SecureRandom;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let o = vm.alloc_obj("Ljava/security/SecureRandom;")?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljava/security/SecureRandom;", "getInstance", "(Ljava/lang/String;Ljava/security/Provider;)Ljava/security/SecureRandom;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let o = vm.alloc_obj("Ljava/security/SecureRandom;")?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljava/security/SecureRandom;", "getSeed", "(I)[B", ACC_PUBLIC | ACC_STATIC, |vm, a| { let n = a.get(0).map(|v| v.as_int()).unwrap_or(0).max(0) as usize; let arr = vm.alloc_array("[B", n, Val::Int(0))?; Ok(Val::Ref(arr)) });
    vm.reg_method("Ljava/security/SecureRandom;", "generateSeed", "(I)[B", ACC_PUBLIC, |vm, a| { let n = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize; let arr = vm.alloc_array("[B", n, Val::Int(0))?; Ok(Val::Ref(arr)) });
    vm.reg_method("Ljava/security/SecureRandom;", "setSeed", "([B)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/SecureRandom;", "getAlgorithm", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _a| { let s = vm.alloc_string("SHA1PRNG"); Ok(Val::Ref(s)) });
    vm.reg_method("Ljava/security/SecureRandom;", "getInstanceStrong", "()Ljava/security/SecureRandom;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let o = vm.alloc_obj("Ljava/security/SecureRandom;")?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljava/security/SecureRandom;", "nextBytes", "([B)V", ACC_PUBLIC, secure_random_next_bytes);
    vm.reg_class("Ljavax/crypto/KeyGenerator;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljavax/crypto/KeyGenerator;", "algorithm", "Ljava/lang/String;");
    vm.reg_inst_field("Ljavax/crypto/KeyGenerator;", "keySize", "I");
    vm.reg_method("Ljavax/crypto/KeyGenerator;", "getInstance", "(Ljava/lang/String;)Ljavax/crypto/KeyGenerator;", ACC_PUBLIC | ACC_STATIC, |vm, a| { let o = vm.alloc_obj("Ljavax/crypto/KeyGenerator;")?; let alg = str_arg(vm, a, 0); let s = vm.alloc_string(&alg); vm.set_instance_field(o, "algorithm", Val::Ref(s))?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljavax/crypto/KeyGenerator;", "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/crypto/KeyGenerator;", ACC_PUBLIC | ACC_STATIC, |vm, a| { let o = vm.alloc_obj("Ljavax/crypto/KeyGenerator;")?; let alg = str_arg(vm, a, 0); let s = vm.alloc_string(&alg); vm.set_instance_field(o, "algorithm", Val::Ref(s))?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljavax/crypto/KeyGenerator;", "init", "(I)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(a[0].as_ref(), "keySize", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(0)))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljavax/crypto/KeyGenerator;", "init", "(ILjava/security/SecureRandom;)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(a[0].as_ref(), "keySize", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(0)))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljavax/crypto/KeyGenerator;", "generateKey", "()Ljavax/crypto/SecretKey;", ACC_PUBLIC, |vm, a| { let o = vm.alloc_obj("Ljavax/crypto/spec/SecretKeySpec;")?; let alg = vm.get_instance_field(a[0].as_ref(), "algorithm").unwrap_or(Val::Ref(0)); let _ = vm.set_instance_field(o, "algorithm", alg); let bs = vm.alloc_array("[B", 16, Val::Int(0))?; let _ = vm.set_instance_field(o, "key", Val::Ref(bs)); Ok(Val::Ref(o)) });
    vm.reg_method("Ljavax/crypto/KeyGenerator;", "getAlgorithm", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| vm.get_instance_field(a[0].as_ref(), "algorithm"));
    vm.reg_class("Ljavax/crypto/SecretKey;", Some("Ljava/lang/Object;"), &["Ljava/security/Key;", "Ljava/io/Serializable;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_method("Ljavax/crypto/SecretKey;", "getAlgorithm", "()Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, net_abstract);
    vm.reg_method("Ljavax/crypto/SecretKey;", "getFormat", "()Ljava/lang/String;", ACC_PUBLIC | ACC_ABSTRACT, net_abstract);
    vm.reg_method("Ljavax/crypto/SecretKey;", "getEncoded", "()[B", ACC_PUBLIC | ACC_ABSTRACT, net_abstract);
    vm.reg_class("Ljavax/crypto/spec/SecretKeySpec;", Some("Ljava/lang/Object;"), &["Ljavax/crypto/SecretKey;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljavax/crypto/spec/SecretKeySpec;", "algorithm", "Ljava/lang/String;");
    vm.reg_inst_field("Ljavax/crypto/spec/SecretKeySpec;", "key", "[B");
    vm.reg_method("Ljavax/crypto/spec/SecretKeySpec;", "<init>", "([BLjava/lang/String;)V", ACC_PUBLIC, |vm, a| { let r = a[0].as_ref(); vm.set_instance_field(r, "key", a.get(1).copied().unwrap_or(Val::Ref(0)))?; vm.set_instance_field(r, "algorithm", a.get(2).copied().unwrap_or(Val::Ref(0)))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljavax/crypto/spec/SecretKeySpec;", "getEncoded", "()[B", ACC_PUBLIC, |vm, a| vm.get_instance_field(a[0].as_ref(), "key"));
    vm.reg_method("Ljavax/crypto/spec/SecretKeySpec;", "getAlgorithm", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| vm.get_instance_field(a[0].as_ref(), "algorithm"));
    vm.reg_method("Ljavax/crypto/spec/SecretKeySpec;", "getFormat", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _a| { let s = vm.alloc_string("RAW"); Ok(Val::Ref(s)) });
    vm.reg_class("Ljavax/crypto/Cipher;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_inst_field("Ljavax/crypto/Cipher;", "transformation", "Ljava/lang/String;");
    vm.reg_method("Ljavax/crypto/Cipher;", "getInstance", "(Ljava/lang/String;)Ljavax/crypto/Cipher;", ACC_PUBLIC | ACC_STATIC, |vm, a| { let o = vm.alloc_obj("Ljavax/crypto/Cipher;")?; let t = str_arg(vm, a, 0); let s = vm.alloc_string(&t); vm.set_instance_field(o, "transformation", Val::Ref(s))?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljavax/crypto/Cipher;", "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/crypto/Cipher;", ACC_PUBLIC | ACC_STATIC, |vm, a| { let o = vm.alloc_obj("Ljavax/crypto/Cipher;")?; let t = str_arg(vm, a, 0); let s = vm.alloc_string(&t); vm.set_instance_field(o, "transformation", Val::Ref(s))?; Ok(Val::Ref(o)) });
    vm.reg_method("Ljavax/crypto/Cipher;", "init", "(ILjava/security/Key;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/crypto/Cipher;", "init", "(ILjava/security/Key;Ljava/security/SecureRandom;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/crypto/Cipher;", "init", "(ILjava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/crypto/Cipher;", "init", "(ILjava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;Ljava/security/SecureRandom;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljavax/crypto/Cipher;", "getAlgorithm", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| vm.get_instance_field(a[0].as_ref(), "transformation"));
    vm.reg_class("Ljava/security/Key;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);

    // ---- ProxySelector ----
    vm.reg_class("Ljava/net/ProxySelector;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/net/ProxySelector;", "getDefault", "()Ljava/net/ProxySelector;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let o = vm.alloc_obj("Ljava/net/ProxySelector;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljava/net/ProxySelector;", "select", "(Ljava/net/URI;)Ljava/util/List;", ACC_PUBLIC, |vm, _args| {
        // Direct connection only: return [Proxy.NO_PROXY].
        let np = vm.get_static_field("Ljava/net/Proxy;", "NO_PROXY").unwrap_or(Val::Ref(0));
        let np = if np.as_ref() == 0 {
            // Fallback: build a DIRECT Proxy directly.
            let o = vm.alloc_obj("Ljava/net/Proxy;")?;
            let direct = vm.get_static_field("Ljava/net/Proxy$Type;", "DIRECT").unwrap_or(Val::Ref(0));
            vm.set_instance_field(o, "type", direct)?;
            vm.set_instance_field(o, "address", Val::Ref(0))?;
            Val::Ref(o)
        } else { np };
        let list = vm.alloc_obj("Ljava/util/ArrayList;")?;
        let _ = vm.invoke_virtual(list, "<init>()V", &[]);
        let _ = vm.invoke_virtual(list, "add(Ljava/lang/Object;)Z", &[np]);
        Ok(Val::Ref(list))
    });
    vm.reg_method("Ljava/net/ProxySelector;", "connectFailed", "(Ljava/net/URI;Ljava/net/SocketAddress;Ljava/io/IOException;)V", ACC_PUBLIC, noop);

    // ---- URL / URI / encoders ----
    vm.reg_class("Ljava/net/URL;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/net/URL;", "spec", "Ljava/lang/String;");
    vm.reg_method("Ljava/net/URL;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, url_init);
    vm.reg_method("Ljava/net/URL;", "<init>", "(Ljava/lang/String;Ljava/lang/String;ILjava/lang/String;)V", ACC_PUBLIC, url_init_parts);
    vm.reg_method("Ljava/net/URL;", "<init>", "(Ljava/net/URL;Ljava/lang/String;)V", ACC_PUBLIC, url_init_relative);
    vm.reg_method("Ljava/net/URL;", "<init>", "(Ljava/net/URL;Ljava/lang/String;Ljava/net/URLStreamHandler;)V", ACC_PUBLIC, url_init_relative);
    vm.reg_method("Ljava/net/URL;", "getHost", "()Ljava/lang/String;", ACC_PUBLIC, url_get_host);
    vm.reg_method("Ljava/net/URL;", "getPort", "()I", ACC_PUBLIC, url_get_port);
    vm.reg_method("Ljava/net/URL;", "getDefaultPort", "()I", ACC_PUBLIC, url_get_default_port);
    vm.reg_method("Ljava/net/URL;", "getPath", "()Ljava/lang/String;", ACC_PUBLIC, url_get_path);
    vm.reg_method("Ljava/net/URL;", "getQuery", "()Ljava/lang/String;", ACC_PUBLIC, url_get_query);
    vm.reg_method("Ljava/net/URL;", "getRef", "()Ljava/lang/String;", ACC_PUBLIC, url_get_ref);
    vm.reg_method("Ljava/net/URL;", "getAuthority", "()Ljava/lang/String;", ACC_PUBLIC, |vm, args| { let spec = url_spec(vm, ref_arg(args, 0)); let auth = url_after_scheme(&spec).split('/').next().unwrap_or("").to_string(); let sr = vm.alloc_string(&auth); Ok(Val::Ref(sr)) });
    vm.reg_method("Ljava/net/URL;", "getUserInfo", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _a| { let s = vm.alloc_string(""); Ok(Val::Ref(s)) });
    vm.reg_method("Ljava/net/URL;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, |vm, args| { let a = url_spec(vm, ref_arg(args, 0)); let b = url_spec(vm, ref_arg(args, 1)); Ok(Val::Int(if a == b { 1 } else { 0 })) });
    vm.reg_method("Ljava/net/URL;", "hashCode", "()I", ACC_PUBLIC, |vm, args| { let a = url_spec(vm, ref_arg(args, 0)); let mut h: i32 = 0; for c in a.chars() { h = h.wrapping_mul(31).wrapping_add(c as i32); } Ok(Val::Int(h)) });
    vm.reg_method("Ljava/net/URL;", "sameFile", "(Ljava/net/URL;)Z", ACC_PUBLIC, |vm, args| { let a = url_spec(vm, ref_arg(args, 0)); let b = url_spec(vm, ref_arg(args, 1)); Ok(Val::Int(if a == b { 1 } else { 0 })) });
    vm.reg_method("Ljava/net/URL;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, url_to_string);
    vm.reg_method("Ljava/net/URL;", "toExternalForm", "()Ljava/lang/String;", ACC_PUBLIC, url_to_string);
    vm.reg_method("Ljava/net/URL;", "getProtocol", "()Ljava/lang/String;", ACC_PUBLIC, url_get_protocol);
    vm.reg_method("Ljava/net/URL;", "getFile", "()Ljava/lang/String;", ACC_PUBLIC, url_get_file);
    vm.reg_method("Ljava/net/URL;", "toURI", "()Ljava/net/URI;", ACC_PUBLIC, url_to_uri);
    vm.reg_method("Ljava/net/URL;", "openStream", "()Ljava/io/InputStream;", ACC_PUBLIC, url_open_stream);
    vm.reg_method("Ljava/net/URL;", "openConnection", "()Ljava/net/URLConnection;", ACC_PUBLIC, url_open_connection);
    vm.reg_class("Ljava/net/URI;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/net/URI;", "spec", "Ljava/lang/String;");
    vm.reg_method("Ljava/net/URI;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, uri_init);
    vm.reg_method("Ljava/net/URI;", "create", "(Ljava/lang/String;)Ljava/net/URI;", ACC_PUBLIC | ACC_STATIC, uri_create);
    vm.reg_method("Ljava/net/URI;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, uri_to_string);
    vm.reg_method("Ljava/net/URI;", "getScheme", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_scheme);
    vm.reg_method("Ljava/net/URI;", "getHost", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_host);
    vm.reg_method("Ljava/net/URI;", "getPath", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_path);
    vm.reg_method("Ljava/net/URI;", "getQuery", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_query);
    vm.reg_method("Ljava/net/URI;", "getFragment", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_fragment);
    vm.reg_method("Ljava/net/URI;", "getPort", "()I", ACC_PUBLIC, uri_get_port);
    vm.reg_method("Ljava/net/URI;", "getRawPath", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_path);
    vm.reg_method("Ljava/net/URI;", "getSchemeSpecificPart", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_scheme_specific_part);
    vm.reg_method("Ljava/net/URI;", "getRawSchemeSpecificPart", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_scheme_specific_part);
    vm.reg_method("Ljava/net/URI;", "toURL", "()Ljava/net/URL;", ACC_PUBLIC, uri_to_url);
    vm.reg_method("Ljava/net/URI;", "normalize", "()Ljava/net/URI;", ACC_PUBLIC, uri_normalize);
    vm.reg_method("Ljava/net/URI;", "parseServerAuthority", "()Ljava/net/URI;", ACC_PUBLIC, |vm, args| Ok(Val::Ref(ref_arg(args, 0))));
    vm.reg_method("Ljava/net/URI;", "toASCIIString", "()Ljava/lang/String;", ACC_PUBLIC, uri_to_string);
    vm.reg_method("Ljava/net/URI;", "getRawQuery", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_query);
    vm.reg_method("Ljava/net/URI;", "getRawFragment", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_fragment);
    vm.reg_method("Ljava/net/URI;", "getUserInfo", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(vm.alloc_string(""))));
    vm.reg_method("Ljava/net/URI;", "getAuthority", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_authority);
    vm.reg_method("Ljava/net/URI;", "getRawAuthority", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_authority);
    vm.reg_method("Ljava/net/URI;", "getRawAuthority", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_host);
    vm.reg_method("Ljava/net/URI;", "isAbsolute", "()Z", ACC_PUBLIC, true_v);
    vm.reg_method("Ljava/net/URI;", "isOpaque", "()Z", ACC_PUBLIC, false_v);
    vm.reg_method("Ljava/net/URI;", "toASCIIString", "()Ljava/lang/String;", ACC_PUBLIC, uri_to_string);
    vm.reg_method("Ljava/net/URI;", "normalize", "()Ljava/net/URI;", ACC_PUBLIC, uri_normalize);
    vm.reg_method("Ljava/net/URI;", "resolve", "(Ljava/lang/String;)Ljava/net/URI;", ACC_PUBLIC, uri_resolve);
    vm.reg_method("Ljava/net/URI;", "resolve", "(Ljava/net/URI;)Ljava/net/URI;", ACC_PUBLIC, uri_resolve);
    vm.reg_method("Ljava/net/URI;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, uri_equals);
    vm.reg_method("Ljava/net/URI;", "hashCode", "()I", ACC_PUBLIC, uri_hash);
    vm.reg_method("Ljava/net/URI;", "toURL", "()Ljava/net/URL;", ACC_PUBLIC, uri_to_url);
    vm.reg_class("Ljava/net/IDN;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/net/IDN;", "toASCII", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, |vm, args| {
        let s = str_arg(vm, args, 0);
        let r = vm.alloc_string(&s); Ok(Val::Ref(r))
    });
    vm.reg_method("Ljava/net/IDN;", "toUnicode", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, |vm, args| {
        let s = str_arg(vm, args, 0);
        let r = vm.alloc_string(&s); Ok(Val::Ref(r))
    });
    vm.reg_class("Ljava/net/URLEncoder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/net/URLEncoder;", "encode", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, url_encode);
    vm.reg_method("Ljava/net/URLEncoder;", "encode", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, url_encode);
    vm.reg_class("Ljava/net/URLDecoder;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/net/URLDecoder;", "decode", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, url_decode);
    vm.reg_method("Ljava/net/URLDecoder;", "decode", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, url_decode);

    // ---- HttpURLConnection / URLConnection stubs (not host-backed yet) ----
    vm.reg_class("Ljava/net/URLConnection;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/net/URLConnection;", "setUseCaches", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/URLConnection;", "setRequestProperty", "(Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_inst_field("Ljava/net/URLConnection;", "readTimeout", "I");
    vm.reg_inst_field("Ljava/net/URLConnection;", "connectTimeout", "I");
    vm.reg_method("Ljava/net/URLConnection;", "setReadTimeout", "(I)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(a[0].as_ref(), "readTimeout", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(0)))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/net/URLConnection;", "setConnectTimeout", "(I)V", ACC_PUBLIC, |vm, a| { vm.set_instance_field(a[0].as_ref(), "connectTimeout", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(0)))?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/net/URLConnection;", "getReadTimeout", "()I", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "readTimeout").unwrap_or(Val::Int(0))));
    vm.reg_method("Ljava/net/URLConnection;", "getConnectTimeout", "()I", ACC_PUBLIC, |vm, a| Ok(vm.get_instance_field(a[0].as_ref(), "connectTimeout").unwrap_or(Val::Int(0))));
    vm.reg_method("Ljava/net/URLConnection;", "getURL", "()Ljava/net/URL;", ACC_PUBLIC, |vm, a| vm.get_instance_field(a[0].as_ref(), "urlSpec"));
    vm.reg_method("Ljava/net/URLConnection;", "getDoInput", "()Z", ACC_PUBLIC, true_v);
    vm.reg_method("Ljava/net/URLConnection;", "getDoOutput", "()Z", ACC_PUBLIC, false_v);
    vm.reg_method("Ljava/net/URLConnection;", "getUseCaches", "()Z", ACC_PUBLIC, false_v);
    vm.reg_method("Ljava/net/URLConnection;", "setDefaultUseCaches", "(Z)V", ACC_PUBLIC | ACC_STATIC, noop);
    vm.reg_method("Ljava/net/URLConnection;", "setDoOutput", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/URLConnection;", "setDoInput", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/URLConnection;", "getInputStream", "()Ljava/io/InputStream;", ACC_PUBLIC, |vm, _args| {
        let o = vm.alloc_obj("Ljava/net/SocketInputStream;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_inst_field("Ljava/net/URLConnection;", "urlSpec", "Ljava/net/URL;");
    vm.reg_inst_field("Ljava/net/URLConnection;", "body", "Ljava/io/ByteArrayOutputStream;");
    vm.reg_inst_field("Ljava/net/HttpURLConnection;", "responseMessage", "Ljava/lang/String;");
    vm.reg_method("Ljava/net/URLConnection;", "connect", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/URLConnection;", "getOutputStream", "()Ljava/io/OutputStream;", ACC_PUBLIC, url_get_output_stream);
    vm.reg_method("Ljava/net/URLConnection;", "addRequestProperty", "(Ljava/lang/String;Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/URLConnection;", "getRequestProperty", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(0)));
    vm.reg_method("Ljava/net/URLConnection;", "getHeaderField", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC, |vm, _a| Ok(Val::Ref(0)));
    vm.reg_method("Ljava/net/URLConnection;", "getHeaderFields", "()Ljava/util/Map;", ACC_PUBLIC, |vm, _a| { let m = vm.alloc_obj("Ljava/util/HashMap;")?; vm.invoke_virtual(m, "<init>()V", &[])?; Ok(Val::Ref(m)) });
    vm.reg_method("Ljava/net/URLConnection;", "getContentLength", "()I", ACC_PUBLIC, |_vm, _a| Ok(Val::Int(-1)));
    vm.reg_method("Ljava/net/URLConnection;", "getContentLengthLong", "()J", ACC_PUBLIC, |_vm, _a| Ok(Val::Long(-1)));
    vm.reg_method("Ljava/net/URLConnection;", "getLastModified", "()J", ACC_PUBLIC, |_vm, _a| Ok(Val::Long(0)));
    vm.reg_method("Ljava/net/URLConnection;", "guessContentTypeFromName", "(Ljava/lang/String;)Ljava/lang/String;", ACC_PUBLIC | ACC_STATIC, |vm, _a| { let s = vm.alloc_string("application/octet-stream"); Ok(Val::Ref(s)) });
    vm.reg_class("Ljava/net/HttpURLConnection;", Some("Ljava/net/URLConnection;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/net/HttpURLConnection;", "disconnect", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/HttpURLConnection;", "setRequestMethod", "(Ljava/lang/String;)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/HttpURLConnection;", "getResponseCode", "()I", ACC_PUBLIC, http_get_response_code);
    vm.reg_method("Ljava/net/HttpURLConnection;", "getResponseMessage", "()Ljava/lang/String;", ACC_PUBLIC, http_get_response_message);
    vm.reg_method("Ljava/net/HttpURLConnection;", "getErrorStream", "()Ljava/io/InputStream;", ACC_PUBLIC, http_empty_stream);
    vm.reg_method("Ljava/net/HttpURLConnection;", "setInstanceFollowRedirects", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/HttpURLConnection;", "setChunkedStreamingMode", "(I)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/HttpURLConnection;", "setFixedLengthStreamingMode", "(I)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/HttpURLConnection;", "setFixedLengthStreamingMode", "(J)V", ACC_PUBLIC, noop);
}

/// Register `android.net.ssl.SSLSockets` and `android.security.NetworkSecurityPolicy`
/// used by OkHttp's Android platform adapter.
pub fn register_android_net(vm: &mut Vm) {
    vm.reg_class("Landroid/security/NetworkSecurityPolicy;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Landroid/security/NetworkSecurityPolicy;", "getInstance", "()Landroid/security/NetworkSecurityPolicy;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let o = vm.alloc_obj("Landroid/security/NetworkSecurityPolicy;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Landroid/security/NetworkSecurityPolicy;", "isCleartextTrafficPermitted", "(Ljava/lang/String;)Z", ACC_PUBLIC, true_v);
    vm.reg_method("Landroid/security/NetworkSecurityPolicy;", "isCleartextTrafficPermitted", "()Z", ACC_PUBLIC, true_v);
    vm.reg_class("Landroid/net/ssl/SSLSockets;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Landroid/net/ssl/SSLSockets;", "isSupportedSocket", "(Ljavax/net/ssl/SSLSocket;)Z", ACC_PUBLIC | ACC_STATIC, true_v);
    vm.reg_method("Landroid/net/ssl/SSLSockets;", "setUseSessionTickets", "(Ljavax/net/ssl/SSLSocket;Z)V", ACC_PUBLIC | ACC_STATIC, noop);
    vm.reg_class("Landroid/net/ssl/SSLSockets$SSLParametersUtils;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Landroid/net/ssl/SSLSockets$SSLParametersUtils;", "setApplicationProtocols", "(Ljavax/net/ssl/SSLParameters;[Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC, noop);
}

fn uri_spec(vm: &Vm, r: u32) -> String {
    match vm.get_instance_field(r, "spec") { Ok(Val::Ref(s)) if s != 0 => vm.str_of(s).map(String::from).unwrap_or_default(), _ => String::new() }
}
fn uri_after_scheme(spec: &str) -> &str { spec.splitn(2, "://").nth(1).unwrap_or("") }
fn uri_get_authority(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = uri_spec(vm, ref_arg(args, 0));
    let rest = uri_after_scheme(&spec);
    let auth = rest.split('/').next().unwrap_or("");
    let auth = auth.split('?').next().unwrap_or("").split('#').next().unwrap_or("");
    let sr = vm.alloc_string(auth); Ok(Val::Ref(sr))
}
fn uri_normalize(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let r = ref_arg(args, 0);
    let spec = uri_spec(vm, r);
    let (base, suffix) = match spec.find(['?', '#']) { Some(i) => (&spec[..i], &spec[i..]), None => (spec.as_str(), "") };
    let scheme_end = base.find("://").map(|i| i + 3);
    let (prefix, path) = match scheme_end { Some(i) => (&base[..i], &base[i..]), None => ("", base) };
    let mut stack: Vec<&str> = Vec::new();
    let trailing = path.ends_with('/');
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => { stack.pop(); }
            s => stack.push(s),
        }
    }
    let mut out = String::from(prefix);
    if path.starts_with('/') { out.push('/'); }
    out.push_str(&stack.join("/"));
    if trailing && !out.ends_with('/') { out.push('/'); }
    if suffix.is_empty() && out.ends_with('/') && out.len() > 1 && prefix.ends_with("://") && stack.is_empty() { }
    out.push_str(suffix);
    let u = vm.alloc_obj("Ljava/net/URI;")?;
    let sr = vm.alloc_string(&out);
    vm.set_instance_field(u, "spec", Val::Ref(sr))?;
    Ok(Val::Ref(u))
}
fn uri_get_path(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = uri_spec(vm, ref_arg(args, 0));
    let rest = uri_after_scheme(&spec);
    let path = match rest.find('/') { Some(i) => &rest[i..], None => "" };
    let path = path.split('?').next().unwrap_or("").split('#').next().unwrap_or("");
    let sr = vm.alloc_string(path); Ok(Val::Ref(sr))
}
fn uri_get_scheme_specific_part(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = uri_spec(vm, ref_arg(args, 0));
    let ssp = match spec.find(':') { Some(i) => &spec[i + 1..], None => spec.as_str() };
    let sr = vm.alloc_string(ssp); Ok(Val::Ref(sr))
}
fn uri_get_query(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = uri_spec(vm, ref_arg(args, 0));
    let q = match spec.find('?') { Some(i) => &spec[i + 1..], None => "" };
    let q = q.split('#').next().unwrap_or("");
    let sr = vm.alloc_string(q); Ok(Val::Ref(sr))
}
fn uri_get_fragment(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = uri_spec(vm, ref_arg(args, 0));
    let f = match spec.find('#') { Some(i) => &spec[i + 1..], None => "" };
    let sr = vm.alloc_string(f); Ok(Val::Ref(sr))
}
fn uri_get_port(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let spec = uri_spec(vm, ref_arg(args, 0));
    let rest = uri_after_scheme(&spec);
    let auth = rest.split('/').next().unwrap_or("");
    let port = match auth.rfind(':') { Some(i) => auth[i + 1..].parse::<i32>().unwrap_or(-1), None => -1 };
    Ok(Val::Int(port))
}
fn uri_resolve(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let base = uri_spec(vm, ref_arg(args, 0));
    let arg1 = args.get(1).copied().unwrap_or(Val::Ref(0));
    let rel = if arg1.as_ref() != 0 {
        let cls = vm.class_of(arg1.as_ref()).map(String::from).unwrap_or_default();
        if cls == "Ljava/net/URI;" { uri_spec(vm, arg1.as_ref()) } else { str_arg(vm, args, 1) }
    } else { String::new() };
    let resolved_raw = if rel.contains("://") {
        rel
    } else {
        let scheme = base.split(':').next().unwrap_or("http");
        let rest = uri_after_scheme(&base);
        let auth = rest.split('/').next().unwrap_or("");
        let rest_no_frag = rest.split('#').next().unwrap_or(rest);
        if rel.starts_with('/') { alloc::format!("{}://{}{}", scheme, auth, rel) }
        else {
            let path = match rest_no_frag.find('/') { Some(i) => &rest_no_frag[i..], None => "/" };
            let dir = match path.rfind('/') { Some(i) => &path[..=i], None => "/" };
            alloc::format!("{}://{}{}{}", scheme, auth, dir, rel)
        }
    };
    // Normalize "." and ".." segments per RFC 3986 section 5.2.4. Keep the
    // scheme + authority intact; only the path portion is normalized.
    let (base_part, suffix) = match resolved_raw.find(['?', '#']) { Some(i) => (&resolved_raw[..i], &resolved_raw[i..]), None => (resolved_raw.as_str(), "") };
    let (prefix, path_part) = if let Some(i) = base_part.find("://") {
        let after = i + 3;
        let slash = base_part[after..].find('/').map(|x| after + x).unwrap_or(base_part.len());
        (&base_part[..slash], &base_part[slash..])
    } else {
        ("", base_part)
    };
    let mut stack: Vec<&str> = Vec::new();
    let trailing = path_part.ends_with('/') || path_part.ends_with("/.") || path_part.ends_with("/..");
    for seg in path_part.split('/') {
        match seg {
            "" | "." => {}
            ".." => { stack.pop(); }
            s => stack.push(s),
        }
    }
    let mut out = String::from(prefix);
    if path_part.starts_with('/') { out.push('/'); }
    out.push_str(&stack.join("/"));
    if trailing && !out.ends_with('/') { out.push('/'); }
    out.push_str(suffix);
    let resolved = out;
    let u = vm.alloc_obj("Ljava/net/URI;")?;
    let sr = vm.alloc_string(&resolved);
    vm.set_instance_field(u, "spec", Val::Ref(sr))?;
    Ok(Val::Ref(u))
}
fn uri_equals(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = uri_spec(vm, ref_arg(args, 0));
    let b = uri_spec(vm, args.get(1).map(|v| v.as_ref()).unwrap_or(0));
    Ok(Val::Int(if a == b { 1 } else { 0 }))
}
fn uri_hash(vm: &mut Vm, args: &[Val]) -> Result<Val, VmError> {
    let a = uri_spec(vm, ref_arg(args, 0));
    let mut h: i32 = 0; for c in a.chars() { h = h.wrapping_mul(31).wrapping_add(c as i32); }
    Ok(Val::Int(h))
}

fn ssl_params_get_protocols(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[Ljava/lang/String;", 3, Val::Ref(0))?;
    let a0 = vm.alloc_string("TLSv1.3"); let a1 = vm.alloc_string("TLSv1.2"); let a2 = vm.alloc_string("TLSv1.1");
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        a[0] = Val::Ref(a0); a[1] = Val::Ref(a1); a[2] = Val::Ref(a2);
    }
    Ok(Val::Ref(arr))
}
fn ssl_params_get_cipher_suites(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let arr = vm.alloc_array("[Ljava/lang/String;", 1, Val::Ref(0))?;
    let a0 = vm.alloc_string("TLS_AES_128_GCM_SHA256");
    if let crate::vm::ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        a[0] = Val::Ref(a0);
    }
    Ok(Val::Ref(arr))
}
