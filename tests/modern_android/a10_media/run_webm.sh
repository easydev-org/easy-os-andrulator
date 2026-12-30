#!/usr/bin/env bash
# A10 WebM container gate: libvpx encodes a 32x32 solid (Y=82,U=104,V=212 -> RGB ~199,30,39)
# VP8 keyframe; a minimal EBML/WebM container (EBML header + Segment/Tracks V_VP8 + Cluster/
# SimpleBlock) is built around it; apkrun's videodecode EBML demux + libvpx decoder produce
# VIDEO_DECODE w=32 h=32 mean_r=199 mean_g=30 mean_b=39 -> A10_WEBM_DECODE_PASS.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="${TMPDIR:-/tmp}/a10_webm"; mkdir -p "$OUT"
WEBM="$OUT/probe.webm"
python3 - "$WEBM" <<'PY'
import ctypes, struct, sys
vpx = ctypes.CDLL("libvpx.so.12")
vpx.vpx_codec_vp8_cx.restype = ctypes.c_void_p
vpx.vpx_codec_enc_config_default.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint]; vpx.vpx_codec_enc_config_default.restype = ctypes.c_int
vpx.vpx_codec_enc_init_ver.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint, ctypes.c_int]; vpx.vpx_codec_enc_init_ver.restype = ctypes.c_int
vpx.vpx_codec_encode.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_int64, ctypes.c_ulong, ctypes.c_ulong, ctypes.c_ulong]; vpx.vpx_codec_encode.restype = ctypes.c_int
vpx.vpx_codec_get_cx_data.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]; vpx.vpx_codec_get_cx_data.restype = ctypes.c_void_p
vpx.vpx_img_alloc.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_uint, ctypes.c_uint, ctypes.c_uint]; vpx.vpx_img_alloc.restype = ctypes.c_void_p
vpx.vpx_img_free.argtypes = [ctypes.c_void_p]
w = h = 32; Y, U, V = 82, 104, 212
iface = vpx.vpx_codec_vp8_cx()
cfg = ctypes.create_string_buffer(4096); assert vpx.vpx_codec_enc_config_default(iface, cfg, 0) == 0
struct.pack_into("<I", cfg, 12, w); struct.pack_into("<I", cfg, 16, h); struct.pack_into("<I", cfg, 28, 1); struct.pack_into("<I", cfg, 32, 10); struct.pack_into("<I", cfg, 40, 0)
ctx = ctypes.create_string_buffer(8 << 20); assert vpx.vpx_codec_enc_init_ver(ctx, iface, cfg, 0, 12) == 0
img = vpx.vpx_img_alloc(None, 0x102, w, h, 1); assert img
p = struct.unpack_from("<4Q", ctypes.string_at(img, 120), 48)
ctypes.memset(p[0], Y, w * h); ctypes.memset(p[1], U, (w//2)*(h//2)); ctypes.memset(p[2], V, (w//2)*(h//2))
assert vpx.vpx_codec_encode(ctx, img, 0, 1, 0, 1) == 0
frame = None
it = ctypes.c_void_p(0)
while True:
    q = vpx.vpx_codec_get_cx_data(ctx, ctypes.byref(it))
    if not q: break
    if ctypes.c_int.from_address(q).value == 0:
        buf = ctypes.c_void_p(); sz = ctypes.c_size_t(); ctypes.memmove(ctypes.byref(buf), q + 8, 8); ctypes.memmove(ctypes.byref(sz), q + 16, 8)
        frame = ctypes.string_at(buf, sz.value); break
vpx.vpx_img_free(img)
assert frame
def vint(n):
    for l in range(1, 9):
        if n < (1 << (7*l)) - 1: return (n | (1 << (7*l))).to_bytes(l, 'big')
    raise ValueError
def elem(i, body): return i + vint(len(body)) + body
def ui(v): return v.to_bytes(max(1, (v.bit_length()+7)//8), 'big')
ebml = elem(b'\x1a\x45\xdf\xa3', elem(b'\x42\x86', b'\x01') + elem(b'\x42\xf7', b'\x01') + elem(b'\x42\xf2', b'\x04') + elem(b'\x42\xf3', b'\x08') + elem(b'\x42\x82', b'webm') + elem(b'\x42\x87', b'\x04') + elem(b'\x42\x85', b'\x02'))
video = elem(b'\xe0', elem(b'\xb0', ui(w)) + elem(b'\xba', ui(h)))
entry = elem(b'\xae', elem(b'\xd7', b'\x01') + elem(b'\x73\xc5', b'\x01') + elem(b'\x83', b'\x01') + elem(b'\x86', b'V_VP8') + video)
tracks = elem(b'\x16\x54\xae\x6b', entry)
sb = elem(b'\xa3', b'\x81\x00\x00\x80' + frame)
cluster = elem(b'\x1f\x43\xb6\x75', elem(b'\xe7', b'\x00') + sb)
seg = elem(b'\x18\x53\x80\x67', tracks + cluster)
open(sys.argv[1], 'wb').write(ebml + seg)
print("encoded webm", sys.argv[1], "frame", len(frame), "bytes", len(ebml + seg))
PY
LOG="${TMPDIR:-/tmp}/a10_webm.log"
ANDR_VIDEO_PROBE="$WEBM" timeout 60 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$ROOT/tests/phase0/out/boot.dex" > "$LOG" 2>&1 || true
grep -a '^VIDEO_DECODE' "$LOG" | head -1
if grep -aq '^VIDEO_DECODE w=32 h=32 mean_r=199 mean_g=30 mean_b=39 ' "$LOG"; then echo "A10_WEBM_DECODE_PASS"; else echo "A10_WEBM_DECODE_FAIL"; tail -8 "$LOG"; exit 1; fi
