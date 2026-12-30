#!/usr/bin/env bash
# A6 P2 gate: a real Android-style .so importing Vulkan entry points (vkCreateInstance /
# vkEnumeratePhysicalDevices / vkGetPhysicalDeviceProperties) resolves through andrebionic's
# vulkan_min forwarders (dlopen libvulkan.so.1) and enumerates the host NVIDIA GPU.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="${TMPDIR:-/tmp}/a6_vulkan_so"; mkdir -p "$OUT"
BIN="$ROOT/target/release/examples/load_so"
[ -x "$BIN" ] || (cd "$ROOT" && cargo build --release -p andrelf --example load_so --offline >/dev/null 2>&1)
cc -O1 -shared -fPIC -Wl,--allow-shlib-undefined -o "$OUT/libvkprobe.so" "$HERE/vk_so_probe.c"
"$BIN" "$OUT/libvkprobe.so" > "$OUT/out.txt" 2>&1 || true
grep -a 'ANDRELF_LOADED\|VK_SO_PROBE' "$OUT/out.txt" | head -2 | cut -c1-160
if grep -aq 'unresolved=\[\]' "$OUT/out.txt" && grep -aq 'VK_SO_PROBE=0' "$OUT/out.txt"; then echo "A6_VULKAN_SYMS_PASS"; else echo "A6_VULKAN_SYMS_FAIL"; tail -8 "$OUT/out.txt"; exit 1; fi
