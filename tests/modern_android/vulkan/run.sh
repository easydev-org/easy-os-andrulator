#!/usr/bin/env bash
# A6 P1 Vulkan gate: apkrun's vulkan_probe dlopens libvulkan.so.1 and runs the headless pipeline
# (vkCreateInstance -> vkEnumeratePhysicalDevices -> vkCreateDevice + queue -> host-visible
# VkBuffers -> vkCmdCopyBuffer -> fence -> map/readback).  Verifies a real Vulkan GPU is usable.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
LOG="${TMPDIR:-/tmp}/a6_vulkan.log"
ANDR_VULKAN_PROBE=1 timeout 60 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$ROOT/tests/phase0/out/boot.dex" > "$LOG" 2>&1 || true
grep -a 'VULKAN_PROBE' "$LOG" | head -1 | cut -c1-200
if grep -aq 'VULKAN_PROBE ok' "$LOG" && grep -aq 'copy=ok data=deadbeef0102030405060708090a0b0c' "$LOG"; then echo "A6_VULKAN_PASS"; else echo "A6_VULKAN_FAIL"; tail -6 "$LOG"; exit 1; fi
