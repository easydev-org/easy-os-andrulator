#!/usr/bin/env bash
# Phase 10 on QEMU/KVM easyos: real TrueType font metrics + glyph rasterization
# (DejaVuSans embedded in the Rust runtime), using the boot framework paired
# with kotlin-stdlib DEX.
set -eu
export PATH="$HOME/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TGT=x86_64-unknown-none
EASYRT="${EASYRT:-/root/work/easy-os-easyrt}"
KERNEL="${EASY_KERNEL:-/root/work/easy-os-kernel}/build/kernel.elf"
OUT="${OUT:-/tmp/andr_phase12}"
TIMEOUT="${RUNTIMEOUT:-120}"
QEMU_MEM="${QEMU_MEM:-512M}"
THIRD="${THIRD_PARTY:-/tmp/compose}"
TOOLS="${ANDROID_TOOLS:-/opt/android-tools}"

rm -rf "$OUT"; mkdir -p "$OUT"

echo "[1/4] building framework + Phase 12 APK"
bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null 2>&1 || true
bash "$HERE/build_apk.sh" >/dev/null

echo "[2/4] building andrulator server ($TGT)"
mkdir -p "$OUT/src" "$OUT/src/.cargo"
cp -r "$ROOT/crates/andrulator" "$ROOT/crates/apk" "$ROOT/crates/server" "$OUT/src/"
cat > "$OUT/src/Cargo.toml" <<CEOF
[workspace]
resolver = "2"
members = ["andrulator", "apk", "server"]
[profile.release]
panic = "abort"
opt-level = 2
CEOF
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
CEOF
cat > "$OUT/src/server/build.rs" <<BEOF
use std::io::Write;
fn main() {
    let out = std::env::var("OUT_DIR").unwrap();
    let boot = std::fs::canonicalize("$ROOT/tests/phase0/out/boot.dex").unwrap();
    let app = std::fs::canonicalize("$HERE/out/app-unsigned.apk").unwrap();
    let mut f = std::fs::File::create(format!("{}/embed.rs", out)).unwrap();
    writeln!(f, "pub static BOOT_DEX: &[u8] = include_bytes!({:?});", boot.to_string_lossy()).unwrap();
    writeln!(f, "pub static APP_APK: &[u8] = include_bytes!({:?});", app.to_string_lossy()).unwrap();
    writeln!(f, "pub static APP2_APK: &[u8] = &[];").unwrap();
    writeln!(f, "pub static EXTRA_DEXS: &[&[u8]] = &[];").unwrap();
    writeln!(f, "pub const MAIN_CLASS: &str = \"Lapp/hello/MainActivity;\";").unwrap();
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

echo "[3/4] building launcher with SharedRegion DEX pack"
python3 - "$OUT" "$ROOT/tests/phase2/out/stdlib.dex" <<'PYB'
import sys, struct, os
out = sys.argv[1]
blobs = [open(p, "rb").read() for p in sys.argv[2:] if os.path.exists(p)]
n = len(blobs)
hdr = 4 + n * 8
pos = (hdr + 4095) & ~4095
offs = []
for b in blobs:
    offs.append(pos); pos += (len(b) + 4095) & ~4095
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
    e::console_write(b"[launch] andrulator phase12\n");
    let pages = ((DB.len() + 4095) / 4096) as u64;
    let rgn = match e::region_create_scatter(pages) { Some(r) => r, None => { e::log(0xAE02); e::exit(1) } };
    let va = match e::region_map(rgn) { Some(v) => v, None => { e::log(0xAE03); e::exit(1) } };
    unsafe { core::ptr::copy_nonoverlapping(DB.as_ptr(), va as *mut u8, DB.len()); }
    let t = match e::spawn_suspended_chunks(SERVER, 12) { Some(t) => t, None => { e::log(0xAE01); e::exit(1) } };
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
rustc --edition 2021 --target $TGT -C panic=abort -C relocation-model=pic -C opt-level=2 -C debuginfo=0 -C link-arg=-nostdlib -C link-arg=-static -C link-arg=-no-pie -C link-arg=--image-base=0x8000000000 -C link-arg=--build-id=none --extern easyrt="$EASYRT/target/$TGT/release/libeasyrt.rlib" -o "$OUT/launch" "$OUT/launch.rs" 2>&1 | grep -E "^error" -A6 | head -20 || true
[ -x "$OUT/launch" ] || { echo "launcher build failed"; exit 1; }

echo "[4/4] booting easyos KVM twice with the same virtio-blk disk"
DISK="$OUT/disk.img"
rm -f "$DISK"
dd if=/dev/zero of="$DISK" bs=1M count=4 status=none
qemu_run() {
  local n="$1"
  LOG="$OUT/serial$n.log"
  timeout "$TIMEOUT" qemu-system-x86_64 -machine microvm,accel=kvm -cpu host -smp 1 -m "$QEMU_MEM" \
    -nographic -no-reboot -global virtio-mmio.force-legacy=false \
    -drive id=hd0,file="$DISK",if=none,format=raw -device virtio-blk-device,drive=hd0 \
    -kernel "$KERNEL" -initrd "$OUT/launch" > "$LOG" 2>&1 || true
  tr -d '\000\r' < "$LOG" | grep -av '^\[mk\]' | tail -25
}
qemu_run 1
BOOT1_OK=0
if tr -d '\000\r' < "$OUT/serial1.log" | grep -q "PHASE12_FIRST_BOOT"; then BOOT1_OK=1; fi
qemu_run 2
if [ "$BOOT1_OK" = 1 ] && tr -d '\000\r' < "$OUT/serial2.log" | grep -q "PHASE12_STORAGE_PASS" \
   && tr -d '\000\r' < "$OUT/serial2.log" | grep -q "store: loaded 1 prefs from disk" \
   && tr -d '\000\r' < "$OUT/serial2.log" | grep -q "PHASE12_ANDROID_PASS"; then
  echo "ANDROID_EASYOS_PASS"
else
  echo "ANDROID_EASYOS_FAIL"; exit 1
fi
