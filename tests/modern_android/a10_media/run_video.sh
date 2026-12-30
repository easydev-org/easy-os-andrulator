#!/usr/bin/env bash
# A10 video-decode gate: libvpx (host prebuilt) encodes a 32x32 solid-color (Y=82,U=104,V=212
# -> RGB ~200,30,40) two-frame VP8 IVF clip; apkrun's videodecode backend (dlopen libvpx.so.12:
# vpx_codec_vp8_dx/dec_init_ver/decode/get_frame + I420->RGBA) decodes it and the gate asserts
# the decoded frame size and mean RGB.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="${TMPDIR:-/tmp}/a10_video"; mkdir -p "$OUT"
IVF="$OUT/probe.ivf"
python3 - "$IVF" <<'PY'
import ctypes, struct, sys
vpx = ctypes.CDLL("libvpx.so.12")
vpx.vpx_codec_vp8_cx.restype = ctypes.c_void_p
vpx.vpx_codec_enc_config_default.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint]; vpx.vpx_codec_enc_config_default.restype = ctypes.c_int
vpx.vpx_codec_enc_init_ver.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint, ctypes.c_int]; vpx.vpx_codec_enc_init_ver.restype = ctypes.c_int
vpx.vpx_codec_encode.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_int64, ctypes.c_ulong, ctypes.c_ulong, ctypes.c_ulong]; vpx.vpx_codec_encode.restype = ctypes.c_int
vpx.vpx_codec_get_cx_data.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]; vpx.vpx_codec_get_cx_data.restype = ctypes.c_void_p
vpx.vpx_img_alloc.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_uint, ctypes.c_uint, ctypes.c_uint]; vpx.vpx_img_alloc.restype = ctypes.c_void_p
vpx.vpx_img_free.argtypes = [ctypes.c_void_p]
w = h = 32; Y, U, V = 82, 104, 212; nframes = 2
iface = vpx.vpx_codec_vp8_cx()
cfg = ctypes.create_string_buffer(4096)
assert vpx.vpx_codec_enc_config_default(iface, cfg, 0) == 0
struct.pack_into("<I", cfg, 12, w); struct.pack_into("<I", cfg, 16, h)
struct.pack_into("<I", cfg, 28, 1); struct.pack_into("<I", cfg, 32, 10)
struct.pack_into("<I", cfg, 40, 0)
ctx = ctypes.create_string_buffer(8 << 20)
assert vpx.vpx_codec_enc_init_ver(ctx, iface, cfg, 0, 12) == 0
img = vpx.vpx_img_alloc(None, 0x102, w, h, 1)  # VPX_IMG_FMT_I420
assert img
p = struct.unpack_from("<4Q", ctypes.string_at(img, 120), 48)
ctypes.memset(p[0], Y, w * h); ctypes.memset(p[1], U, (w//2)*(h//2)); ctypes.memset(p[2], V, (w//2)*(h//2))
frames = []
for i in range(nframes):
    assert vpx.vpx_codec_encode(ctx, img, i, 1, 0, 1) == 0
    it = ctypes.c_void_p(0)
    while True:
        q = vpx.vpx_codec_get_cx_data(ctx, ctypes.byref(it))
        if not q: break
        if ctypes.c_int.from_address(q).value == 0:
            buf = ctypes.c_void_p(); sz = ctypes.c_size_t()
            ctypes.memmove(ctypes.byref(buf), q + 8, 8); ctypes.memmove(ctypes.byref(sz), q + 16, 8)
            frames.append(ctypes.string_at(buf, sz.value))
vpx.vpx_img_free(img)
out = bytearray(b"DKIF" + struct.pack("<HH4sHHIIII", 0, 32, b"VP80", w, h, 10, 1, len(frames), 0))
for i, f in enumerate(frames):
    out += struct.pack("<IQ", len(f), i) + f
open(sys.argv[1], "wb").write(bytes(out))
print("encoded", sys.argv[1], "frames", len(frames), "bytes", len(out))
PY
LOG="${TMPDIR:-/tmp}/a10_video.log"
ANDR_VIDEO_PROBE="$IVF" timeout 60 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$ROOT/tests/phase0/out/boot.dex" > "$LOG" 2>&1 || true
grep -a '^VIDEO_DECODE' "$LOG" | head -1
if grep -aq '^VIDEO_DECODE w=32 h=32 mean_r=199 mean_g=30 mean_b=39 ' "$LOG"; then echo "A10_VIDEO_DECODE_PASS"; else echo "A10_VIDEO_DECODE_FAIL"; tail -8 "$LOG"; exit 1; fi
