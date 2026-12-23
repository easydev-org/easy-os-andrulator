//! Minimal no_std floating-point math helpers (no external crates).
#![allow(dead_code)]

pub fn floor(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() { return x; }
    let t = x as i64 as f64;
    if x < 0.0 && t != x { t - 1.0 } else { t }
}
pub fn ceil(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() { return x; }
    let t = x as i64 as f64;
    if x > 0.0 && t != x { t + 1.0 } else { t }
}
pub fn sqrt(x: f64) -> f64 {
    if x < 0.0 { return f64::NAN; }
    if x == 0.0 || x.is_nan() || x.is_infinite() { return x; }
    let mut g = x;
    if g > 1e150 { g = 1e150; }
    for _ in 0..80 { let n = 0.5 * (g + x / g); if (n - g).abs() <= 1e-15 * n { return n; } g = n; }
    g
}
pub fn exp(x: f64) -> f64 {
    if x > 709.0 { return f64::INFINITY; }
    if x < -745.0 { return 0.0; }
    let k = (x / core::f64::consts::LN_2).round_approx() as i32;
    let r = x - (k as f64) * core::f64::consts::LN_2;
    let mut term = 1.0; let mut sum = 1.0;
    for i in 1..24 { term *= r / (i as f64); sum += term; }
    sum * exp2i(k)
}
fn exp2i(k: i32) -> f64 {
    if k >= 0 { let mut v = 1.0; for _ in 0..k { v *= 2.0; } v }
    else { let mut v = 1.0; for _ in 0..(-k) { v *= 0.5; } v }
}
pub fn ln(x: f64) -> f64 {
    if x <= 0.0 { return if x == 0.0 { f64::NEG_INFINITY } else { f64::NAN }; }
    if x.is_nan() || x.is_infinite() { return x; }
    // normalize x = m * 2^e with m in [sqrt(1/2), sqrt(2)]
    let bits = x.to_bits();
    let mut e = (((bits >> 52) & 0x7ff) as i32) - 1023;
    let mut m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    if m > 1.4142135623730951 { m *= 0.5; e += 1; }
    let y = (m - 1.0) / (m + 1.0);
    let y2 = y * y;
    let mut term = y; let mut sum = y;
    let mut k = 1;
    while k < 40 {
        term *= y2;
        let add = term / ((2 * k + 1) as f64);
        sum += add;
        if add.abs() < 1e-17 { break; }
        k += 1;
    }
    2.0 * sum + (e as f64) * core::f64::consts::LN_2
}
pub fn pow(x: f64, y: f64) -> f64 {
    if y == 0.0 { return 1.0; }
    if x == 0.0 { return if y > 0.0 { 0.0 } else { f64::INFINITY }; }
    if y == floor(y) && y.abs() < 1e9 { return powi(x, y as i64); }
    if x < 0.0 { return f64::NAN; }
    exp(y * ln(x))
}
fn powi(mut x: f64, mut n: i64) -> f64 {
    let neg = n < 0; if neg { n = -n; }
    let mut r = 1.0;
    while n > 0 { if n & 1 == 1 { r *= x; } x *= x; n >>= 1; }
    if neg { 1.0 / r } else { r }
}
pub fn sin(x: f64) -> f64 {
    let x = x - (x / (2.0 * core::f64::consts::PI)).round_approx() * 2.0 * core::f64::consts::PI;
    let mut term = x; let mut sum = x; let x2 = x * x;
    for k in 1..16 { term *= -x2 / (((2 * k) * (2 * k + 1)) as f64); sum += term; }
    sum
}
pub fn cos(x: f64) -> f64 { sin(x + core::f64::consts::FRAC_PI_2) }
pub fn tan(x: f64) -> f64 { sin(x) / cos(x) }
pub fn atan(x: f64) -> f64 {
    let mut x = x; let mut sign = 1.0;
    if x < 0.0 { x = -x; sign = -1.0; }
    let inv = x > 1.0;
    if inv { x = 1.0 / x; }
    let x2 = x * x;
    let mut term = x; let mut sum = x;
    for k in 1..40 { term *= -x2; let add = term / ((2 * k + 1) as f64); sum += add; if add.abs() < 1e-17 { break; } }
    let mut r = sum;
    if inv { r = core::f64::consts::FRAC_PI_2 - r; }
    sign * r
}
pub fn atan2(y: f64, x: f64) -> f64 {
    if x > 0.0 { atan(y / x) }
    else if x < 0.0 { if y >= 0.0 { atan(y / x) + core::f64::consts::PI } else { atan(y / x) - core::f64::consts::PI } }
    else if y > 0.0 { core::f64::consts::FRAC_PI_2 } else if y < 0.0 { -core::f64::consts::FRAC_PI_2 } else { 0.0 }
}
trait RoundApprox { fn round_approx(self) -> f64; }
impl RoundApprox for f64 {
    fn round_approx(self) -> f64 { let t = self as i64 as f64; if self >= 0.0 { if self - t >= 0.5 { t + 1.0 } else { t } } else { if t - self >= 0.5 { t - 1.0 } else { t } } }
}
