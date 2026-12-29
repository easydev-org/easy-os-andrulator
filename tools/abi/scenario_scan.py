#!/usr/bin/env python3
"""Scenario-level behavior gate for real APKs (Android analogue of an
interaction/oracle regression suite).

Runs each APK headless through apkrun with a fixed launch scenario and records
a structured snapshot (exit code, framebuffer hash, activity stack, lifecycle
sequence, visible text runs, SharedPreferences). `check` compares a fresh run
against a stored baseline and fails on any difference.

Usage:
  scenario_scan.py run <apk> [--taps f:x,y;...] [--texts f:id:text;...]
                          [--backs f;...] [--frames N] [--json]
  scenario_scan.py baseline [-o out.json.gz] <apk>...
  scenario_scan.py check [--baseline b.json.gz] <apk>...
"""
import argparse
import gzip
import json
import os
import re
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
APKRUN = os.path.join(ROOT, "target", "release", "apkrun")
BOOT_DEX = os.path.join(ROOT, "tests", "phase0", "out", "boot.dex")
OVERLAY_DEX = os.path.join(ROOT, "tests", "phase0", "out", "overlay.dex")
STDLIB = os.path.join(ROOT, "tests", "phase2", "out", "stdlib.dex")
BASELINE = os.path.join(ROOT, "tests", "abi", "scenario_baseline.json.gz")

SNAP_RE = re.compile(r"^SNAP end (.*)$")
SCENARIOS_PATH = os.path.join(ROOT, "tests", "abi", "scenarios.json")


def load_scenarios():
    if not os.path.isfile(SCENARIOS_PATH):
        return {}
    try:
        return json.load(open(SCENARIOS_PATH))
    except Exception:
        return {}


def _norm_prefs(prefs):
    """Normalize volatile preference values (timestamps / random session ids)
    so persistence comparisons remain meaningful across runs."""
    if not prefs:
        return prefs
    out = []
    for item in prefs.split(","):
        if "=" in item:
            k, v = item.split("=", 1)
            if v.isdigit() and len(v) >= 10:
                v = "<ts>"
            elif len(v) >= 16 and all(c in "0123456789abcdefABCDEF" for c in v):
                v = "<id>"
            elif len(v) >= 16 and all(c in "0123456789abcdefABCDEF-" for c in v):
                v = "<id>"
            out.append(k + "=" + v)
        else:
            out.append(item)
    return ",".join(out)


def _norm_texts(texts):
    """Normalize live clock text (HH:MM) so time-dependent UI doesn't flap."""
    out = []
    for t in texts:
        t2 = re.sub(r"\b\d{1,2}:\d{2}\b", "<time>", t)
        out.append(t2)
    return out


def parse_snapshot(stdout):
    out = {"view": None, "rc_hash": None, "snap": {}, "texts": []}
    for line in stdout.splitlines():
        if line.startswith("view "):
            m = re.match(r"view (\d+)x(\d+) rendered=(\w+) lit_pixels=(\d+) fb_hash=([0-9a-f]+)", line)
            if m:
                out["view"] = int(m.group(1))
                out["view_h"] = int(m.group(2))
                out["rendered"] = m.group(3) == "true"
                out["lit_pixels"] = int(m.group(4))
                out["fb_hash"] = m.group(5)
        elif line.startswith("SNAP_TEXT "):
            s = line[len("SNAP_TEXT "):].strip()
            try:
                out["texts"].append(json.loads(s))
            except Exception:
                out["texts"].append(s.strip('"'))
        elif "SNAP end " in line:
            idx = line.index("SNAP end ")
            rest = line[idx + len("SNAP end "):]
            m = re.search(r"(?:^|\s)texts=(.*?)(?:\s(?:prefs|finishing|frame|top|stack|life)=|$)", rest)
            if m:
                out["snap"]["texts"] = m.group(1)
            for tok in ("frame", "top", "stack", "life", "prefs", "finishing"):
                m = re.search(r"(?:^|\s)%s=(\S*)" % tok, rest)
                if m:
                    out["snap"][tok] = m.group(1)
    if out["snap"].get("texts"):
        out["texts"] = [t for t in out["snap"]["texts"].split("|") if t and t != "<none>"]
    return out


