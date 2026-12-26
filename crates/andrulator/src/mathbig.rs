//! `java.math` builtins: BigInteger, BigDecimal, MathContext, RoundingMode.
//!
//! Pure-Rust arbitrary-precision integers (sign + little-endian u32 limbs)
//! with the common Java operations (add/sub/mul/divmod/shift/bitwise/modPow/
//! gcd/modInverse/toString/parse). BigDecimal is an unscaled BigInteger plus a
//! decimal scale.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::java::{ACC_ABSTRACT, ACC_FINAL, ACC_PUBLIC, ACC_STATIC};
use crate::vm::{ObjData, Val, Vm, VmError};

// ---------------------------------------------------------------------------
// BigInteger core
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Eq, Debug)]
struct BigInt {
    /// -1, 0 or 1
    sign: i32,
    /// little-endian base-2^32 limbs; empty iff zero; no trailing zero limbs
    mag: Vec<u32>,
}

impl BigInt {
    fn zero() -> BigInt { BigInt { sign: 0, mag: Vec::new() } }
    fn one() -> BigInt { BigInt { sign: 1, mag: vec![1] } }
    fn is_zero(&self) -> bool { self.sign == 0 }
    fn norm(&mut self) {
        while self.mag.last() == Some(&0) { self.mag.pop(); }
        if self.mag.is_empty() { self.sign = 0; }
    }
    fn from_i64(v: i64) -> BigInt {
        if v == 0 { return BigInt::zero(); }
        let sign = if v < 0 { -1 } else { 1 };
        let u = v.unsigned_abs();
        BigInt { sign, mag: vec![u as u32, (u >> 32) as u32] }.norm_owned()
    }
    fn from_i32(v: i32) -> BigInt { BigInt::from_i64(v as i64) }
    fn norm_owned(mut self) -> BigInt { self.norm(); self }
    fn to_i64_wrapping(&self) -> i64 {
        let lo = *self.mag.first().unwrap_or(&0) as u64;
        let hi = *self.mag.get(1).unwrap_or(&0) as u64;
        let u = lo | (hi << 32);
        if self.sign < 0 { (u.wrapping_neg()) as i64 } else { u as i64 }
    }
    fn to_f64(&self) -> f64 {
        let mut out = 0.0f64;
        for &limb in self.mag.iter().rev() {
            out = out * 4294967296.0 + limb as f64;
        }
        if self.sign < 0 { -out } else { out }
    }
    fn cmp_abs(a: &BigInt, b: &BigInt) -> i32 {
        if a.mag.len() != b.mag.len() { return if a.mag.len() < b.mag.len() { -1 } else { 1 }; }
        for i in (0..a.mag.len()).rev() {
            if a.mag[i] != b.mag[i] { return if a.mag[i] < b.mag[i] { -1 } else { 1 }; }
        }
        0
    }
    fn cmp(a: &BigInt, b: &BigInt) -> i32 {
        if a.sign != b.sign { return if a.sign < b.sign { -1 } else { 1 }; }
        if a.sign == 0 { return 0; }
        let c = BigInt::cmp_abs(a, b);
        if a.sign < 0 { -c } else { c }
    }
    fn add_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
        let n = a.len().max(b.len());
        let mut out = Vec::with_capacity(n + 1);
        let mut carry = 0u64;
        for i in 0..n {
            let x = *a.get(i).unwrap_or(&0) as u64;
            let y = *b.get(i).unwrap_or(&0) as u64;
            let s = x + y + carry;
            out.push(s as u32);
            carry = s >> 32;
        }
        if carry != 0 { out.push(carry as u32); }
        out
    }
    /// requires |a| >= |b|
    fn sub_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
        let mut out = Vec::with_capacity(a.len());
        let mut borrow = 0i64;
        for i in 0..a.len() {
            let x = a[i] as i64;
            let y = *b.get(i).unwrap_or(&0) as i64;
            let mut d = x - y - borrow;
            if d < 0 { d += 1i64 << 32; borrow = 1; } else { borrow = 0; }
            out.push(d as u32);
        }
        while out.last() == Some(&0) { out.pop(); }
        out
    }
    fn add(a: &BigInt, b: &BigInt) -> BigInt {
        if a.sign == 0 { return b.clone(); }
        if b.sign == 0 { return a.clone(); }
        if a.sign == b.sign {
            let mut r = BigInt { sign: a.sign, mag: BigInt::add_abs(&a.mag, &b.mag) };
            r.norm(); r
        } else {
            let c = BigInt::cmp_abs(a, b);
            if c == 0 { return BigInt::zero(); }
            if c > 0 {
                let mut r = BigInt { sign: a.sign, mag: BigInt::sub_abs(&a.mag, &b.mag) };
                r.norm(); r
            } else {
                let mut r = BigInt { sign: b.sign, mag: BigInt::sub_abs(&b.mag, &a.mag) };
                r.norm(); r
            }
        }
    }
    fn neg(a: &BigInt) -> BigInt { BigInt { sign: -a.sign, mag: a.mag.clone() } }
    fn sub(a: &BigInt, b: &BigInt) -> BigInt { BigInt::add(a, &BigInt::neg(b)) }
    fn mul_small(a: &BigInt, m: u32) -> BigInt {
        if a.sign == 0 || m == 0 { return BigInt::zero(); }
        let mut out = Vec::with_capacity(a.mag.len() + 1);
        let mut carry = 0u64;
        for &x in a.mag.iter() {
            let p = x as u64 * m as u64 + carry;
            out.push(p as u32);
            carry = p >> 32;
        }
        if carry != 0 { out.push(carry as u32); }
        let mut r = BigInt { sign: a.sign, mag: out };
        r.norm(); r
    }
    fn mul(a: &BigInt, b: &BigInt) -> BigInt {
        if a.sign == 0 || b.sign == 0 { return BigInt::zero(); }
        let mut out = vec![0u32; a.mag.len() + b.mag.len()];
        for (i, &x) in a.mag.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &y) in b.mag.iter().enumerate() {
                let p = x as u64 * y as u64 + out[i + j] as u64 + carry;
                out[i + j] = p as u32;
                carry = p >> 32;
            }
            let mut k = i + b.mag.len();
            while carry != 0 {
                let s = out[k] as u64 + carry;
                out[k] = s as u32;
                carry = s >> 32;
                k += 1;
            }
        }
        let mut r = BigInt { sign: a.sign * b.sign, mag: out };
        r.norm(); r
    }
    fn shl_bits(a: &BigInt, bits: usize) -> BigInt {
        if a.sign == 0 || bits == 0 { return a.clone(); }
        let limb_shift = bits / 32;
        let bit_shift = bits % 32;
        let mut out = vec![0u32; limb_shift];
        if bit_shift == 0 {
            out.extend_from_slice(&a.mag);
        } else {
            let mut carry = 0u32;
            for &x in a.mag.iter() {
                out.push((x << bit_shift) | carry);
                carry = x >> (32 - bit_shift);
            }
            if carry != 0 { out.push(carry); }
        }
        let mut r = BigInt { sign: a.sign, mag: out };
        r.norm(); r
    }
    fn shr_bits(a: &BigInt, bits: usize) -> BigInt {
        if a.sign == 0 || bits == 0 { return a.clone(); }
        let limb_shift = bits / 32;
        let bit_shift = bits % 32;
        if limb_shift >= a.mag.len() { return BigInt::zero(); }
        let mut out = Vec::with_capacity(a.mag.len() - limb_shift);
        if bit_shift == 0 {
            out.extend_from_slice(&a.mag[limb_shift..]);
        } else {
            for i in limb_shift..a.mag.len() {
                let lo = a.mag[i] >> bit_shift;
                let hi = if i + 1 < a.mag.len() { a.mag[i + 1] << (32 - bit_shift) } else { 0 };
                out.push(lo | hi);
            }
        }
        let mut r = BigInt { sign: a.sign, mag: out };
        r.norm(); r
    }
    fn bit_length(&self) -> usize {
        if self.mag.is_empty() { return 0; }
        let top = *self.mag.last().unwrap();
        (self.mag.len() - 1) * 32 + (32 - top.leading_zeros() as usize)
    }
    fn bit_len_abs(a: &BigInt) -> usize { a.bit_length() }
    fn test_bit(&self, bit: usize) -> bool {
        let limb = bit / 32;
        if limb >= self.mag.len() { return false; }
        (self.mag[limb] >> (bit % 32)) & 1 != 0
    }
    fn divmod_abs(a: &BigInt, b: &BigInt) -> (BigInt, BigInt) {
        // binary long division; a,b non-negative
        if b.sign == 0 { return (BigInt::zero(), BigInt::zero()); }
        if BigInt::cmp_abs(a, b) < 0 { return (BigInt::zero(), a.clone()); }
        let n = a.bit_length();
        let mut q = BigInt::zero();
        let mut r = BigInt::zero();
        for i in (0..n).rev() {
            r = BigInt::shl_bits(&r, 1);
            if a.test_bit(i) { r = BigInt::add(&r, &BigInt::one()); }
            if BigInt::cmp_abs(&r, b) >= 0 {
                r = BigInt::sub(&r, b);
                q = BigInt::or_bit(&q, i);
            }
        }
        (q, r)
    }
    fn or_bit(a: &BigInt, bit: usize) -> BigInt {
        let limb = bit / 32;
        let mut mag = a.mag.clone();
        if limb >= mag.len() { mag.resize(limb + 1, 0); }
        mag[limb] |= 1u32 << (bit % 32);
        let mut r = BigInt { sign: 1, mag };
        r.norm(); r
    }
    /// truncating division (Java semantics)
    fn divmod(a: &BigInt, b: &BigInt) -> (BigInt, BigInt) {
        let (mut q, mut r) = BigInt::divmod_abs(a, b);
        q.sign = a.sign * b.sign;
        r.sign = a.sign;
        q.norm(); r.norm();
        (q, r)
    }
    fn rem(a: &BigInt, b: &BigInt) -> BigInt { BigInt::divmod(a, b).1 }
    fn gcd(mut a: BigInt, mut b: BigInt) -> BigInt {
        a.sign = a.sign.abs(); b.sign = b.sign.abs();
        while !b.is_zero() {
            let r = BigInt::rem(&a, &b);
            a = b; b = r;
        }
        a
    }
    fn mod_positive(a: &BigInt, m: &BigInt) -> BigInt {
        let mut r = BigInt::rem(a, m);
        if r.sign < 0 { r = BigInt::add(&r, m); }
        r
    }
    fn mod_pow(base: &BigInt, exp: &BigInt, m: &BigInt) -> BigInt {
        if m.sign == 0 || m.mag == vec![1] { return BigInt::zero(); }
        let mut result = BigInt::one();
        let mut b = BigInt::mod_positive(base, m);
        let bits = exp.bit_length();
        for i in 0..bits {
            if exp.test_bit(i) {
                result = BigInt::rem(&BigInt::mul(&result, &b), m);
            }
            b = BigInt::rem(&BigInt::mul(&b, &b), m);
        }
        result
    }
    fn mod_inverse(a: &BigInt, m: &BigInt) -> Option<BigInt> {
        let aa = BigInt::mod_positive(a, m);
        let mut t = BigInt::zero();
        let mut newt = BigInt::one();
        let mut r = m.clone();
        let mut newr = aa;
        while !newr.is_zero() {
            let (q, rem) = BigInt::divmod(&r, &newr);
            let tmp_t = BigInt::sub(&t, &BigInt::mul(&q, &newt));
            t = newt; newt = tmp_t;
            r = newr; newr = rem;
        }
        if r.mag != vec![1] { return None; }
        if t.sign < 0 { t = BigInt::add(&t, m); }
        Some(t)
    }
    fn pow(&self, e: u32) -> BigInt {
        let mut result = BigInt::one();
        let mut base = self.clone();
        let mut n = e;
        while n > 0 {
            if n & 1 == 1 { result = BigInt::mul(&result, &base); }
            n >>= 1;
            if n > 0 { base = BigInt::mul(&base, &base); }
        }
        result
    }
    fn is_probable_prime(&self) -> bool {
        if self.sign <= 0 { return false; }
        let v = self.to_i64_wrapping();
        if self.bit_length() < 63 {
            let n = v;
            if n < 2 { return false; }
            for p in [2i64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
                if n == p { return true; }
                if n % p == 0 { return false; }
            }
            let mut d = n - 1; let mut s = 0;
            while d % 2 == 0 { d /= 2; s += 1; }
            for a in [2i64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
                if a % n == 0 { continue; }
                let mut x = mod_pow_u64(a as u64, d as u64, n as u64) as i64;
                if x == 1 || x == n - 1 { continue; }
                let mut ok = false;
                for _ in 1..s {
                    x = mul_mod_u64(x as u64, x as u64, n as u64) as i64;
                    if x == n - 1 { ok = true; break; }
                }
                if !ok { return false; }
            }
            return true;
        }
        // large: trial division by small primes only
        for p in [2u32, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47] {
            let r = BigInt::rem(self, &BigInt::from_i32(p as i32));
            if r.is_zero() { return self.mag == vec![p]; }
        }
        true
    }
    fn to_string_radix(&self, radix: u32) -> String {
        if self.sign == 0 { return String::from("0"); }
        let radix = if radix < 2 || radix > 36 { 10 } else { radix };
        let mut digits: Vec<u8> = Vec::new();
        let mut cur = BigInt { sign: 1, mag: self.mag.clone() };
        while !cur.is_zero() {
            // divide by radix
            let mut rem = 0u64;
            let mut out = vec![0u32; cur.mag.len()];
            for i in (0..cur.mag.len()).rev() {
                let v = (rem << 32) | cur.mag[i] as u64;
                out[i] = (v / radix as u64) as u32;
                rem = v % radix as u64;
            }
            let mut q = BigInt { sign: 1, mag: out };
            q.norm();
            cur = q;
            digits.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[rem as usize]);
        }
        if self.sign < 0 { digits.push(b'-'); }
        digits.reverse();
        String::from_utf8(digits).unwrap_or_default()
    }
    fn parse_radix(s: &str, radix: u32) -> Result<BigInt, ()> {
        let mut s = s.trim();
        let radix = if radix < 2 || radix > 36 { 10 } else { radix };
        let mut sign = 1;
        if let Some(rest) = s.strip_prefix('-') { sign = -1; s = rest; }
        else if let Some(rest) = s.strip_prefix('+') { s = rest; }
        if s.is_empty() { return Err(()); }
        let mut acc = BigInt::zero();
        for ch in s.chars() {
            if ch == '_' { continue; }
            let d = ch.to_digit(radix).ok_or(())?;
            acc = BigInt::mul_small(&acc, radix);
            acc = BigInt::add(&acc, &BigInt::from_i32(d as i32));
        }
        if sign < 0 { acc = BigInt::neg(&acc); }
        Ok(acc)
    }
    fn from_bytes_be(bytes: &[u8], signed: bool) -> BigInt {
        if bytes.is_empty() { return BigInt::zero(); }
        let neg = signed && (bytes[0] & 0x80) != 0;
        let mut mag = Vec::new();
        // convert big-endian bytes to little-endian limbs
        let mut i = bytes.len();
        while i > 0 {
            let start = i.saturating_sub(4);
            let mut limb = 0u32;
            for &b in &bytes[start..i] { limb = (limb << 8) | b as u32; }
            mag.push(limb);
            i = start;
        }
        if neg {
            // two's complement magnitude: invert and add 1
            for l in mag.iter_mut() { *l = !*l; }
            let mut carry = 1u64;
            for l in mag.iter_mut() {
                let s = *l as u64 + carry;
                *l = s as u32;
                carry = s >> 32;
            }
            if carry != 0 { mag.push(carry as u32); }
        }
        let mut r = BigInt { sign: if neg { -1 } else { 1 }, mag };
        r.norm();
        if r.is_zero() { r.sign = 0; }
        r
    }
    fn to_bytes_be(&self) -> Vec<u8> {
        if self.sign == 0 { return vec![0]; }
        let mut bytes: Vec<u8> = Vec::new();
        if self.sign > 0 {
            for &l in self.mag.iter().rev() {
                bytes.push((l >> 24) as u8);
                bytes.push((l >> 16) as u8);
                bytes.push((l >> 8) as u8);
                bytes.push(l as u8);
            }
            while bytes.len() > 1 && bytes[0] == 0 { bytes.remove(0); }
            if bytes[0] & 0x80 != 0 { bytes.insert(0, 0); }
        } else {
            // two's complement of -mag
            let mut mag = self.mag.clone();
            let mut carry = 1u64;
            for l in mag.iter_mut() {
                let s = (!*l) as u64 + carry;
                *l = s as u32;
                carry = s >> 32;
            }
            if carry != 0 { mag.push(carry as u32); }
            for &l in mag.iter().rev() {
                bytes.push((l >> 24) as u8);
                bytes.push((l >> 16) as u8);
                bytes.push((l >> 8) as u8);
                bytes.push(l as u8);
            }
            while bytes.len() > 1 && bytes[0] == 0xff && (bytes.get(1).map(|b| b & 0x80 != 0).unwrap_or(false)) { bytes.remove(0); }
            if bytes[0] & 0x80 == 0 { bytes.insert(0, 0xff); }
        }
        bytes
    }
    /// two's complement value as magnitude limbs (for bitwise ops on negatives)
    fn twos_complement(&self, len: usize) -> Vec<u32> {
        let mut out = vec![0u32; len];
        for i in 0..len.min(self.mag.len()) { out[i] = self.mag[i]; }
        if self.sign < 0 {
            for l in out.iter_mut() { *l = !*l; }
            let mut carry = 1u64;
            for l in out.iter_mut() {
                let s = *l as u64 + carry;
                *l = s as u32;
                carry = s >> 32;
            }
        }
        out
    }
    fn from_twos(mut mag: Vec<u32>, neg: bool) -> BigInt {
        if neg {
            for l in mag.iter_mut() { *l = !*l; }
            let mut carry = 1u64;
            for l in mag.iter_mut() {
                let s = *l as u64 + carry;
                *l = s as u32;
                carry = s >> 32;
            }
            let mut r = BigInt { sign: -1, mag };
            r.norm(); r
        } else {
            let mut r = BigInt { sign: 1, mag };
            r.norm(); r
        }
    }
    fn bit_op(a: &BigInt, b: &BigInt, op: u8) -> BigInt {
        let neg_a = a.sign < 0;
        let neg_b = b.sign < 0;
        let len = a.mag.len().max(b.mag.len()) + 1;
        let ta = a.twos_complement(len);
        let tb = b.twos_complement(len);
        let mut out = vec![0u32; len];
        for i in 0..len {
            out[i] = match op {
                0 => ta[i] & tb[i],
                1 => ta[i] | tb[i],
                _ => ta[i] ^ tb[i],
            };
        }
        let neg_out = match op {
            0 => neg_a && neg_b,
            1 => neg_a || neg_b,
            _ => neg_a != neg_b,
        };
        BigInt::from_twos(out, neg_out)
    }
    fn not(a: &BigInt) -> BigInt {
        // ~x == -x - 1
        BigInt::sub(&BigInt::neg(a), &BigInt::one())
    }
    fn lowest_set_bit(&self) -> i32 {
        if self.sign == 0 { return -1; }
        let mut n = 0i32;
        for &l in self.mag.iter() {
            if l == 0 { n += 32; continue; }
            return n + l.trailing_zeros() as i32;
        }
        n
    }
    fn bit_count(&self) -> i32 {
        let mut c = 0i32;
        for &l in self.mag.iter() { c += l.count_ones() as i32; }
        if self.sign < 0 { c = -c; }
        c
    }
    fn hash_code(&self) -> i32 {
        let mut h: i32 = 0;
        for &l in self.mag.iter() { h = h.wrapping_mul(31).wrapping_add(l as i32); }
        h.wrapping_mul(self.sign)
    }
}

