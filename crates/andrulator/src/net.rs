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
    let port = int_arg(args, 2);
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
    let port = int_arg(args, 2);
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

fn x509_get_public_key(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/security/PublicKey;")?;
    Ok(Val::Ref(o))
}

fn cert_get_type(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let s = vm.alloc_string("X.509"); Ok(Val::Ref(s))
}

fn cert_get_public_key(vm: &mut Vm, _args: &[Val]) -> Result<Val, VmError> {
    let o = vm.alloc_obj("Ljava/security/PublicKey;")?;
    Ok(Val::Ref(o))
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

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub fn register(vm: &mut Vm) {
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
    vm.reg_method("Ljava/net/Socket;", "connect", "(Ljava/net/SocketAddress;)V", ACC_PUBLIC, socket_connect);
    vm.reg_method("Ljava/net/Socket;", "connect", "(Ljava/net/SocketAddress;I)V", ACC_PUBLIC, socket_connect);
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
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "init", "([Ljavax/net/ssl/KeyManager;[Ljavax/net/ssl/TrustManager;Ljava/security/SecureRandom;)V", ACC_PUBLIC, ssl_context_init);
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "getSocketFactory", "()Ljavax/net/ssl/SSLSocketFactory;", ACC_PUBLIC, ssl_context_get_socket_factory);
    vm.reg_method("Ljavax/net/ssl/SSLContext;", "getProtocol", "()Ljava/lang/String;", ACC_PUBLIC, |vm, _args| { let s = vm.alloc_string("TLS"); Ok(Val::Ref(s)) });
    vm.reg_class("Ljavax/net/ssl/SSLSocketFactory;", Some("Ljavax/net/SocketFactory;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_inst_field("Ljavax/net/ssl/SSLSocketFactory;", "trustManagers", "[Ljavax/net/ssl/TrustManager;");
    vm.reg_method("Ljavax/net/ssl/SSLSocketFactory;", "getDefault", "()Ljavax/net/ssl/SSLSocketFactory;", ACC_PUBLIC | ACC_STATIC, |vm, _args| {
        let o = vm.alloc_obj("Ljavax/net/ssl/SSLSocketFactory;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_method("Ljavax/net/ssl/SSLSocketFactory;", "createSocket", "()Ljava/net/Socket;", ACC_PUBLIC, socket_factory_create_socket);
    vm.reg_method("Ljavax/net/ssl/SSLSocketFactory;", "createSocket", "(Ljava/lang/String;I)Ljava/net/Socket;", ACC_PUBLIC, socket_factory_create_socket_host);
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
    vm.reg_class("Ljava/security/PublicKey;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/security/Key;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT);
    vm.reg_class("Ljava/security/KeyStore;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_class("Ljava/security/SecureRandom;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC);
    vm.reg_method("Ljava/security/SecureRandom;", "<init>", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/security/SecureRandom;", "nextBytes", "([B)V", ACC_PUBLIC, secure_random_next_bytes);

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
    vm.reg_method("Ljava/net/URL;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, url_to_string);
    vm.reg_method("Ljava/net/URL;", "toExternalForm", "()Ljava/lang/String;", ACC_PUBLIC, url_to_string);
    vm.reg_method("Ljava/net/URL;", "getProtocol", "()Ljava/lang/String;", ACC_PUBLIC, url_get_protocol);
    vm.reg_method("Ljava/net/URL;", "getFile", "()Ljava/lang/String;", ACC_PUBLIC, url_get_file);
    vm.reg_method("Ljava/net/URL;", "toURI", "()Ljava/net/URI;", ACC_PUBLIC, url_to_uri);
    vm.reg_class("Ljava/net/URI;", Some("Ljava/lang/Object;"), &["Ljava/io/Serializable;"], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/net/URI;", "spec", "Ljava/lang/String;");
    vm.reg_method("Ljava/net/URI;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, uri_init);
    vm.reg_method("Ljava/net/URI;", "create", "(Ljava/lang/String;)Ljava/net/URI;", ACC_PUBLIC | ACC_STATIC, uri_create);
    vm.reg_method("Ljava/net/URI;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, uri_to_string);
    vm.reg_method("Ljava/net/URI;", "getScheme", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_scheme);
    vm.reg_method("Ljava/net/URI;", "getHost", "()Ljava/lang/String;", ACC_PUBLIC, uri_get_host);
    vm.reg_method("Ljava/net/URI;", "toURL", "()Ljava/net/URL;", ACC_PUBLIC, uri_to_url);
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
    vm.reg_method("Ljava/net/URLConnection;", "setReadTimeout", "(I)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/URLConnection;", "setConnectTimeout", "(I)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/URLConnection;", "setDoOutput", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/URLConnection;", "setDoInput", "(Z)V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/URLConnection;", "getInputStream", "()Ljava/io/InputStream;", ACC_PUBLIC, |vm, _args| {
        let o = vm.alloc_obj("Ljava/net/SocketInputStream;")?;
        Ok(Val::Ref(o))
    });
    vm.reg_class("Ljava/net/HttpURLConnection;", Some("Ljava/net/URLConnection;"), &[], ACC_PUBLIC | ACC_ABSTRACT);
    vm.reg_method("Ljava/net/HttpURLConnection;", "disconnect", "()V", ACC_PUBLIC, noop);
    vm.reg_method("Ljava/net/HttpURLConnection;", "setRequestMethod", "(Ljava/lang/String;)V", ACC_PUBLIC, noop);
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
