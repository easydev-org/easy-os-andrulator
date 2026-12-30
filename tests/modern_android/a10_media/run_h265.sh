#!/usr/bin/env bash
# A10 H.265/HEVC decode gate: libx265 via the host's prebuilt FFmpeg libavcodec (fetched into
# third_party/avcodec_host by tools/setup_avcodec.sh) encodes a 64x64 solid (Y=82,U=104,V=212)
# Annex-B HEVC stream; apkrun's videodecode HEVC backend (AV_CODEC_ID_HEVC=173, per-access-unit
# feed: VPS/SPS/PPS + slice) decodes it and the gate asserts size and mean RGB.
set -eu
export PATH="$HOME/.cargo/bin:$PATH:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
bash "$ROOT/tools/setup_avcodec.sh" >/dev/null 2>&1 || true
AVDIR="$ROOT/third_party/avcodec_host/usr/lib/x86_64-linux-gnu"
[ -f "$AVDIR/libavcodec.so.62" ] || { echo "A10_H265_DECODE_FAIL (no host libavcodec)"; exit 1; }
[ -f "$AVDIR/libx265.so.215" ] || { echo "A10_H265_DECODE_FAIL (no libx265)"; exit 1; }
OUT="${TMPDIR:-/tmp}/a10_h265"; mkdir -p "$OUT"
cat > "$OUT/enc265.c" <<'C'
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <dlfcn.h>
typedef struct { int num, den; } AVR;
int main(int argc, char **argv) {
    const char *D = argv[2];
    const char *libs[] = {"libx265.so.215", "libx264.so.165", "libavutil.so.60", "libswresample.so.6", "libavcodec.so.62"};
    for (int i = 0; i < 5; i++) { char p[512]; snprintf(p, sizeof p, "%s/%s", D, libs[i]); dlopen(p, RTLD_NOW | RTLD_GLOBAL); }
    void *(*find_enc)(const char *) = dlsym(RTLD_DEFAULT, "avcodec_find_encoder_by_name");
    void *(*alloc_ctx)(void *) = dlsym(RTLD_DEFAULT, "avcodec_alloc_context3");
    int (*open2)(void *, void *, void **) = dlsym(RTLD_DEFAULT, "avcodec_open2");
    void *(*frame_alloc)(void) = dlsym(RTLD_DEFAULT, "av_frame_alloc");
    int (*frame_get_buffer)(void *, int) = dlsym(RTLD_DEFAULT, "av_frame_get_buffer");
    void *(*pkt_alloc)(void) = dlsym(RTLD_DEFAULT, "av_packet_alloc");
    int (*send_frame)(void *, void *) = dlsym(RTLD_DEFAULT, "avcodec_send_frame");
    int (*recv_pkt)(void *, void *) = dlsym(RTLD_DEFAULT, "avcodec_receive_packet");
    void (*pkt_unref)(void *) = dlsym(RTLD_DEFAULT, "av_packet_unref");
    void *codec = find_enc("libx265");
    if (!codec) { fprintf(stderr, "no libx265 encoder\n"); return 1; }
    void *ctx = alloc_ctx(codec);
    int w = 64, h = 64, pix = 0;
    AVR tb = {1, 10}; memcpy((char*)ctx + 84, &tb, sizeof tb);
    AVR frate = {10, 1}; memcpy((char*)ctx + 100, &frate, sizeof frate);
    *(int*)((char*)ctx + 112) = w; *(int*)((char*)ctx + 116) = h; *(int*)((char*)ctx + 136) = pix;
    if (open2(ctx, codec, NULL) < 0) { fprintf(stderr, "open2 failed\n"); return 1; }
    void *fr = frame_alloc();
    *(int*)((char*)fr + 104) = w; *(int*)((char*)fr + 108) = h; *(int*)((char*)fr + 116) = pix;
    if (frame_get_buffer(fr, 32) < 0) { fprintf(stderr, "get_buffer failed\n"); return 1; }
    void **planes = (void**)((char*)fr + 0); int *ls = (int*)((char*)fr + 64);
    memset(planes[0], 82, ls[0]*h); memset(planes[1], 104, ls[1]*(h/2)); memset(planes[2], 212, ls[2]*(h/2));
    void *pkt = pkt_alloc();
    FILE *f = fopen(argv[1], "wb"); int n = 0;
    for (int i = 0; i < 12; i++) {
        *(int64_t*)((char*)fr + 136) = i;
        int r = send_frame(ctx, i < 10 ? (void*)fr : NULL);
        if (r < 0 && r != -11) break;
        while ((r = recv_pkt(ctx, pkt)) == 0) {
            uint8_t *d = *(uint8_t**)((char*)pkt + 24); int sz = *(int*)((char*)pkt + 32);
            fwrite(d, 1, sz, f); n++; pkt_unref(pkt);
        }
    }
    fclose(f);
    fprintf(stderr, "encoded %d HEVC packets\n", n);
    return n > 0 ? 0 : 1;
}
C
cc -O1 -o "$OUT/enc265" "$OUT/enc265.c" -ldl
LD_LIBRARY_PATH="$AVDIR" "$OUT/enc265" "$OUT/probe.h265" "$AVDIR" 2>&1 | tail -1
LOG="${TMPDIR:-/tmp}/a10_h265.log"
ANDR_VIDEO_PROBE="$OUT/probe.h265" timeout 60 "$ROOT/target/release/apkrun" "$ROOT/tests/phase0/out/boot.dex" "$ROOT/tests/phase0/out/boot.dex" > "$LOG" 2>&1 || true
grep -a '^VIDEO_DECODE' "$LOG" | head -1
if grep -aq '^VIDEO_DECODE w=64 h=64 mean_r=199 mean_g=30 mean_b=39 ' "$LOG"; then echo "A10_H265_DECODE_PASS"; else echo "A10_H265_DECODE_FAIL"; tail -8 "$LOG"; exit 1; fi
