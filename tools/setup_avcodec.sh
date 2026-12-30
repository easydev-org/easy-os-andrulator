#!/usr/bin/env bash
# Fetch the host's prebuilt FFmpeg libs (libavcodec 62 / libavutil 60 / libswresample 6 + libx264
# and friends) from the Ubuntu mirror into third_party/avcodec_host/ for the A10 H.264 backend.
# (The shared pod's dpkg database is broken — 'unknown system user redis' — so apt-get install
# ffmpeg fails; the .deb files are extracted directly with dpkg-deb -x.)
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/third_party/avcodec_host"
if [ -f "$OUT/usr/lib/x86_64-linux-gnu/libavcodec.so.62" ]; then exit 0; fi
mkdir -p "$OUT" "$ROOT/tmp/avdeb"
cd "$ROOT/tmp/avdeb"
MIRROR="${UBUNTU_MIRROR:-http://mirrors.huaweicloud.com/ubuntu}"
FILES="
pool/universe/f/ffmpeg/libavcodec62_8.0.1-3ubuntu2_amd64.deb
pool/universe/f/ffmpeg/libavutil60_8.0.1-3ubuntu2_amd64.deb
pool/universe/f/ffmpeg/libswresample6_8.0.1-3ubuntu2_amd64.deb
pool/universe/x/x264/libx264-165_0.165.3222+gitb35605ac-3build1_amd64.deb
pool/universe/x/x265/libx265-215_4.1-4_amd64.deb
pool/universe/x/xvidcore/libxvidcore4_1.3.7-3_amd64.deb
pool/universe/c/codec2/libcodec2-1.2_1.2.0-4_amd64.deb
pool/universe/d/dav1d/libdav1d7_1.5.3-1_amd64.deb
pool/universe/libg/libgsm/libgsm1_1.0.23-2_amd64.deb
pool/universe/r/rust-rav1e/librav1e0.8_0.8.1-7_amd64.deb
pool/universe/s/shine/libshine3_3.1.1-3build1_amd64.deb
pool/universe/s/svt-av1/libsvtav1enc2_2.3.0+dfsg-1build1_amd64.deb
pool/universe/libv/libvpl/libvpl2_2.16.0-1_amd64.deb
pool/universe/z/zvbi/libzvbi0t64_0.2.44-1ubuntu2_amd64.deb
pool/main/a/aom/libaom3_3.13.1-2_amd64.deb
pool/main/j/jpeg-xl/libjxl0.11_0.11.1-6ubuntu4_amd64.deb
pool/main/o/openjpeg2/libopenjp2-7_2.5.4-1_amd64.deb
pool/main/s/snappy/libsnappy1v5_1.2.2-2_amd64.deb
pool/main/libw/libwebp/libwebpmux3_1.5.0-0.1build1_amd64.deb
pool/universe/libs/libsoxr/libsoxr0_0.1.3-4.1_amd64.deb
pool/main/libv/libva/libva2_2.23.0-1ubuntu1_amd64.deb
pool/universe/libv/libva/libva-x11-2_2.23.0-1ubuntu1_amd64.deb
pool/universe/libv/libva/libva-wayland2_2.23.0-1ubuntu1_amd64.deb
pool/universe/libv/libva/libva-drm2_2.23.0-1ubuntu1_amd64.deb
pool/main/libv/libvdpau/libvdpau1_1.5-4_amd64.deb
pool/main/o/ocl-icd/ocl-icd-libopencl1_2.3.4-1_amd64.deb
"
for f in $FILES; do
  b="$(basename "$f")"
  [ -f "$b" ] || timeout 90 curl -s -O "$MIRROR/$f" || true
done
for f in *.deb; do dpkg-deb -x "$f" "$OUT" 2>/dev/null || true; done
ls "$OUT/usr/lib/x86_64-linux-gnu/libavcodec.so.62" >/dev/null && echo "AVCODEC_HOST_READY $OUT"