fn mul_mod_u64(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}
fn mod_pow_u64(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64 % m;
    b %= m;
    while e > 0 {
        if e & 1 == 1 { r = mul_mod_u64(r, b, m); }
        e >>= 1;
        if e > 0 { b = mul_mod_u64(b, b, m); }
    }
    r
}

// ---------------------------------------------------------------------------
// VM object conversion
// ---------------------------------------------------------------------------

fn read_bi(vm: &Vm, r: u32) -> BigInt {
    if r == 0 { return BigInt::zero(); }
    let sign = vm.get_instance_field(r, "sign").map(|v| v.as_int()).unwrap_or(0);
    let mag_vals: Vec<i32> = match vm.get_instance_field(r, "mag") {
        Ok(Val::Ref(a)) if a != 0 => match vm.obj(a).map(|o| &o.data) {
            Ok(ObjData::Array(v)) => v.iter().map(|x| x.as_int()).collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    let mut mag: Vec<u32> = mag_vals.into_iter().map(|x| x as u32).collect();
    while mag.last() == Some(&0) { mag.pop(); }
    if mag.is_empty() { BigInt::zero() } else { BigInt { sign, mag } }
}

fn write_bi(vm: &mut Vm, b: &BigInt) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/math/BigInteger;")?;
    vm.set_instance_field(r, "sign", Val::Int(b.sign))?;
    let arr = vm.alloc_array("[I", b.mag.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, l) in b.mag.iter().enumerate() { a[i] = Val::Int(*l as i32); }
    }
    vm.set_instance_field(r, "mag", Val::Ref(arr))?;
    Ok(Val::Ref(r))
}

