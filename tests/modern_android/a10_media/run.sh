#!/usr/bin/env bash
# A10 media backend gate: AudioTrack software PCM sink + AudioRecord silent source + MediaPlayer.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
export ANDROID_TOOLS="${ANDROID_TOOLS:-/home/easy-os-andrulator/android-tools}"
export FRAMEWORK_RES="${FRAMEWORK_RES:-/usr/share/android-framework-res/framework-res.apk}"
export JAVA_HOME="${JAVA_HOME:-/home/easy-os-andrulator/tools/jdk17}"
export PATH="$JAVA_HOME/bin:$PATH"
bash "$HERE/build_apk.sh" >/dev/null
DATA="${TMPDIR:-/tmp}/a10_data"; rm -rf "$DATA"; mkdir -p "$DATA/data/user/0/app.mediatest/files"
# libvpx-encoded 32x32 solid VP8 IVF clip (Y=82,U=104,V=212 -> RGB ~199,30,39) for the MediaCodec probe
python3 - "$DATA/data/user/0/app.mediatest/files/probe.ivf" <<'PY'
import ctypes, struct, sys
vpx = ctypes.CDLL("libvpx.so.12")
vpx.vpx_codec_vp8_cx.restype = ctypes.c_void_p
vpx.vpx_codec_enc_config_default.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint]; vpx.vpx_codec_enc_config_default.restype = ctypes.c_int
vpx.vpx_codec_enc_init_ver.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint, ctypes.c_int]; vpx.vpx_codec_enc_init_ver.restype = ctypes.c_int
vpx.vpx_codec_encode.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_int64, ctypes.c_ulong, ctypes.c_ulong, ctypes.c_ulong]; vpx.vpx_codec_encode.restype = ctypes.c_int
vpx.vpx_codec_get_cx_data.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]; vpx.vpx_codec_get_cx_data.restype = ctypes.c_void_p
vpx.vpx_img_alloc.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_uint, ctypes.c_uint, ctypes.c_uint]; vpx.vpx_img_alloc.restype = ctypes.c_void_p
vpx.vpx_img_free.argtypes = [ctypes.c_void_p]
w = h = 32; COLOURS = [(82, 104, 212), (150, 54, 34), (200, 90, 200)]
iface = vpx.vpx_codec_vp8_cx()
cfg = ctypes.create_string_buffer(4096); assert vpx.vpx_codec_enc_config_default(iface, cfg, 0) == 0
struct.pack_into("<I", cfg, 12, w); struct.pack_into("<I", cfg, 16, h); struct.pack_into("<I", cfg, 28, 1); struct.pack_into("<I", cfg, 32, 10); struct.pack_into("<I", cfg, 40, 0)
ctx = ctypes.create_string_buffer(8 << 20); assert vpx.vpx_codec_enc_init_ver(ctx, iface, cfg, 0, 12) == 0
img = vpx.vpx_img_alloc(None, 0x102, w, h, 1); assert img
p = struct.unpack_from("<4Q", ctypes.string_at(img, 120), 48)
frames = []
for i, (Y, U, V) in enumerate(COLOURS):
    ctypes.memset(p[0], Y, w * h); ctypes.memset(p[1], U, (w//2)*(h//2)); ctypes.memset(p[2], V, (w//2)*(h//2))
    assert vpx.vpx_codec_encode(ctx, img, i, 1, 0, 1) == 0
    it = ctypes.c_void_p(0)
    while True:
        q = vpx.vpx_codec_get_cx_data(ctx, ctypes.byref(it))
        if not q: break
        if ctypes.c_int.from_address(q).value == 0:
            buf = ctypes.c_void_p(); sz = ctypes.c_size_t(); ctypes.memmove(ctypes.byref(buf), q + 8, 8); ctypes.memmove(ctypes.byref(sz), q + 16, 8)
            frames.append(ctypes.string_at(buf, sz.value))
vpx.vpx_img_free(img)
out = bytearray(b"DKIF" + struct.pack("<HH4sHHIIII", 0, 32, b"VP80", w, h, 10, 1, len(frames), 0))
for i, f in enumerate(frames): out += struct.pack("<IQ", len(f), i) + f
open(sys.argv[1], "wb").write(bytes(out))
PY
LOG="${TMPDIR:-/tmp}/a10_media.log"
ANDR_NO_NET=1 ANDR_DISPLAY=360x640 ANDR_MAX_FRAMES=25 ANDR_STEP_LIMIT=20000000 \
  ANDR_DATA_DIR="$DATA" \
  ANDR_EXTRA_DEX="$ROOT/tests/phase2/out/stdlib.dex:$ROOT/tests/phase0/out/overlay.dex" \
  timeout 120 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$HERE/out/app-unsigned.apk" > "$LOG" 2>&1 || true
grep -a 'a10' "$LOG" | sed 's/^log a10://' | head -8 || true
ok=1
grep -aq 'A10_MEDIA_BACKEND_PASS' "$LOG" || ok=0
# require the real libsndfile decode path (WAV -> PCM16 with zero sample mismatches)
grep -aq 'Decode prepared=true pcmSize=80 rate=8000 ch=1 durMs=5 mismatches=0 ok=true' "$LOG" || ok=0
# require the MediaCodec Java API path too (VP8 decode via libvpx through MediaCodec)
grep -aq 'MediaCodec r1=-2 r2=0 r3=0 r4=0 w=32 h=32 frames=3 means=\[199,30,39, 18,242,18, 255,161,132\] ok=true' "$LOG" || ok=0
if [ "$ok" -eq 1 ]; then echo "A10_MEDIA_BACKEND_PASS"; else echo "A10_MEDIA_BACKEND_FAIL"; tail -20 "$LOG"; exit 1; fi