def run_apk(apk, taps="", texts="", backs="", frames=25, timeout=120, step_limit=15000000, extra=None, data_dir=None):
    tmp = tempfile.mkdtemp(prefix="scn_")
    data = data_dir or os.path.join(tmp, "data")
    env = dict(os.environ)
    env.update({
        "ANDR_DATA_DIR": data,
        "ANDR_NO_NET": "1",
        "ANDR_DISPLAY": "360x640",
        "ANDR_MAX_FRAMES": str(frames),
        "ANDR_EXTRA_DEX": STDLIB + (":" + OVERLAY_DEX if os.path.isfile(OVERLAY_DEX) else ""),
        "ANDR_STEP_LIMIT": str(step_limit),
    })
    if taps:
        env["ANDR_TAPS"] = taps
    if texts:
        env["ANDR_TEXTS"] = texts
    if backs:
        env["ANDR_BACKS"] = backs
    restart_flag = False
    if extra:
        for k, v in extra.items():
            if k == "restart":
                restart_flag = bool(v)
            else:
                env[k] = str(v)
    t0 = time.time()
    timed_out = False
    try:
        p = subprocess.run([APKRUN, BOOT_DEX, apk], env=env, timeout=timeout,
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, errors="replace")
        rc = p.returncode
        stdout, stderr = p.stdout, p.stderr
    except subprocess.TimeoutExpired as e:
        timed_out = True
        rc = 124
        stdout = (e.stdout or b"").decode("utf-8", "replace") if isinstance(e.stdout, bytes) else (e.stdout or "")
        stderr = (e.stderr or b"").decode("utf-8", "replace") if isinstance(e.stderr, bytes) else (e.stderr or "")
    dt_ms = int((time.time() - t0) * 1000)
    info = parse_snapshot(stdout)
    err = ""
    for line in stderr.splitlines():
        if "vm error" in line or "vm exception" in line or "[fatal]" in line:
            err = line.strip()[:200]
            break
    info["rc"] = rc
    info["timed_out"] = timed_out
    info["error"] = err
    info["wall_ms"] = dt_ms
    if restart_flag:
        env2 = dict(env); env2["ANDR_DATA_DIR"] = data
        try:
            p2 = subprocess.run([APKRUN, BOOT_DEX, apk], env=env2, timeout=timeout,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, errors="replace")
            info2 = parse_snapshot(p2.stdout)
            err2 = ""
            for line in p2.stderr.splitlines():
                if "vm error" in line or "vm exception" in line or "[fatal]" in line:
                    err2 = line.strip()[:200]; break
            info2.update({"rc": p2.returncode, "timed_out": False, "error": err2})
        except subprocess.TimeoutExpired:
            info2 = {"rc": 124, "texts": [], "snap": {}}
        # merge: second run result + first-run lifecycle
        info2["restart_ok"] = (info["rc"] == 0 and info2.get("rc") == 0)
        info2["first_rc"] = info["rc"]
        return info2
    return info


def scenario_for(apk, mode, scenarios=None):
    sc = (scenarios or load_scenarios()).get(os.path.basename(apk), {})
    spec = sc.get(mode)
    if spec is not None:
        return dict(spec)
    if mode == "back":
        return {"backs": "8"}
    if mode == "restart":
        return {"frames": 25, "restart": True}
    if mode == "launch":
        return {}
    return None


def cmd_run(args):
    info = run_apk(args.apk, taps=args.taps, texts=args.texts, backs=args.backs,
                  frames=args.frames, timeout=args.timeout)
    print(json.dumps(info, indent=1, sort_keys=True))
    return 0 if info["rc"] == 0 else 1


def _load(path):
    if path.endswith(".gz"):
        with gzip.open(path, "rt") as f:
            return json.load(f)
    return json.load(open(path))


def _save(obj, path):
    if path.endswith(".gz"):
        with gzip.open(path, "wt") as f:
            json.dump(obj, f, separators=(",", ":"), sort_keys=True)
    else:
        json.dump(obj, open(path, "w"), indent=1, sort_keys=True)


def cmd_baseline(args):
    base = {}
    if os.path.isfile(args.out):
        try:
            base = _load(args.out)
        except Exception:
            base = {}
    scenarios = load_scenarios()
    for apk in args.apks:
        name = os.path.basename(apk)
        entry = {}
        sc = scenarios.get(name, {})
        modes = ["launch", "back"] + [m for m in sc.keys() if m not in ("launch", "back")]
        for mode in modes:
            kw = scenario_for(apk, mode, scenarios)
            if kw is None:
                continue
            kw.setdefault("frames", args.frames)
            extra = {"restart": kw.pop("restart", False)} if kw.get("restart") else None
            if kw.get("restart"): kw.pop("restart")
            info = run_apk(apk, extra=extra, **kw)
            info.pop("wall_ms", None)
            entry[mode] = info
            print("SCENARIO_BASELINE %s/%s rc=%d texts=%d hash=%s" % (
                name, mode, info["rc"], len(info["texts"]), info.get("fb_hash")))
        base[name] = entry
    _save(base, args.out)
    print("SCENARIO_BASELINE_WRITTEN -> %s (%d APKs)" % (args.out, len(base)))
    return 0