fn alloc_bi(vm: &mut Vm, b: BigInt) -> Result<Val, VmError> { write_bi(vm, &b) }
fn bi_arg(vm: &Vm, args: &[Val], i: usize) -> BigInt {
    read_bi(vm, args.get(i).map(|v| v.as_ref()).unwrap_or(0))
}

fn throw_num(vm: &mut Vm, msg: &str) -> VmError {
    vm.make_exception("Ljava/lang/NumberFormatException;", msg)
}
fn throw_arith(vm: &mut Vm, msg: &str) -> VmError {
    vm.make_exception("Ljava/lang/ArithmeticException;", msg)
}

fn bytes_from_arg(vm: &Vm, args: &[Val], i: usize) -> Vec<u8> {
    match args.get(i).map(|v| v.as_ref()).unwrap_or(0) {
        r if r != 0 => match vm.obj(r).map(|o| &o.data) {
            Ok(ObjData::Array(a)) => a.iter().map(|v| v.as_int() as u8).collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}
fn chars_from_arg(vm: &Vm, args: &[Val], i: usize) -> String {
    match args.get(i).map(|v| v.as_ref()).unwrap_or(0) {
        r if r != 0 => match vm.obj(r).map(|o| &o.data) {
            Ok(ObjData::Array(a)) => a.iter().map(|v| char::from_u32(v.as_int() as u32).unwrap_or('?')).collect(),
            _ => String::new(),
        },
        _ => String::new(),
    }
}

fn rand_bits(vm: &mut Vm, bits: usize) -> BigInt {
    let limbs = (bits + 31) / 32;
    let mut mag = vec![0u32; limbs];
    for l in mag.iter_mut() {
        // use wall clock mixed with uuid counter for nondeterminism
        let t = vm.host.wall_ms() as u64 ^ (vm.uuid_counter.wrapping_mul(0x9e3779b97f4a7c15));
        vm.uuid_counter = vm.uuid_counter.wrapping_add(1);
        *l = (t ^ (t >> 32)) as u32;
    }
    let rem = bits % 32;
    if rem != 0 {
        if let Some(last) = mag.last_mut() { *last &= (1u32 << rem) - 1; }
    }
    let mut r = BigInt { sign: 1, mag };
    r.norm(); r
}

// ---------------------------------------------------------------------------
// RoundingMode / MathContext helpers
// ---------------------------------------------------------------------------

const RM_NAMES: [&str; 8] = ["UP", "DOWN", "CEILING", "FLOOR", "HALF_UP", "HALF_DOWN", "HALF_EVEN", "UNNECESSARY"];

fn rm_ordinal(vm: &Vm, r: u32) -> i32 {
    if r == 0 { return 4; }
    match vm.get_instance_field(r, "ordinal") { Ok(Val::Int(v)) => v, _ => 4 }
}

fn mc_precision(vm: &Vm, r: u32) -> i32 {
    if r == 0 { return 0; }
    vm.get_instance_field(r, "precision").map(|v| v.as_int()).unwrap_or(0)
}
fn mc_rounding(vm: &Vm, r: u32) -> i32 {
    if r == 0 { return 4; }
    match vm.get_instance_field(r, "roundingMode") {
        Ok(Val::Ref(rr)) => rm_ordinal(vm, rr),
        _ => 4,
    }
}

// ---------------------------------------------------------------------------
// BigDecimal core (unscaled * 10^-scale)
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct BigDecimal {
    unscaled: BigInt,
    scale: i32,
}

fn parse_bigdecimal(s: &str) -> Result<BigDecimal, ()> {
    let mut s = s.trim();
    if s.is_empty() { return Err(()); }
    let mut neg = false;
    if let Some(r) = s.strip_prefix('-') { neg = true; s = r; }
    else if let Some(r) = s.strip_prefix('+') { s = r; }
    let mut exp: i32 = 0;
    if let Some(i) = s.find(|c| c == 'e' || c == 'E') {
        let e = &s[i + 1..];
        exp = e.parse::<i32>().map_err(|_| ())?;
        s = &s[..i];
    }
    let mut digits = String::new();
    let mut scale = 0i32;
    let mut seen_dot = false;
    for ch in s.chars() {
        if ch == '.' {
            if seen_dot { return Err(()); }
            seen_dot = true;
        } else if ch.is_ascii_digit() {
            digits.push(ch);
            if seen_dot { scale += 1; }
        } else { return Err(()); }
    }
    if digits.is_empty() { return Err(()); }
    let mut u = BigInt::parse_radix(&digits, 10)?;
    if neg { u = BigInt::neg(&u); }
    scale -= exp;
    Ok(BigDecimal { unscaled: u, scale })
}

fn bd_round_to(unscaled: &BigInt, drop: i32, mode: i32) -> BigInt {
    if drop <= 0 { return unscaled.clone(); }
    let divisor = BigInt::pow(&BigInt::from_i32(10), drop as u32);
    let (q, r) = BigInt::divmod(unscaled, &divisor);
    let r_zero = r.is_zero();
    let r_neg = r.sign < 0;
    let twice = BigInt::mul(&BigInt { sign: r.sign.abs(), mag: r.mag.clone() }, &BigInt::from_i32(2));
    let cmp_half = BigInt::cmp_abs(&twice, &divisor);
    let q_odd = q.mag.first().map(|l| l & 1 == 1).unwrap_or(false);
    let up = match mode {
        0 => !r_zero, // UP
        1 => false,   // DOWN
        2 => !r_zero && !r_neg, // CEILING
        3 => !r_zero && r_neg,  // FLOOR
        4 => cmp_half >= 0,     // HALF_UP
        5 => cmp_half > 0,      // HALF_DOWN
        6 => cmp_half > 0 || (cmp_half == 0 && q_odd), // HALF_EVEN
        _ => false, // UNNECESSARY (ignore rounding)
    };
    let inc = if r_neg { -1 } else { 1 };
    if up { BigInt::add(&q, &BigInt::from_i32(inc)) } else { q }
}

fn bd_apply_mc(v: BigDecimal, prec: i32, mode: i32) -> BigDecimal {
    if prec <= 0 { return v; }
    let digits = v.unscaled.to_string_radix(10);
    let len = digits.trim_start_matches('-').trim_start_matches('0').len() as i32;
    if len <= prec { return v; }
    let drop = len - prec;
    let rounded = bd_round_to(&v.unscaled, drop, mode);
    BigDecimal { unscaled: rounded, scale: v.scale - drop }
}

fn bd_scale_to(v: &BigDecimal, new_scale: i32, mode: i32) -> BigDecimal {
    if new_scale >= v.scale {
        let diff = (new_scale - v.scale) as usize;
        let factor = BigInt::pow(&BigInt::from_i32(10), diff as u32);
        BigDecimal { unscaled: BigInt::mul(&v.unscaled, &factor), scale: new_scale }
    } else {
        let drop = v.scale - new_scale;
        BigDecimal { unscaled: bd_round_to(&v.unscaled, drop, mode), scale: new_scale }
    }
}

fn bd_add(a: &BigDecimal, b: &BigDecimal, mode: i32) -> BigDecimal {
    if a.scale == b.scale {
        return BigDecimal { unscaled: BigInt::add(&a.unscaled, &b.unscaled), scale: a.scale };
    }
    let scale = a.scale.max(b.scale);
    let ua = bd_scale_to(a, scale, mode).unscaled;
    let ub = bd_scale_to(b, scale, mode).unscaled;
    BigDecimal { unscaled: BigInt::add(&ua, &ub), scale }
}

fn bd_sub(a: &BigDecimal, b: &BigDecimal, mode: i32) -> BigDecimal {
    bd_add(a, &BigDecimal { unscaled: BigInt::neg(&b.unscaled), scale: b.scale }, mode)
}

fn bd_mul(a: &BigDecimal, b: &BigDecimal) -> BigDecimal {
    BigDecimal { unscaled: BigInt::mul(&a.unscaled, &b.unscaled), scale: a.scale + b.scale }
}

fn bd_divide(a: &BigDecimal, b: &BigDecimal, target_scale: i32, mode: i32) -> Result<BigDecimal, String> {
    if b.unscaled.is_zero() { return Err(String::from("Division by zero")); }
    // result = a.unscaled / b.unscaled * 10^(a.scale - b.scale)
    // want result scale = target_scale:
    //   unscaled_result = round(a.unscaled * 10^(target_scale + b.scale - a.scale) / b.unscaled)
    let shift = target_scale as i64 + b.scale as i64 - a.scale as i64;
    let mut num = a.unscaled.clone();
    let mut den = b.unscaled.clone();
    if shift >= 0 {
        num = BigInt::mul(&num, &BigInt::pow(&BigInt::from_i32(10), shift as u32));
    } else {
        den = BigInt::mul(&den, &BigInt::pow(&BigInt::from_i32(10), (-shift) as u32));
    }
    let (q, r) = BigInt::divmod(&num, &den);
    if r.is_zero() { return Ok(BigDecimal { unscaled: q, scale: target_scale }); }
    if mode == 7 { return Err(String::from("Rounding necessary")); }
    // round q based on r/den
    let r_neg = r.sign < 0;
    let r_abs = BigInt { sign: 1, mag: r.mag.clone() };
    let d_abs = BigInt { sign: 1, mag: den.mag.clone() };
    let twice = BigInt::mul(&r_abs, &BigInt::from_i32(2));
    let cmp_half = BigInt::cmp(&twice, &d_abs);
    let q_odd = q.mag.first().map(|l| l & 1 == 1).unwrap_or(false);
    let up = match mode {
        0 => true,
        1 => false,
        2 => !r_neg,
        3 => r_neg,
        4 => cmp_half >= 0,
        5 => cmp_half > 0,
        6 => cmp_half > 0 || (cmp_half == 0 && q_odd),
        _ => false,
    };
    let inc = if r_neg { -1 } else { 1 };
    let q = if up { BigInt::add(&q, &BigInt::from_i32(inc)) } else { q };
    Ok(BigDecimal { unscaled: q, scale: target_scale })
}

fn bd_to_plain_string(v: &BigDecimal) -> String {
    let neg = v.unscaled.sign < 0;
    let digits = {
        let s = BigInt { sign: 1, mag: v.unscaled.mag.clone() }.to_string_radix(10);
        s
    };
    let mut out = String::new();
    if neg { out.push('-'); }
    if v.scale <= 0 {
        out.push_str(&digits);
        for _ in 0..(-v.scale) { out.push('0'); }
    } else {
        let scale = v.scale as usize;
        if digits.len() <= scale {
            out.push_str("0.");
            for _ in 0..(scale - digits.len()) { out.push('0'); }
            out.push_str(&digits);
        } else {
            let split = digits.len() - scale;
            out.push_str(&digits[..split]);
            out.push('.');
            out.push_str(&digits[split..]);
        }
    }
    out
}

fn bd_strip_trailing_zeros(v: &BigDecimal) -> BigDecimal {
    if v.unscaled.is_zero() {
        return BigDecimal { unscaled: BigInt::zero(), scale: 0 };
    }
    let mut u = v.unscaled.clone();
    let mut s = v.scale;
    let ten = BigInt::from_i32(10);
    loop {
        let (q, r) = BigInt::divmod(&u, &ten);
        if r.is_zero() { u = q; s -= 1; } else { break; }
    }
    BigDecimal { unscaled: u, scale: s }
}

fn bd_to_string(v: &BigDecimal) -> String {
    // Java rules: use scientific notation when scale < 0 or adjusted exponent < -6
    let stripped = bd_strip_trailing_zeros(v);
    let digits_len = {
        let s = BigInt { sign: 1, mag: stripped.unscaled.mag.clone() }.to_string_radix(10);
        s.len() as i32
    };
    let adjusted = digits_len - 1 - stripped.scale;
    if v.scale >= 0 && v.scale <= 6 && adjusted >= -6 {
        // plain notation with original scale
        let digits = BigInt { sign: 1, mag: v.unscaled.mag.clone() }.to_string_radix(10);
        let mut out = String::new();
        if v.unscaled.sign < 0 { out.push('-'); }
        let scale = v.scale as usize;
        if digits.len() <= scale {
            out.push_str("0.");
            for _ in 0..(scale - digits.len()) { out.push('0'); }
            out.push_str(&digits);
        } else {
            let split = digits.len() - scale;
            out.push_str(&digits[..split]);
            out.push('.');
            out.push_str(&digits[split..]);
        }
        return out;
    }
    if adjusted >= -6 && v.scale >= 0 && adjusted < 0 {
        return bd_to_plain_string(v);
    }
    // scientific notation
    let neg = stripped.unscaled.sign < 0;
    let digits = BigInt { sign: 1, mag: stripped.unscaled.mag.clone() }.to_string_radix(10);
    let mut out = String::new();
    if neg { out.push('-'); }
    out.push_str(&digits[..1]);
    if digits.len() > 1 {
        out.push('.');
        out.push_str(&digits[1..]);
    }
    out.push('E');
    if adjusted >= 0 { out.push('+'); }
    out.push_str(&format!("{}", adjusted));
    out
}

fn bd_to_f64(v: &BigDecimal) -> f64 {
    bd_to_plain_string(v).parse::<f64>().unwrap_or(0.0)
}

fn read_bd(vm: &Vm, r: u32) -> BigDecimal {
    if r == 0 { return BigDecimal { unscaled: BigInt::zero(), scale: 0 }; }
    let u = match vm.get_instance_field(r, "unscaled") { Ok(Val::Ref(x)) => read_bi(vm, x), _ => BigInt::zero() };
    let s = vm.get_instance_field(r, "scale").map(|v| v.as_int()).unwrap_or(0);
    BigDecimal { unscaled: u, scale: s }
}
fn write_bd(vm: &mut Vm, b: &BigDecimal) -> Result<Val, VmError> {
    let r = vm.alloc_obj("Ljava/math/BigDecimal;")?;
    let u = write_bi(vm, &b.unscaled)?;
    vm.set_instance_field(r, "unscaled", u)?;
    vm.set_instance_field(r, "scale", Val::Int(b.scale))?;
    Ok(Val::Ref(r))
}
fn bd_arg(vm: &Vm, args: &[Val], i: usize) -> BigDecimal {
    read_bd(vm, args.get(i).map(|v| v.as_ref()).unwrap_or(0))
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

fn init_rm(vm: &mut Vm) -> Result<(), VmError> {
    for (i, name) in RM_NAMES.iter().enumerate() {
        let r = vm.alloc_obj("Ljava/math/RoundingMode;")?;
        let s = vm.alloc_string(name);
        let _ = vm.set_instance_field(r, "name", Val::Ref(s));
        let _ = vm.set_instance_field(r, "ordinal", Val::Int(i as i32));
        vm.set_static_field("Ljava/math/RoundingMode;", name, Val::Ref(r))?;
    }
    Ok(())
}

pub fn register(vm: &mut Vm) {
    // ---- RoundingMode (enum-like) ----
    vm.reg_class("Ljava/math/RoundingMode;", Some("Ljava/lang/Enum;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/math/RoundingMode;", "name", "Ljava/lang/String;");
    vm.reg_inst_field("Ljava/math/RoundingMode;", "ordinal", "I");
    for n in RM_NAMES.iter() { vm.reg_static_field("Ljava/math/RoundingMode;", n, "Ljava/math/RoundingMode;"); }
    vm.reg_method("Ljava/math/RoundingMode;", "<clinit>", "()V", ACC_STATIC, |vm, _a| { init_rm(vm)?; Ok(Val::Int(0)) });
    vm.reg_method("Ljava/math/RoundingMode;", "values", "()[Ljava/math/RoundingMode;", ACC_PUBLIC | ACC_STATIC, |vm, _a| {
        let arr = vm.alloc_array("[Ljava/math/RoundingMode;", RM_NAMES.len(), Val::Ref(0))?;
        for (i, n) in RM_NAMES.iter().enumerate() {
            let v = vm.get_static_field("Ljava/math/RoundingMode;", n).unwrap_or(Val::Ref(0));
            if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data { a[i] = v; }
        }
        Ok(Val::Ref(arr))
    });
    vm.reg_method("Ljava/math/RoundingMode;", "valueOf", "(Ljava/lang/String;)Ljava/math/RoundingMode;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let want = vm.str_of(a.get(0).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        for n in RM_NAMES.iter() {
            if *n == want {
                let _ = init_rm(vm);
                return vm.get_static_field("Ljava/math/RoundingMode;", n);
            }
        }
        Err(vm.make_exception("Ljava/lang/IllegalArgumentException;", &format!("No enum constant RoundingMode.{}", want)))
    });
    vm.reg_method("Ljava/math/RoundingMode;", "name", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| {
        match vm.get_instance_field(a[0].as_ref(), "name") { Ok(Val::Ref(r)) => Ok(Val::Ref(r)), _ => Ok(Val::Ref(vm.alloc_string("HALF_UP"))) }
    });
    vm.reg_method("Ljava/math/RoundingMode;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| {
        match vm.get_instance_field(a[0].as_ref(), "name") { Ok(Val::Ref(r)) => Ok(Val::Ref(r)), _ => Ok(Val::Ref(vm.alloc_string("HALF_UP"))) }
    });
    vm.reg_method("Ljava/math/RoundingMode;", "ordinal", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(rm_ordinal(vm, a[0].as_ref()))));

    // ---- MathContext ----
    vm.reg_class("Ljava/math/MathContext;", Some("Ljava/lang/Object;"), &[], ACC_PUBLIC | ACC_FINAL);
    vm.reg_inst_field("Ljava/math/MathContext;", "precision", "I");
    vm.reg_inst_field("Ljava/math/MathContext;", "roundingMode", "Ljava/math/RoundingMode;");
    vm.reg_static_field("Ljava/math/MathContext;", "DECIMAL32", "Ljava/math/MathContext;");
    vm.reg_static_field("Ljava/math/MathContext;", "DECIMAL64", "Ljava/math/MathContext;");
    vm.reg_static_field("Ljava/math/MathContext;", "DECIMAL128", "Ljava/math/MathContext;");
    vm.reg_static_field("Ljava/math/MathContext;", "UNLIMITED", "Ljava/math/MathContext;");
    vm.reg_method("Ljava/math/MathContext;", "<clinit>", "()V", ACC_STATIC, |vm, _a| {
        let _ = init_rm(vm);
        for (name, prec) in [("DECIMAL32", 7), ("DECIMAL64", 16), ("DECIMAL128", 34), ("UNLIMITED", 0)] {
            let o = vm.alloc_obj("Ljava/math/MathContext;")?;
            vm.set_instance_field(o, "precision", Val::Int(prec))?;
            let rm = vm.get_static_field("Ljava/math/RoundingMode;", "HALF_EVEN").unwrap_or(Val::Ref(0));
            vm.set_instance_field(o, "roundingMode", rm)?;
            vm.set_static_field("Ljava/math/MathContext;", name, Val::Ref(o))?;
        }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/MathContext;", "<init>", "(I)V", ACC_PUBLIC, |vm, a| {
        let _ = init_rm(vm);
        let r = a[0].as_ref();
        vm.set_instance_field(r, "precision", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(0)))?;
        let rm = vm.get_static_field("Ljava/math/RoundingMode;", "HALF_UP").unwrap_or(Val::Ref(0));
        vm.set_instance_field(r, "roundingMode", rm)?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/MathContext;", "<init>", "(ILjava/math/RoundingMode;)V", ACC_PUBLIC, |vm, a| {
        let r = a[0].as_ref();
        vm.set_instance_field(r, "precision", Val::Int(a.get(1).map(|v| v.as_int()).unwrap_or(0)))?;
        vm.set_instance_field(r, "roundingMode", a.get(2).copied().unwrap_or(Val::Ref(0)))?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/MathContext;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, |vm, a| {
        let _ = init_rm(vm);
        let s = vm.str_of(a.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        let r = a[0].as_ref();
        let prec = s.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse::<i32>().unwrap_or(0);
        vm.set_instance_field(r, "precision", Val::Int(prec))?;
        let rm = vm.get_static_field("Ljava/math/RoundingMode;", "HALF_EVEN").unwrap_or(Val::Ref(0));
        vm.set_instance_field(r, "roundingMode", rm)?;
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/MathContext;", "getPrecision", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(mc_precision(vm, a[0].as_ref()))));
    vm.reg_method("Ljava/math/MathContext;", "getRoundingMode", "()Ljava/math/RoundingMode;", ACC_PUBLIC, |vm, a| {
        match vm.get_instance_field(a[0].as_ref(), "roundingMode") { Ok(Val::Ref(r)) => Ok(Val::Ref(r)), _ => Ok(Val::Ref(0)) }
    });

    // ---- BigInteger ----
    vm.reg_class("Ljava/math/BigInteger;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/math/BigInteger;", "sign", "I");
    vm.reg_inst_field("Ljava/math/BigInteger;", "mag", "[I");
    vm.reg_static_field("Ljava/math/BigInteger;", "ZERO", "Ljava/math/BigInteger;");
    vm.reg_static_field("Ljava/math/BigInteger;", "ONE", "Ljava/math/BigInteger;");
    vm.reg_static_field("Ljava/math/BigInteger;", "TWO", "Ljava/math/BigInteger;");
    vm.reg_static_field("Ljava/math/BigInteger;", "TEN", "Ljava/math/BigInteger;");
    vm.reg_method("Ljava/math/BigInteger;", "<clinit>", "()V", ACC_STATIC, |vm, _a| {
        for (n, v) in [("ZERO", 0i64), ("ONE", 1), ("TWO", 2), ("TEN", 10)] {
            let r = alloc_bi(vm, BigInt::from_i64(v))?;
            vm.set_static_field("Ljava/math/BigInteger;", n, r)?;
        }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigInteger;", "valueOf", "(J)Ljava/math/BigInteger;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        alloc_bi(vm, BigInt::from_i64(a.get(0).map(|v| v.as_long()).unwrap_or(0)))
    });
    vm.reg_method("Ljava/math/BigInteger;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, |vm, a| {
        let s = vm.str_of(a.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        match BigInt::parse_radix(&s, 10) { Ok(b) => { let v = write_bi(vm, &b)?; let r = a[0].as_ref(); if let Val::Ref(sr) = v { let _ = copy_bi(vm, r, sr); } Ok(Val::Int(0)) }, Err(_) => Err(throw_num(vm, &format!("For input string: \"{}\"", s))) }
    });
    vm.reg_method("Ljava/math/BigInteger;", "<init>", "(Ljava/lang/String;I)V", ACC_PUBLIC, |vm, a| {
        let s = vm.str_of(a.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        let radix = a.get(2).map(|v| v.as_int()).unwrap_or(10) as u32;
        match BigInt::parse_radix(&s, radix) { Ok(b) => { let v = write_bi(vm, &b)?; if let Val::Ref(sr) = v { let _ = copy_bi(vm, a[0].as_ref(), sr); } Ok(Val::Int(0)) }, Err(_) => Err(throw_num(vm, &format!("For input string: \"{}\"", s))) }
    });
    vm.reg_method("Ljava/math/BigInteger;", "<init>", "([B)V", ACC_PUBLIC, |vm, a| {
        let bytes = bytes_from_arg(vm, a, 1);
        let b = BigInt::from_bytes_be(&bytes, true);
        let v = write_bi(vm, &b)?; if let Val::Ref(sr) = v { let _ = copy_bi(vm, a[0].as_ref(), sr); }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigInteger;", "<init>", "(I[B)V", ACC_PUBLIC, |vm, a| {
        let signum = a.get(1).map(|v| v.as_int()).unwrap_or(1);
        let bytes = bytes_from_arg(vm, a, 2);
        let mut b = BigInt::from_bytes_be(&bytes, false);
        if signum < 0 { b = BigInt::neg(&b); } else if signum == 0 { b = BigInt::zero(); }
        let v = write_bi(vm, &b)?; if let Val::Ref(sr) = v { let _ = copy_bi(vm, a[0].as_ref(), sr); }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigInteger;", "<init>", "(ILjava/util/Random;)V", ACC_PUBLIC, |vm, a| {
        let bits = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let b = rand_bits(vm, bits);
        let v = write_bi(vm, &b)?; if let Val::Ref(sr) = v { let _ = copy_bi(vm, a[0].as_ref(), sr); }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigInteger;", "<init>", "(IILjava/util/Random;)V", ACC_PUBLIC, |vm, a| {
        let bits = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let b = rand_bits(vm, bits);
        let v = write_bi(vm, &b)?; if let Val::Ref(sr) = v { let _ = copy_bi(vm, a[0].as_ref(), sr); }
        Ok(Val::Int(0))
    });
    // arithmetic
    for (name, f) in [("add", bi_add as crate::vm::NativeFn), ("subtract", bi_sub), ("multiply", bi_mul),
                      ("divide", bi_div), ("remainder", bi_rem), ("mod", bi_mod), ("gcd", bi_gcd),
                      ("max", bi_max), ("min", bi_min), ("and", bi_and), ("or", bi_or), ("xor", bi_xor)] {
        vm.reg_method("Ljava/math/BigInteger;", name, "(Ljava/math/BigInteger;)Ljava/math/BigInteger;", ACC_PUBLIC, f);
    }
    vm.reg_method("Ljava/math/BigInteger;", "divideAndRemainder", "(Ljava/math/BigInteger;)[Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let x = bi_arg(vm, a, 0); let y = bi_arg(vm, a, 1);
        if y.is_zero() { return Err(throw_arith(vm, "BigInteger divide by zero")); }
        let (q, r) = BigInt::divmod(&x, &y);
        let arr = vm.alloc_array("[Ljava/math/BigInteger;", 2, Val::Ref(0))?;
        let qv = alloc_bi(vm, q)?; let rv = alloc_bi(vm, r)?;
        if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data { v[0] = qv; v[1] = rv; }
        Ok(Val::Ref(arr))
    });
    vm.reg_method("Ljava/math/BigInteger;", "modPow", "(Ljava/math/BigInteger;Ljava/math/BigInteger;)Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let b = bi_arg(vm, a, 0); let e = bi_arg(vm, a, 1); let m = bi_arg(vm, a, 2);
        if m.sign <= 0 { return Err(throw_arith(vm, "BigInteger: modulus not positive")); }
        if e.sign < 0 { return Err(throw_arith(vm, "Negative exponent")); }
        alloc_bi(vm, BigInt::mod_pow(&b, &e, &m))
    });
    vm.reg_method("Ljava/math/BigInteger;", "modInverse", "(Ljava/math/BigInteger;)Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let x = bi_arg(vm, a, 0); let m = bi_arg(vm, a, 1);
        if m.sign <= 0 { return Err(throw_arith(vm, "BigInteger: modulus not positive")); }
        match BigInt::mod_inverse(&x, &m) {
            Some(v) => alloc_bi(vm, v),
            None => Err(throw_arith(vm, "BigInteger not invertible.")),
        }
    });
    vm.reg_method("Ljava/math/BigInteger;", "pow", "(I)Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let x = bi_arg(vm, a, 0); let e = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        if e < 0 { return Err(throw_arith(vm, "Negative exponent")); }
        alloc_bi(vm, x.pow(e as u32))
    });
    vm.reg_method("Ljava/math/BigInteger;", "negate", "()Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| alloc_bi(vm, BigInt::neg(&bi_arg(vm, a, 0))));
    vm.reg_method("Ljava/math/BigInteger;", "abs", "()Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let mut x = bi_arg(vm, a, 0); x.sign = x.sign.abs(); alloc_bi(vm, x)
    });
    vm.reg_method("Ljava/math/BigInteger;", "not", "()Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| alloc_bi(vm, BigInt::not(&bi_arg(vm, a, 0))));
    vm.reg_method("Ljava/math/BigInteger;", "shiftLeft", "(I)Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let x = bi_arg(vm, a, 0); let n = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        if n >= 0 { alloc_bi(vm, BigInt::shl_bits(&x, n as usize)) }
        else { alloc_bi(vm, BigInt::shr_bits(&x, (-n) as usize)) }
    });
    vm.reg_method("Ljava/math/BigInteger;", "shiftRight", "(I)Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let x = bi_arg(vm, a, 0); let n = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        if n >= 0 { alloc_bi(vm, BigInt::shr_bits(&x, n as usize)) }
        else { alloc_bi(vm, BigInt::shl_bits(&x, (-n) as usize)) }
    });
    vm.reg_method("Ljava/math/BigInteger;", "testBit", "(I)Z", ACC_PUBLIC, |vm, a| {
        let x = bi_arg(vm, a, 0); let n = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        Ok(Val::Int(if x.test_bit(n.max(0) as usize) { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/math/BigInteger;", "setBit", "(I)Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let x = bi_arg(vm, a, 0); let n = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let mut mag = x.mag.clone();
        let limb = n / 32;
        if limb >= mag.len() { mag.resize(limb + 1, 0); }
        mag[limb] |= 1u32 << (n % 32);
        let mut r = BigInt { sign: if mag.is_empty() { 0 } else { 1 }, mag }; r.norm();
        alloc_bi(vm, r)
    });
    vm.reg_method("Ljava/math/BigInteger;", "clearBit", "(I)Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let x = bi_arg(vm, a, 0); let n = a.get(1).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let mut mag = x.mag.clone();
        let limb = n / 32;
        if limb < mag.len() { mag[limb] &= !(1u32 << (n % 32)); }
        let mut r = BigInt { sign: x.sign, mag }; r.norm();
        alloc_bi(vm, r)
    });
    vm.reg_method("Ljava/math/BigInteger;", "bitLength", "()I", ACC_PUBLIC, |vm, a| {
        let x = bi_arg(vm, a, 0);
        Ok(Val::Int(if x.sign < 0 { BigInt::sub(&BigInt::neg(&x), &BigInt::one()).bit_length() as i32 } else { x.bit_length() as i32 }))
    });
    vm.reg_method("Ljava/math/BigInteger;", "bitCount", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(bi_arg(vm, a, 0).bit_count())));
    vm.reg_method("Ljava/math/BigInteger;", "getLowestSetBit", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(bi_arg(vm, a, 0).lowest_set_bit())));
    vm.reg_method("Ljava/math/BigInteger;", "signum", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(bi_arg(vm, a, 0).sign)));
    vm.reg_method("Ljava/math/BigInteger;", "intValue", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(bi_arg(vm, a, 0).to_i64_wrapping() as i32)));
    vm.reg_method("Ljava/math/BigInteger;", "longValue", "()J", ACC_PUBLIC, |vm, a| Ok(Val::Long(bi_arg(vm, a, 0).to_i64_wrapping())));
    vm.reg_method("Ljava/math/BigInteger;", "floatValue", "()F", ACC_PUBLIC, |vm, a| Ok(Val::Float(bi_arg(vm, a, 0).to_f64() as f32)));
    vm.reg_method("Ljava/math/BigInteger;", "doubleValue", "()D", ACC_PUBLIC, |vm, a| Ok(Val::Double(bi_arg(vm, a, 0).to_f64())));
    vm.reg_method("Ljava/math/BigInteger;", "intValueExact", "()I", ACC_PUBLIC, |vm, a| {
        let x = bi_arg(vm, a, 0);
        let v = x.to_i64_wrapping();
        if v < i32::MIN as i64 || v > i32::MAX as i64 { return Err(throw_arith(vm, "BigInteger out of int range")); }
        Ok(Val::Int(v as i32))
    });
    vm.reg_method("Ljava/math/BigInteger;", "longValueExact", "()J", ACC_PUBLIC, |vm, a| Ok(Val::Long(bi_arg(vm, a, 0).to_i64_wrapping())));
    vm.reg_method("Ljava/math/BigInteger;", "toByteArray", "()[B", ACC_PUBLIC, |vm, a| {
        let bytes = bi_arg(vm, a, 0).to_bytes_be();
        let arr = vm.alloc_array("[B", bytes.len(), Val::Int(0))?;
        if let ObjData::Array(ref mut v) = vm.obj_mut(arr)?.data {
            for (i, b) in bytes.iter().enumerate() { v[i] = Val::Int(*b as i8 as i32); }
        }
        Ok(Val::Ref(arr))
    });
    vm.reg_method("Ljava/math/BigInteger;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| {
        let s = bi_arg(vm, a, 0).to_string_radix(10); let r = vm.alloc_string(&s); Ok(Val::Ref(r))
    });
    vm.reg_method("Ljava/math/BigInteger;", "toString", "(I)Ljava/lang/String;", ACC_PUBLIC, |vm, a| {
        let radix = a.get(1).map(|v| v.as_int()).unwrap_or(10) as u32;
        let s = bi_arg(vm, a, 0).to_string_radix(radix); let r = vm.alloc_string(&s); Ok(Val::Ref(r))
    });
    vm.reg_method("Ljava/math/BigInteger;", "compareTo", "(Ljava/math/BigInteger;)I", ACC_PUBLIC, |vm, a| {
        Ok(Val::Int(BigInt::cmp(&bi_arg(vm, a, 0), &bi_arg(vm, a, 1))))
    });
    vm.reg_method("Ljava/math/BigInteger;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, |vm, a| {
        Ok(Val::Int(BigInt::cmp(&bi_arg(vm, a, 0), &bi_arg(vm, a, 1))))
    });
    vm.reg_method("Ljava/math/BigInteger;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, |vm, a| {
        let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
        let cls = vm.class_of(o).map(String::from).unwrap_or_default();
        if cls != "Ljava/math/BigInteger;" { return Ok(Val::Int(0)); }
        Ok(Val::Int(if bi_arg(vm, a, 0) == read_bi(vm, o) { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/math/BigInteger;", "hashCode", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(bi_arg(vm, a, 0).hash_code())));
    vm.reg_method("Ljava/math/BigInteger;", "isProbablePrime", "(I)Z", ACC_PUBLIC, |vm, a| {
        Ok(Val::Int(if bi_arg(vm, a, 0).is_probable_prime() { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/math/BigInteger;", "nextProbablePrime", "()Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let mut x = bi_arg(vm, a, 0);
        if x.sign < 0 || x.is_zero() { return alloc_bi(vm, BigInt::from_i64(2)); }
        x = BigInt::add(&x, &BigInt::one());
        loop {
            if x.is_probable_prime() { return alloc_bi(vm, x); }
            x = BigInt::add(&x, &BigInt::one());
        }
    });
    vm.reg_method("Ljava/math/BigInteger;", "bitLength", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(bi_arg(vm, a, 0).bit_length() as i32)));

    // ---- BigDecimal ----
    vm.reg_class("Ljava/math/BigDecimal;", Some("Ljava/lang/Number;"), &["Ljava/lang/Comparable;"], ACC_PUBLIC);
    vm.reg_inst_field("Ljava/math/BigDecimal;", "unscaled", "Ljava/math/BigInteger;");
    vm.reg_inst_field("Ljava/math/BigDecimal;", "scale", "I");
    vm.reg_static_field("Ljava/math/BigDecimal;", "ZERO", "Ljava/math/BigDecimal;");
    vm.reg_static_field("Ljava/math/BigDecimal;", "ONE", "Ljava/math/BigDecimal;");
    vm.reg_static_field("Ljava/math/BigDecimal;", "TEN", "Ljava/math/BigDecimal;");
    vm.reg_method("Ljava/math/BigDecimal;", "<clinit>", "()V", ACC_STATIC, |vm, _a| {
        for (n, v) in [("ZERO", 0i64), ("ONE", 1), ("TEN", 10)] {
            let r = write_bd(vm, &BigDecimal { unscaled: BigInt::from_i64(v), scale: 0 })?;
            vm.set_static_field("Ljava/math/BigDecimal;", n, r)?;
        }
        Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "valueOf", "(J)Ljava/math/BigDecimal;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        write_bd(vm, &BigDecimal { unscaled: BigInt::from_i64(a.get(0).map(|v| v.as_long()).unwrap_or(0)), scale: 0 })
    });
    vm.reg_method("Ljava/math/BigDecimal;", "valueOf", "(JI)Ljava/math/BigDecimal;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let u = BigInt::from_i64(a.get(0).map(|v| v.as_long()).unwrap_or(0));
        let s = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        write_bd(vm, &BigDecimal { unscaled: u, scale: s })
    });
    vm.reg_method("Ljava/math/BigDecimal;", "valueOf", "(D)Ljava/math/BigDecimal;", ACC_PUBLIC | ACC_STATIC, |vm, a| {
        let d = a.get(0).map(|v| v.as_double()).unwrap_or(0.0);
        let s = format!("{}", d);
        let bd = parse_bigdecimal(&s).map_err(|_| throw_num(vm, &format!("bad double {}", d)))?;
        write_bd(vm, &bd)
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "(I)V", ACC_PUBLIC, |vm, a| {
        let v = write_bd(vm, &BigDecimal { unscaled: BigInt::from_i32(a.get(1).map(|v| v.as_int()).unwrap_or(0)), scale: 0 })?;
        if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "(J)V", ACC_PUBLIC, |vm, a| {
        let v = write_bd(vm, &BigDecimal { unscaled: BigInt::from_i64(a.get(1).map(|v| v.as_long()).unwrap_or(0)), scale: 0 })?;
        if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "(D)V", ACC_PUBLIC, |vm, a| {
        let d = a.get(1).map(|v| v.as_double()).unwrap_or(0.0);
        let bd = parse_bigdecimal(&format!("{}", d)).map_err(|_| throw_num(vm, "bad double"))?;
        let v = write_bd(vm, &bd)?; if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "(Ljava/lang/String;)V", ACC_PUBLIC, |vm, a| {
        let s = vm.str_of(a.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        let bd = parse_bigdecimal(&s).map_err(|_| throw_num(vm, &s))?;
        let v = write_bd(vm, &bd)?; if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "(Ljava/math/BigInteger;)V", ACC_PUBLIC, |vm, a| {
        let bd = BigDecimal { unscaled: bi_arg(vm, a, 1), scale: 0 };
        let v = write_bd(vm, &bd)?; if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "(Ljava/math/BigInteger;I)V", ACC_PUBLIC, |vm, a| {
        let bd = BigDecimal { unscaled: bi_arg(vm, a, 1), scale: a.get(2).map(|v| v.as_int()).unwrap_or(0) };
        let v = write_bd(vm, &bd)?; if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "([C)V", ACC_PUBLIC, |vm, a| {
        let s = chars_from_arg(vm, a, 1);
        let bd = parse_bigdecimal(&s).map_err(|_| throw_num(vm, &s))?;
        let v = write_bd(vm, &bd)?; if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "([CII)V", ACC_PUBLIC, |vm, a| {
        let all = chars_from_arg(vm, a, 1);
        let off = a.get(2).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let len = a.get(3).map(|v| v.as_int()).unwrap_or(0).max(0) as usize;
        let chars: Vec<char> = all.chars().collect();
        let s: String = chars.iter().skip(off).take(len).collect();
        let bd = parse_bigdecimal(&s).map_err(|_| throw_num(vm, &s))?;
        let v = write_bd(vm, &bd)?; if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    // constructors with MathContext
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "(DLjava/math/MathContext;)V", ACC_PUBLIC, |vm, a| {
        let d = a.get(1).map(|v| v.as_double()).unwrap_or(0.0);
        let base = parse_bigdecimal(&format!("{}", d)).map_err(|_| throw_num(vm, "bad double"))?;
        let mc = a.get(2).map(|v| v.as_ref()).unwrap_or(0);
        let bd = bd_apply_mc(base, mc_precision(vm, mc), mc_rounding(vm, mc));
        let v = write_bd(vm, &bd)?; if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "(ILjava/math/MathContext;)V", ACC_PUBLIC, |vm, a| {
        let base = BigDecimal { unscaled: BigInt::from_i32(a.get(1).map(|v| v.as_int()).unwrap_or(0)), scale: 0 };
        let mc = a.get(2).map(|v| v.as_ref()).unwrap_or(0);
        let bd = bd_apply_mc(base, mc_precision(vm, mc), mc_rounding(vm, mc));
        let v = write_bd(vm, &bd)?; if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "(JLjava/math/MathContext;)V", ACC_PUBLIC, |vm, a| {
        let base = BigDecimal { unscaled: BigInt::from_i64(a.get(1).map(|v| v.as_long()).unwrap_or(0)), scale: 0 };
        let mc = a.get(2).map(|v| v.as_ref()).unwrap_or(0);
        let bd = bd_apply_mc(base, mc_precision(vm, mc), mc_rounding(vm, mc));
        let v = write_bd(vm, &bd)?; if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "(Ljava/lang/String;Ljava/math/MathContext;)V", ACC_PUBLIC, |vm, a| {
        let s = vm.str_of(a.get(1).map(|v| v.as_ref()).unwrap_or(0)).map(String::from).unwrap_or_default();
        let base = parse_bigdecimal(&s).map_err(|_| throw_num(vm, &s))?;
        let mc = a.get(2).map(|v| v.as_ref()).unwrap_or(0);
        let bd = bd_apply_mc(base, mc_precision(vm, mc), mc_rounding(vm, mc));
        let v = write_bd(vm, &bd)?; if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "<init>", "(Ljava/math/BigInteger;ILjava/math/MathContext;)V", ACC_PUBLIC, |vm, a| {
        let base = BigDecimal { unscaled: bi_arg(vm, a, 1), scale: a.get(2).map(|v| v.as_int()).unwrap_or(0) };
        let mc = a.get(3).map(|v| v.as_ref()).unwrap_or(0);
        let bd = bd_apply_mc(base, mc_precision(vm, mc), mc_rounding(vm, mc));
        let v = write_bd(vm, &bd)?; if let Val::Ref(sr) = v { let _ = copy_bd(vm, a[0].as_ref(), sr); } Ok(Val::Int(0))
    });
    // arithmetic
    vm.reg_method("Ljava/math/BigDecimal;", "add", "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        write_bd(vm, &bd_add(&bd_arg(vm, a, 0), &bd_arg(vm, a, 1), 4))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "subtract", "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        write_bd(vm, &bd_sub(&bd_arg(vm, a, 0), &bd_arg(vm, a, 1), 4))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "add", "(Ljava/math/BigDecimal;Ljava/math/MathContext;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let r = bd_add(&bd_arg(vm, a, 0), &bd_arg(vm, a, 1), mc_rounding(vm, a[2].as_ref()));
        write_bd(vm, &bd_apply_mc(r, mc_precision(vm, a[2].as_ref()), mc_rounding(vm, a[2].as_ref())))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "subtract", "(Ljava/math/BigDecimal;Ljava/math/MathContext;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let r = bd_sub(&bd_arg(vm, a, 0), &bd_arg(vm, a, 1), mc_rounding(vm, a[2].as_ref()));
        write_bd(vm, &bd_apply_mc(r, mc_precision(vm, a[2].as_ref()), mc_rounding(vm, a[2].as_ref())))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "multiply", "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        write_bd(vm, &bd_mul(&bd_arg(vm, a, 0), &bd_arg(vm, a, 1)))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "multiply", "(Ljava/math/BigDecimal;Ljava/math/MathContext;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let r = bd_mul(&bd_arg(vm, a, 0), &bd_arg(vm, a, 1));
        write_bd(vm, &bd_apply_mc(r, mc_precision(vm, a[2].as_ref()), mc_rounding(vm, a[2].as_ref())))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "divide", "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); let y = bd_arg(vm, a, 1);
        // exact preferred quotient; else scale = x.scale (Java throws if non-terminating)
        let pref = x.scale - y.scale;
        if let Ok(r) = bd_divide(&x, &y, pref, 4) {
            if bd_divide(&x, &y, pref, 7).is_ok() { return write_bd(vm, &r); }
        }
        // try increasing scale until exact
        for s in (pref.max(0)..=pref.max(0) + 40) {
            if bd_divide(&x, &y, s, 7).is_ok() { return write_bd(vm, &bd_divide(&x, &y, s, 7).unwrap()); }
        }
        Err(throw_arith(vm, "Non-terminating decimal expansion; no exact representable decimal result."))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "divide", "(Ljava/math/BigDecimal;I)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let s = a.get(2).map(|v| v.as_int()).unwrap_or(0);
        bd_divide(&bd_arg(vm, a, 0), &bd_arg(vm, a, 1), s, 4).map_err(|e| throw_arith(vm, &e)).and_then(|r| write_bd(vm, &r))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "divide", "(Ljava/math/BigDecimal;ILjava/math/RoundingMode;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let s = a.get(2).map(|v| v.as_int()).unwrap_or(0);
        let mode = rm_ordinal(vm, a.get(3).map(|v| v.as_ref()).unwrap_or(0));
        bd_divide(&bd_arg(vm, a, 0), &bd_arg(vm, a, 1), s, mode).map_err(|e| throw_arith(vm, &e)).and_then(|r| write_bd(vm, &r))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "divide", "(Ljava/math/BigDecimal;Ljava/math/RoundingMode;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); let y = bd_arg(vm, a, 1);
        let mode = rm_ordinal(vm, a.get(2).map(|v| v.as_ref()).unwrap_or(0));
        let s = x.scale - y.scale;
        bd_divide(&x, &y, s, mode).map_err(|e| throw_arith(vm, &e)).and_then(|r| write_bd(vm, &r))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "divide", "(Ljava/math/BigDecimal;Ljava/math/MathContext;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); let y = bd_arg(vm, a, 1);
        let mc = a.get(2).map(|v| v.as_ref()).unwrap_or(0);
        let prec = mc_precision(vm, mc); let mode = mc_rounding(vm, mc);
        // determine scale from precision: result scale = prec - adjusted_exponent
        let q = bd_divide(&x, &y, 0, mode).map_err(|e| throw_arith(vm, &e))?;
        let r = bd_apply_mc(q, prec, mode);
        write_bd(vm, &r)
    });
    vm.reg_method("Ljava/math/BigDecimal;", "remainder", "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); let y = bd_arg(vm, a, 1);
        if y.unscaled.is_zero() { return Err(throw_arith(vm, "Division by zero")); }
        let scale = x.scale.max(y.scale);
        let ua = bd_scale_to(&x, scale, 4).unscaled;
        let ub = bd_scale_to(&y, scale, 4).unscaled;
        let r = BigInt::rem(&ua, &ub);
        write_bd(vm, &BigDecimal { unscaled: r, scale })
    });
    vm.reg_method("Ljava/math/BigDecimal;", "pow", "(ILjava/math/MathContext;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); let n = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        if n < 0 || n > 999999999 { return Err(throw_arith(vm, "Invalid operation")); }
        let mut r = BigDecimal { unscaled: BigInt::one(), scale: 0 };
        for _ in 0..n { r = bd_mul(&r, &x); }
        let mc = a.get(2).map(|v| v.as_ref()).unwrap_or(0);
        write_bd(vm, &bd_apply_mc(r, mc_precision(vm, mc), mc_rounding(vm, mc)))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "sqrt", "(Ljava/math/MathContext;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0);
        let d = bd_to_f64(&x);
        if d < 0.0 { return Err(throw_arith(vm, "Square root of negative number")); }
        let s = format!("{}", crate::mathutil::sqrt(d));
        let bd = parse_bigdecimal(&s).map_err(|_| throw_num(vm, "sqrt"))?;
        let mc = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
        write_bd(vm, &bd_apply_mc(bd, mc_precision(vm, mc), mc_rounding(vm, mc)))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "negate", "()Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let mut x = bd_arg(vm, a, 0); x.unscaled = BigInt::neg(&x.unscaled); write_bd(vm, &x)
    });
    vm.reg_method("Ljava/math/BigDecimal;", "abs", "()Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let mut x = bd_arg(vm, a, 0); x.unscaled.sign = x.unscaled.sign.abs(); write_bd(vm, &x)
    });
    vm.reg_method("Ljava/math/BigDecimal;", "plus", "()Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| write_bd(vm, &bd_arg(vm, a, 0)));
    vm.reg_method("Ljava/math/BigDecimal;", "signum", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(bd_arg(vm, a, 0).unscaled.sign)));
    vm.reg_method("Ljava/math/BigDecimal;", "scale", "()I", ACC_PUBLIC, |vm, a| Ok(Val::Int(bd_arg(vm, a, 0).scale)));
    vm.reg_method("Ljava/math/BigDecimal;", "precision", "()I", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0);
        let s = BigInt { sign: 1, mag: x.unscaled.mag.clone() }.to_string_radix(10);
        Ok(Val::Int(s.trim_start_matches('0').len().max(1) as i32))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "scaleByPowerOfTen", "(I)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let mut x = bd_arg(vm, a, 0); x.scale -= a.get(1).map(|v| v.as_int()).unwrap_or(0); write_bd(vm, &x)
    });
    vm.reg_method("Ljava/math/BigDecimal;", "movePointLeft", "(I)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let mut x = bd_arg(vm, a, 0); x.scale += a.get(1).map(|v| v.as_int()).unwrap_or(0); write_bd(vm, &x)
    });
    vm.reg_method("Ljava/math/BigDecimal;", "movePointRight", "(I)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let mut x = bd_arg(vm, a, 0); x.scale -= a.get(1).map(|v| v.as_int()).unwrap_or(0); write_bd(vm, &x)
    });
    vm.reg_method("Ljava/math/BigDecimal;", "setScale", "(I)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); let s = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        if s < x.scale {
            // must be exact
            let drop = x.scale - s;
            let rounded = bd_round_to(&x.unscaled, drop, 7);
            // check exactness
            let factor = BigInt::pow(&BigInt::from_i32(10), drop as u32);
            if !BigInt::rem(&x.unscaled, &factor).is_zero() { return Err(throw_arith(vm, "Rounding necessary")); }
            return write_bd(vm, &BigDecimal { unscaled: rounded, scale: s });
        }
        write_bd(vm, &bd_scale_to(&x, s, 7))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "setScale", "(ILjava/math/RoundingMode;)Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); let s = a.get(1).map(|v| v.as_int()).unwrap_or(0);
        let mode = rm_ordinal(vm, a.get(2).map(|v| v.as_ref()).unwrap_or(0));
        if mode == 7 && s < x.scale {
            let drop = x.scale - s;
            let factor = BigInt::pow(&BigInt::from_i32(10), drop as u32);
            if !BigInt::rem(&x.unscaled, &factor).is_zero() { return Err(throw_arith(vm, "Rounding necessary")); }
        }
        write_bd(vm, &bd_scale_to(&x, s, mode))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "stripTrailingZeros", "()Ljava/math/BigDecimal;", ACC_PUBLIC, |vm, a| {
        write_bd(vm, &bd_strip_trailing_zeros(&bd_arg(vm, a, 0)))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "toPlainString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| {
        let s = bd_to_plain_string(&bd_arg(vm, a, 0)); let r = vm.alloc_string(&s); Ok(Val::Ref(r))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "toString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| {
        let s = bd_to_string(&bd_arg(vm, a, 0)); let r = vm.alloc_string(&s); Ok(Val::Ref(r))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "toEngineeringString", "()Ljava/lang/String;", ACC_PUBLIC, |vm, a| {
        let s = bd_to_string(&bd_arg(vm, a, 0)); let r = vm.alloc_string(&s); Ok(Val::Ref(r))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "doubleValue", "()D", ACC_PUBLIC, |vm, a| Ok(Val::Double(bd_to_f64(&bd_arg(vm, a, 0)))));
    vm.reg_method("Ljava/math/BigDecimal;", "floatValue", "()F", ACC_PUBLIC, |vm, a| Ok(Val::Float(bd_to_f64(&bd_arg(vm, a, 0)) as f32)));
    vm.reg_method("Ljava/math/BigDecimal;", "intValue", "()I", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); let t = bd_scale_to(&x, 0, 1).unscaled; Ok(Val::Int(t.to_i64_wrapping() as i32))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "longValue", "()J", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); let t = bd_scale_to(&x, 0, 1).unscaled; Ok(Val::Long(t.to_i64_wrapping()))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "intValueExact", "()I", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0);
        let t = bd_scale_to(&x, 0, 7);
        let v = t.unscaled.to_i64_wrapping();
        if v < i32::MIN as i64 || v > i32::MAX as i64 { return Err(throw_arith(vm, "Overflow")); }
        Ok(Val::Int(v as i32))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "longValueExact", "()J", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0);
        if x.scale > 0 {
            let factor = BigInt::pow(&BigInt::from_i32(10), x.scale as u32);
            if !BigInt::rem(&x.unscaled, &factor).is_zero() { return Err(throw_arith(vm, "Rounding necessary")); }
        }
        let t = bd_scale_to(&x, 0, 7).unscaled;
        Ok(Val::Long(t.to_i64_wrapping()))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "toBigInteger", "()Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); alloc_bi(vm, bd_scale_to(&x, 0, 1).unscaled)
    });
    vm.reg_method("Ljava/math/BigDecimal;", "toBigIntegerExact", "()Ljava/math/BigInteger;", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0);
        if x.scale > 0 {
            let factor = BigInt::pow(&BigInt::from_i32(10), x.scale as u32);
            if !BigInt::rem(&x.unscaled, &factor).is_zero() { return Err(throw_arith(vm, "Rounding necessary")); }
        }
        alloc_bi(vm, bd_scale_to(&x, 0, 7).unscaled)
    });
    vm.reg_method("Ljava/math/BigDecimal;", "compareTo", "(Ljava/math/BigDecimal;)I", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); let y = bd_arg(vm, a, 1);
        let s = x.scale.max(y.scale);
        let ux = bd_scale_to(&x, s, 7).unscaled; let uy = bd_scale_to(&y, s, 7).unscaled;
        Ok(Val::Int(BigInt::cmp(&ux, &uy)))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "compareTo", "(Ljava/lang/Object;)I", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0); let y = read_bd(vm, a.get(1).map(|v| v.as_ref()).unwrap_or(0));
        let s = x.scale.max(y.scale);
        let ux = bd_scale_to(&x, s, 7).unscaled; let uy = bd_scale_to(&y, s, 7).unscaled;
        Ok(Val::Int(BigInt::cmp(&ux, &uy)))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "equals", "(Ljava/lang/Object;)Z", ACC_PUBLIC, |vm, a| {
        let o = a.get(1).map(|v| v.as_ref()).unwrap_or(0);
        let cls = vm.class_of(o).map(String::from).unwrap_or_default();
        if cls != "Ljava/math/BigDecimal;" { return Ok(Val::Int(0)); }
        let x = bd_arg(vm, a, 0); let y = read_bd(vm, o);
        Ok(Val::Int(if x.scale == y.scale && x.unscaled == y.unscaled { 1 } else { 0 }))
    });
    vm.reg_method("Ljava/math/BigDecimal;", "hashCode", "()I", ACC_PUBLIC, |vm, a| {
        let x = bd_arg(vm, a, 0);
        Ok(Val::Int(x.unscaled.hash_code().wrapping_mul(31).wrapping_add(x.scale)))
    });
}

fn copy_bi(vm: &mut Vm, dst: u32, src: u32) -> Result<(), VmError> {
    let b = read_bi(vm, src);
    vm.set_instance_field(dst, "sign", Val::Int(b.sign))?;
    let arr = vm.alloc_array("[I", b.mag.len(), Val::Int(0))?;
    if let ObjData::Array(ref mut a) = vm.obj_mut(arr)?.data {
        for (i, l) in b.mag.iter().enumerate() { a[i] = Val::Int(*l as i32); }
    }
    vm.set_instance_field(dst, "mag", Val::Ref(arr))?;
    Ok(())
}
fn copy_bd(vm: &mut Vm, dst: u32, src: u32) -> Result<(), VmError> {
    let b = read_bd(vm, src);
    let u = write_bi(vm, &b.unscaled)?;
    vm.set_instance_field(dst, "unscaled", u)?;
    vm.set_instance_field(dst, "scale", Val::Int(b.scale))?;
    Ok(())
}

fn bi_add(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { alloc_bi(vm, BigInt::add(&bi_arg(vm, a, 0), &bi_arg(vm, a, 1))) }
fn bi_sub(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { alloc_bi(vm, BigInt::sub(&bi_arg(vm, a, 0), &bi_arg(vm, a, 1))) }
fn bi_mul(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { alloc_bi(vm, BigInt::mul(&bi_arg(vm, a, 0), &bi_arg(vm, a, 1))) }
fn bi_div(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = bi_arg(vm, a, 0); let y = bi_arg(vm, a, 1);
    if y.is_zero() { return Err(throw_arith(vm, "BigInteger divide by zero")); }
    alloc_bi(vm, BigInt::divmod(&x, &y).0)
}
fn bi_rem(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = bi_arg(vm, a, 0); let y = bi_arg(vm, a, 1);
    if y.is_zero() { return Err(throw_arith(vm, "BigInteger divide by zero")); }
    alloc_bi(vm, BigInt::divmod(&x, &y).1)
}
fn bi_mod(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = bi_arg(vm, a, 0); let y = bi_arg(vm, a, 1);
    if y.is_zero() || y.sign < 0 { return Err(throw_arith(vm, "BigInteger mod by non-positive")); }
    alloc_bi(vm, BigInt::mod_positive(&x, &y))
}
fn bi_gcd(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { alloc_bi(vm, BigInt::gcd(bi_arg(vm, a, 0), bi_arg(vm, a, 1))) }
fn bi_max(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = bi_arg(vm, a, 0); let y = bi_arg(vm, a, 1);
    alloc_bi(vm, if BigInt::cmp(&x, &y) >= 0 { x } else { y })
}
fn bi_min(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> {
    let x = bi_arg(vm, a, 0); let y = bi_arg(vm, a, 1);
    alloc_bi(vm, if BigInt::cmp(&x, &y) <= 0 { x } else { y })
}
fn bi_and(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { alloc_bi(vm, BigInt::bit_op(&bi_arg(vm, a, 0), &bi_arg(vm, a, 1), 0)) }
fn bi_or(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { alloc_bi(vm, BigInt::bit_op(&bi_arg(vm, a, 0), &bi_arg(vm, a, 1), 1)) }
fn bi_xor(vm: &mut Vm, a: &[Val]) -> Result<Val, VmError> { alloc_bi(vm, BigInt::bit_op(&bi_arg(vm, a, 0), &bi_arg(vm, a, 1), 2)) }
