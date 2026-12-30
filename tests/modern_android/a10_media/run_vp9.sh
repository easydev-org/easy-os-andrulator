#!/usr/bin/env bash
# A10 VP9 (IVF) decode gate: encodes a 3-frame 32x32 VP9 IVF clip with libvpx's VP9 encoder
# (ctypes, no C sources) using distinct YUV colours, then apkrun's videodecode VP9 backend
# (vpx_codec_vp9_dx selected by the IVF fourcc "VP90") decodes all frames and the gate asserts
# size and per-frame mean RGB.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="${TMPDIR:-/tmp}/a10_vp9"; mkdir -p "$OUT"
python3 - "$OUT/probe.vp9.ivf" <<'PY'
import ctypes, struct, sys
vpx = ctypes.CDLL("libvpx.so.12")
vpx.vpx_codec_vp9_cx.restype = ctypes.c_void_p
vpx.vpx_codec_enc_config_default.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint]; vpx.vpx_codec_enc_config_default.restype = ctypes.c_int
vpx.vpx_codec_enc_init_ver.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint, ctypes.c_int]; vpx.vpx_codec_enc_init_ver.restype = ctypes.c_int
vpx.vpx_codec_encode.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_int64, ctypes.c_ulong, ctypes.c_ulong, ctypes.c_ulong]; vpx.vpx_codec_encode.restype = ctypes.c_int
vpx.vpx_codec_get_cx_data.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]; vpx.vpx_codec_get_cx_data.restype = ctypes.c_void_p
vpx.vpx_img_alloc.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_uint, ctypes.c_uint, ctypes.c_uint]; vpx.vpx_img_alloc.restype = ctypes.c_void_p
vpx.vpx_img_free.argtypes = [ctypes.c_void_p]
w = h = 64; COLOURS = [(82, 104, 212), (150, 54, 34), (200, 90, 200)]
iface = vpx.vpx_codec_vp9_cx()
cfg = ctypes.create_string_buffer(8192); assert vpx.vpx_codec_enc_config_default(iface, cfg, 0) == 0
struct.pack_into("<I", cfg, 12, w); struct.pack_into("<I", cfg, 16, h); struct.pack_into("<I", cfg, 28, 1); struct.pack_into("<I", cfg, 32, 10); struct.pack_into("<I", cfg, 40, 0)
ctx = ctypes.create_string_buffer(32 << 20); r = vpx.vpx_codec_enc_init_ver(ctx, iface, cfg, 0, 12); assert r == 0, r
img = vpx.vpx_img_alloc(None, 0x102, w, h, 1); assert img
p = struct.unpack_from("<4Q", ctypes.string_at(img, 120), 48)
frames = []
def drain():
    it = ctypes.c_void_p(0)
    while True:
        q = vpx.vpx_codec_get_cx_data(ctx, ctypes.byref(it))
        if not q: break
        if ctypes.c_int.from_address(q).value == 0:
            buf = ctypes.c_void_p(); sz = ctypes.c_size_t(); ctypes.memmove(ctypes.byref(buf), q + 8, 8); ctypes.memmove(ctypes.byref(sz), q + 16, 8)
            frames.append(ctypes.string_at(buf, sz.value))
for i, (Y, U, V) in enumerate(COLOURS):
    ctypes.memset(p[0], Y, w * h); ctypes.memset(p[1], U, (w//2)*(h//2)); ctypes.memset(p[2], V, (w//2)*(h//2))
    assert vpx.vpx_codec_encode(ctx, img, i, 1, 1 if i == 0 else 0, 1) == 0
    drain()
# flush the encoder: VP9 with lag-in-frames emits the coded frames on the NULL frame
assert vpx.vpx_codec_encode(ctx, None, len(COLOURS), 1, 0, 1) == 0
drain()
vpx.vpx_img_free(img)
out = bytearray(b"DKIF" + struct.pack("<HH4sHHIIII", 0, 32, b"VP90", w, h, 10, 1, len(frames), 0))
for i, f in enumerate(frames): out += struct.pack("<IQ", len(f), i) + f
open(sys.argv[1], "wb").write(bytes(out))
print("encoded vp9 frames", len(frames))
PY
LOG="${TMPDIR:-/tmp}/a10_vp9.log"
ANDR_VIDEO_PROBE="$OUT/probe.vp9.ivf" timeout 60 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$ROOT/tests/phase0/out/boot.dex" > "$LOG" 2>&1 || true
grep -a '^VIDEO_DECODE\|^VIDEO_FRAMES' "$LOG" | head -2 | cut -c1-200
if grep -aq "^VIDEO_DECODE w=64 h=64 mean_r=199 mean_g=30 mean_b=39 " "$LOG" && grep -aq "^VIDEO_FRAMES n=3 means=199,30,39 18,242,18 255,161,132" "$LOG"; then echo "A10_VP9_DECODE_PASS"; else echo "A10_VP9_DECODE_FAIL"; tail -6 "$LOG"; exit 1; fi
