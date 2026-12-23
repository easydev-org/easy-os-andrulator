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
OUT="${OUT:-/tmp/andr_phase4}"
TIMEOUT="${RUNTIMEOUT:-60}"
QEMU_MEM="${QEMU_MEM:-256M}"

CFLAGS="-C panic=abort -C relocation-model=pic -C opt-level=2 -C debuginfo=0 -C link-arg=-nostdlib -C link-arg=-static -C link-arg=-no-pie -C link-arg=--image-base=0x8000000000 -C link-arg=--build-id=none"

rm -rf "$OUT"; mkdir -p "$OUT"

echo "[1/4] building boot DEX + Phase 1 APK (kotlinc + d8 + aapt2)"
OUT="$ROOT/tests/phase0/out" bash "$ROOT/tests/phase0/build_dex.sh" >/dev/null
bash "$ROOT/tests/phase2/build_apk.sh" >/dev/null 2>&1 || true
bash "$ROOT/tests/phase4_compose/build_apk.sh" >/dev/null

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
    let app = std::fs::canonicalize("$ROOT/tests/phase4_compose/out/app-unsigned.apk").unwrap();
    let mut f = std::fs::File::create(format!("{}/embed.rs", out)).unwrap();
    writeln!(f, "pub static BOOT_DEX: &[u8] = include_bytes!({:?});", boot.to_string_lossy()).unwrap();
    writeln!(f, "pub static APP_APK: &[u8] = include_bytes!({:?});", app.to_string_lossy()).unwrap();
    let extras = ["$ROOT/tests/phase2/out/stdlib.dex", "$THIRD/rt/classes.dex", "$THIRD/col/colledex/classes.dex", "$THIRD/co/dex/classes.dex", "$ROOT/tests/phase4_compose/out/cdex/classes.dex"];
    let items: Vec<String> = extras.iter().filter(|p| std::path::Path::new(p).exists()).map(|p| {
        let abs = std::fs::canonicalize(p).unwrap();
        format!("include_bytes!({:?})", abs.to_string_lossy())
    }).collect();
    writeln!(f, "pub static APP2_APK: &[u8] = &[];").unwrap();
    writeln!(f, "pub static EXTRA_DEXS: &[&[u8]] = &[{}];", items.join(", ")).unwrap();
}
BEOF
cat > "$OUT/src/.cargo/config.toml" <<CEOF
[build]
target = "$TGT"
[target.$TGT]
rustflags = ["-C","panic=abort","-C","relocation-model=pic","-C","opt-level=2","-C","debuginfo=0","-C","link-arg=-nostdlib","-C","link-arg=-static","-C","link-arg=-no-pie","-C","link-arg=--image-base=0x8000000000","-C","link-arg=--build-id=none"]
CEOF
( cd "$OUT/src" && cargo build --release --offline 2>&1 | grep -E "^error" -A8 | head -40 || true )
SRV="$OUT/src/target/$TGT/release/andrulator"
[ -x "$SRV" ] || { echo "andrulator server build failed"; exit 1; }
ls -l "$SRV"

echo "[3/4] building launcher ($TGT)"
cat > "$OUT/launch.rs" <<'LEOF'
#![no_std]
#![no_main]
#![allow(unsafe_code)]
use easyrt as e;

const SERVER: &[u8] = include_bytes!("andrulator.bin");

fn main() -> ! {
    e::console_write(b"[launch] andrulator phase0\n");
    let t = match e::spawn_suspended_chunks(SERVER, 8) { Some(t) => t, None => { e::log(0xAE01); e::exit(1) } };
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
if tr -d '\000\r' < "$LOG" | grep -q "PHASE4_ANDROID_PASS"; then
  echo "ANDROID_EASYOS_PASS"
else
  echo "ANDROID_EASYOS_FAIL"; exit 1
fi