def cmd_check(args):
    if not os.path.isfile(args.baseline):
        print("SCENARIO_BASELINE_MISSING (run: scenario_scan.py baseline <apk>...)")
        return 1
    base = _load(args.baseline)
    fail = False
    for apk in args.apks:
        name = os.path.basename(apk)
        b = base.get(name)
        if b is None:
            print("SCENARIO_NEW %s (not in baseline)" % name)
            continue
        scenarios = load_scenarios()
        for mode in b.keys():
            kw = scenario_for(apk, mode, scenarios)
            if kw is None:
                continue
            kw.setdefault("frames", args.frames)
            extra = {"restart": kw.pop("restart", False)} if kw.get("restart") else None
            if kw.get("restart"): kw.pop("restart")
            cur = run_apk(apk, extra=extra, **kw)
            old = b[mode]
            errs = []
            if cur["rc"] != old["rc"]:
                errs.append("rc %s -> %s" % (old["rc"], cur["rc"]))
            if cur.get("fb_hash") != old.get("fb_hash"):
                errs.append("fb_hash %s -> %s" % (old.get("fb_hash"), cur.get("fb_hash")))
            if _norm_texts(cur["texts"]) != _norm_texts(old["texts"]):
                errs.append("texts %d -> %d" % (len(old["texts"]), len(cur["texts"])))
            for k in ("top", "stack", "life", "finishing", "restart_ok", "first_rc"):
                if cur["snap"].get(k) != old["snap"].get(k):
                    errs.append("%s mismatch" % k)
            if _norm_prefs(cur["snap"].get("prefs", "")) != _norm_prefs(old["snap"].get("prefs", "")):
                errs.append("prefs mismatch")
            if _norm_texts(cur["texts"]) != _norm_texts(old["texts"]):
                # report first text difference for quick triage
                old_t = old["texts"]; cur_t = cur["texts"]
                for i in range(max(len(old_t), len(cur_t))):
                    x = old_t[i] if i < len(old_t) else "<none>"
                    y = cur_t[i] if i < len(cur_t) else "<none>"
                    if x != y:
                        errs.append("first text diff [%d] %r -> %r" % (i, x, y))
                        break
            if errs:
                fail = True
                print("SCENARIO_DIFF %s/%s: %s" % (name, mode, "; ".join(errs)))
            else:
                print("SCENARIO_PASS %s/%s" % (name, mode))
    if fail:
        print("SCENARIO_GATE_FAIL")
        return 1
    print("SCENARIO_GATE_PASS")
    return 0


def cmd_stability(args):
    """Repeated restart-stability gate: run the `restart` scenario (launch on an
    existing data dir) `repeat` times per APK, in the same data dir, and require
    rc=0 for every run. Catches crashes that only appear on persisted state
    (e.g. the Nextcloud second-launch crash fixed in 5e41cf6)."""
    scenarios = load_scenarios()
    fail = False
    for apk in args.apks:
        name = os.path.basename(apk)
        spec = dict((scenarios.get(name) or {}).get("restart") or {})
        frames = int(spec.get("frames", 25))
        kw = {}
        for k in ("taps", "texts", "backs"):
            if spec.get(k): kw[k] = str(spec[k])
        data_dir = tempfile.mkdtemp(prefix="stab_")
        rcs = []
        for i in range(args.repeat):
            info = run_apk(apk, frames=frames, step_limit=int(spec.get("step_limit", 15000000)),
                           data_dir=data_dir, **kw)
            rcs.append(info["rc"])
            if info["rc"] != 0:
                print("STABILITY_FAIL %s run=%d rc=%s err=%s" % (name, i + 1, info["rc"], (info.get("error") or "")[:120]))
                fail = True
                break
        if not fail:
            print("STABILITY_PASS %s runs=%d" % (name, args.repeat))
    print("STABILITY_GATE_FAIL" if fail else "STABILITY_GATE_PASS")
    return 1 if fail else 0


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("apk")
    r.add_argument("--taps", default="")
    r.add_argument("--texts", default="")
    r.add_argument("--backs", default="")
    r.add_argument("--frames", type=int, default=25)
    r.add_argument("--timeout", type=int, default=120)
    r.add_argument("--json", action="store_true")
    r.set_defaults(func=cmd_run)
    b = sub.add_parser("baseline")
    b.add_argument("apks", nargs="+")
    b.add_argument("-o", "--out", default=BASELINE)
    b.add_argument("--frames", type=int, default=25)
    b.set_defaults(func=cmd_baseline)
    c = sub.add_parser("check")
    c.add_argument("apks", nargs="+")
    c.add_argument("--baseline", default=BASELINE)
    c.add_argument("--frames", type=int, default=25)
    c.set_defaults(func=cmd_check)
    st = sub.add_parser("stability")
    st.add_argument("apks", nargs="+")
    st.add_argument("--repeat", type=int, default=3)
    st.set_defaults(func=cmd_stability)
    args = ap.parse_args()
    sys.exit(args.func(args))


if __name__ == "__main__":
    main()
