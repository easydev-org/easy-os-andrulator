#!/usr/bin/env python3
"""Performance/stability baseline for the representative APK set: cold start
wall time, rendered pixels, and VM step budget usage via apkrun --profile.

Usage:
  perf_baseline.py run <apk>... [--frames 20]
  perf_baseline.py baseline [-o tests/abi/perf_baseline.json] <apk>...
  perf_baseline.py check [--baseline b.json] <apk>...
"""
import argparse, glob, json, os, re, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
APKRUN = os.path.join(ROOT, "target", "release", "apkrun")
BOOT = os.path.join(ROOT, "tests", "phase0", "out", "boot.dex")
STDLIB = os.path.join(ROOT, "tests", "phase2", "out", "stdlib.dex")
OVERLAY = os.path.join(ROOT, "tests", "phase0", "out", "overlay.dex")
BASELINE = os.path.join(ROOT, "tests", "abi", "perf_baseline.json")


def scenario_step_limit(apk):
    """Per-APK interpreter step budget from scenarios.json (if set)."""
    try:
        sc = json.load(open(os.path.join(ROOT, "tests", "abi", "scenarios.json")))
        entry = sc.get(os.path.basename(apk), {})
        for mode in ("launch", "back", "restart"):
            v = entry.get(mode, {}).get("step_limit")
            if v: return int(v)
    except Exception:
        pass
    return None


def run_one(apk, frames=20, step_limit=15000000):
    tmp = tempfile.mkdtemp(prefix="perf_")
    env = dict(os.environ)
    sl = scenario_step_limit(apk)
    if sl: step_limit = sl
    env.update({
        "ANDR_DATA_DIR": os.path.join(tmp, "data"),
        "ANDR_NO_NET": "1",
        "ANDR_DISPLAY": "360x640",
        "ANDR_MAX_FRAMES": str(frames),
        "ANDR_STEP_LIMIT": str(step_limit),
        "ANDR_EXTRA_DEX": STDLIB + (":" + OVERLAY if os.path.isfile(OVERLAY) else ""),
    })
    t0 = time.time()
    try:
        p = subprocess.run([APKRUN, BOOT, apk], env=env, timeout=120,
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, errors="replace")
        rc, out, err = p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired:
        rc, out, err = 124, "", ""
    wall = int((time.time() - t0) * 1000)
    lit = 0; fbh = None
    for line in out.splitlines():
        m = re.match(r"view (\d+)x(\d+) rendered=(\w+) lit_pixels=(\d+) fb_hash=([0-9a-f]+)", line)
        if m:
            lit = int(m.group(4)); fbh = m.group(5)
    return {"rc": rc, "wall_ms": wall, "lit_pixels": lit, "fb_hash": fbh}


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name in ("run", "baseline", "check"):
        p = sub.add_parser(name)
        p.add_argument("apks", nargs="+")
        p.add_argument("--frames", type=int, default=20)
        if name == "baseline":
            p.add_argument("-o", "--out", default=BASELINE)
        if name == "check":
            p.add_argument("--baseline", default=BASELINE)
    a = ap.parse_args()
    if a.cmd == "run":
        for apk in a.apks:
            print(os.path.basename(apk), json.dumps(run_one(apk, frames=a.frames)))
        return 0
    if a.cmd == "baseline":
        base = {}
        if os.path.isfile(a.out):
            try: base = json.load(open(a.out))
            except Exception: base = {}
        for apk in a.apks:
            n = os.path.basename(apk)
            r = run_one(apk, frames=a.frames)
            base[n] = {"rc": r["rc"], "lit_pixels": r["lit_pixels"], "fb_hash": r["fb_hash"], "wall_ms": r["wall_ms"]}
            print("PERF_BASELINE %s rc=%s wall=%dms lit=%d" % (n, r["rc"], r["wall_ms"], r["lit_pixels"]))
        json.dump(base, open(a.out, "w"), indent=1, sort_keys=True)
        print("PERF_BASELINE_WRITTEN -> %s" % a.out)
        return 0
    if a.cmd == "check":
        if not os.path.isfile(a.baseline):
            print("PERF_BASELINE_MISSING"); return 1
        base = json.load(open(a.baseline))
        fail = False
        for apk in a.apks:
            n = os.path.basename(apk)
            old = base.get(n)
            if not old: print("PERF_NEW %s" % n); continue
            r = run_one(apk, frames=a.frames)
            if r["rc"] != old["rc"] or r["fb_hash"] != old["fb_hash"]:
                print("PERF_DIFF %s rc=%s/%s hash=%s/%s" % (n, old["rc"], r["rc"], old["fb_hash"], r["fb_hash"])); fail = True
                continue
            # fail if wall time regresses more than 3x + 2s
            if r["wall_ms"] > old["wall_ms"] * 3 + 2000:
                print("PERF_SLOW %s %dms -> %dms" % (n, old["wall_ms"], r["wall_ms"])); fail = True
            else:
                print("PERF_PASS %s wall=%dms (base=%dms)" % (n, r["wall_ms"], old["wall_ms"]))
        print("PERF_GATE_FAIL" if fail else "PERF_GATE_PASS")
        return 1 if fail else 0

if __name__ == "__main__":
    sys.exit(main())
