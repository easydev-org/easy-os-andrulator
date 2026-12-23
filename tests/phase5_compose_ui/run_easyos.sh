#!/usr/bin/env bash
# run_easyos.sh — Phase 0 end-to-end on QEMU-booted easyos.
#
# The launcher embeds andrulator-server (Rust DEX VM + embedded boot/app DEX)
# and spawns it as the root task's child. No linuxserver, no imagefs, no
# bionic/libart/system_server are involved.
set -eu
export PATH="$HOME/.cargo/bin:$PATH"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TGT=x86_64-unknown-none
EASYRT="${EASYRT:-/root/work/easy-os-easyrt}"
KERNEL="${EASY_KERNEL:-/root/work/easy-os-kernel}/build/kernel.elf"
OUT="${OUT:-/tmp/andr_phase5}"
TIMEOUT="${RUNTIMEOUT:-60}"
QEMU_MEM="${QEMU_MEM:-512M}"

CFLAGS="-C panic=abort -C relocation-model=pic -C opt-level=2 -C debuginfo=0 -C link-arg=-nostdlib -C link-arg=-static -C link-arg=-no-pie -C link-arg=--image-base=0x8000000000 -C link-arg=--build-id=none"

rm -rf "$OUT"; mkdir -p "$OUT"

echo "[1/4] building boot DEX + Phase 1 APK (kotlinc + d8 + aapt2)"
OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null
bash "$ROOT/tests/phase2/build_apk.sh" >/dev/null 2>&1 || true
bash "$ROOT/tests/phase5_compose_ui/build_apk.sh" >/dev/null

echo "[2/4] building andrulator server ($TGT)"
THIRD="${THIRD_PARTY:-/tmp/compose}"
mkdir -p "$OUT/src"
cp -r "$ROOT/crates/andrulator" "$ROOT/crates/apk" "$ROOT/crates/server" "$OUT/src/"
cp "$ROOT/crates/apk/Cargo.toml" "$OUT/src/apk/Cargo.toml"
mkdir -p "$OUT/src/.cargo"
cat > "$OUT/src/Cargo.toml" <<CEOF
[workspace]
resolver = "2"
members = ["andrulator", "apk", "server"]
[profile.release]
panic = "abort"
opt-level = 2
CEOF
sed -i "s#path = \"../andrulator\"#path = \"../andrulator\"#" "$OUT/src/server/Cargo.toml"
sed -i "s#build = \"build.rs\"#build = \"build.rs\"#" "$OUT/src/server/Cargo.toml"
cat > "$OUT/src/server/Cargo.toml" <<CEOF
[package]
name = "andrulator-server"
version = "0.1.0"
edition = "2021"
build = "build.rs"

[[bin]]
name = "andrulator"
path = "src/main.rs"

[dependencies]
andrulator = { path = "../andrulator" }
andrulator-apk = { path = "../apk" }
easyrt = { path = "$EASYRT" }

[profile.release]
panic = "abort"
opt-level = 2
CEOF
cat > "$OUT/src/server/build.rs" <<BEOF
use std::io::Write;
fn main() {
    let out = std::env::var("OUT_DIR").unwrap();
    let boot = std::fs::canonicalize("$ROOT/tests/phase3/out/boot.dex").unwrap();
    let app = std::fs::canonicalize("$ROOT/tests/phase5_compose_ui/out/app-unsigned.apk").unwrap();
    let mut f = std::fs::File::create(format!("{}/embed.rs", out)).unwrap();
    writeln!(f, "pub static BOOT_DEX: &[u8] = include_bytes!({:?});", boot.to_string_lossy()).unwrap();
    writeln!(f, "pub static APP_APK: &[u8] = include_bytes!({:?});", app.to_string_lossy()).unwrap();
    writeln!(f, "pub static APP2_APK: &[u8] = &[];").unwrap();
    writeln!(f, "pub static EXTRA_DEXS: &[&[u8]] = &[];").unwrap();
}
BEOF
cat > "$OUT/src/.cargo/config.toml" <<CEOF
[build]
target = "$TGT"
[target.$TGT]
rustflags = ["-C","panic=abort","-C","relocation-model=pic","-C","opt-level=2","-C","debuginfo=0","-C","link-arg=-nostdlib","-C","link-arg=-static","-C","link-arg=-no-pie","-C","link-arg=--image-base=0x8000000000","-C","link-arg=--build-id=none"]
CEOF
( cd "$OUT/src" && ANDR_EXTRA_DEX_IN_REGION=1 cargo build --release --offline 2>&1 | grep -E "^error" -A8 | head -40 || true )
SRV="$OUT/src/target/$TGT/release/andrulator"
[ -x "$SRV" ] || { echo "andrulator server build failed"; exit 1; }
ls -l "$SRV"

echo "[3/4] building launcher ($TGT)"
python3 - "$OUT" "$ROOT/tests/phase2/out/stdlib.dex" "$THIRD/rt/classes.dex" "$THIRD/col/colledex/classes.dex" "$THIRD/co/dex/classes.dex" "$ROOT/tests/phase5_compose_ui/out/bdex/classes.dex" "$THIRD/uunit/classes.dex" "$THIRD/ugeom/classes.dex" "$THIRD/ugfx/classes.dex" "$THIRD/utext/classes.dex" "$THIRD/uutil/classes.dex" "$THIRD/ui/classes.dex" "$THIRD/fnd/classes.dex" <<'PYB'
import sys, struct, os
out = sys.argv[1]
files = [p for p in sys.argv[2:] if os.path.exists(p)]
blobs = [open(p, "rb").read() for p in files]
n = len(blobs)
hdr = 4 + n * 4 + n * 4
offs = []
pos = (hdr + 4095) & ~4095
for b in blobs:
    offs.append(pos)
    pos += (len(b) + 4095) & ~4095
buf = bytearray(pos)
struct.pack_into("<I", buf, 0, n)
for i, o in enumerate(offs): struct.pack_into("<I", buf, 4 + i * 4, o)
for i, b in enumerate(blobs): struct.pack_into("<I", buf, 4 + n * 4 + i * 4, len(b))
for o, b in zip(offs, blobs): buf[o:o + len(b)] = b
open(os.path.join(out, "andru-db.bin"), "wb").write(buf)
print("db bytes", len(buf), "dexs", n)
PYB
cat > "$OUT/launch.rs" <<'LEOF'
#![no_std]
#![no_main]
#![allow(unsafe_code)]
use easyrt as e;

const SERVER: &[u8] = include_bytes!("andrulator.bin");
const DB: &[u8] = include_bytes!("andru-db.bin");

fn main() -> ! {
    e::console_write(b"[launch] andrulator phase0\n");
    // DEX closure lives in a SharedRegion (server ELF must stay < 8 MiB).
    let pages = ((DB.len() + 4095) / 4096) as u64;
    let rgn = match e::region_create_scatter(pages) { Some(r) => r, None => { e::log(0xAE02); e::exit(1) } };
    let va = match e::region_map(rgn) { Some(v) => v, None => { e::log(0xAE03); e::exit(1) } };
    unsafe { core::ptr::copy_nonoverlapping(DB.as_ptr(), va as *mut u8, DB.len()); }
    let t = match e::spawn_suspended_chunks(SERVER, 8) { Some(t) => t, None => { e::log(0xAE01); e::exit(1) } };
    let _ = e::cap_copy_named(rgn, t as usize, e::CAP_READ | e::CAP_WRITE, b"andru-db");
    // andru-self: the server's own ELF image (with its length in word 0) so it
    // can spawn child service tasks that run the same binary.
    let self_pages = ((SERVER.len() + 8 + 4095) / 4096) as u64;
    let sgn = match e::region_create_scatter(self_pages) { Some(r) => r, None => { e::log(0xAE04); e::exit(1) } };
    let sva = match e::region_map(sgn) { Some(v) => v, None => { e::log(0xAE05); e::exit(1) } };
    unsafe {
        core::ptr::write_volatile(sva as *mut u64, SERVER.len() as u64);
        core::ptr::copy_nonoverlapping(SERVER.as_ptr(), (sva as *mut u8).add(8), SERVER.len());
    }
    let _ = e::cap_copy_named(sgn, t as usize, e::CAP_READ | e::CAP_WRITE, b"andru-self");
    // Startup page carries argv so easyrt's environment accessors work.
    if let Some(sp) = e::build_startup_page(&[b"andrulator"], &[], &[]) { let _ = e::map_into(t as usize, sp, e::STARTUP_VA); }
    e::start_task(t);
    let code = e::wait(t);
    e::console_write(b"[launch] andrulator exit=");
    e::console_put(b'0' + (code & 0xf) as u8);
    e::console_write(b"\n");
    e::exit(if code == 0 { 0 } else { 1 })
}
e::easy_entry!(main);
LEOF
cp "$SRV" "$OUT/andrulator.bin"
rustc --edition 2021 --target $TGT $CFLAGS --extern easyrt="$EASYRT/target/$TGT/release/libeasyrt.rlib" -o "$OUT/launch" "$OUT/launch.rs" 2>&1 | grep -E "^error" -A6 | head -20 || true
[ -x "$OUT/launch" ] || { echo "launcher build failed"; exit 1; }

echo "[4/4] booting easyos KVM"
LOG="$OUT/serial.log"
timeout "$TIMEOUT" qemu-system-x86_64 -machine microvm,accel=kvm -cpu host -smp 1 -m "$QEMU_MEM" \
  -nographic -no-reboot -global virtio-mmio.force-legacy=false \
  -kernel "$KERNEL" -initrd "$OUT/launch" > "$LOG" 2>&1 || true
tr -d '\000\r' < "$LOG" | grep -av '^\[mk\]' | tail -20
if tr -d '\000\r' < "$LOG" | grep -q "PHASE5_ANDROID_PASS"; then
  echo "ANDROID_EASYOS_PASS"
else
  echo "ANDROID_EASYOS_FAIL"; exit 1
fi
