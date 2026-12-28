#!/usr/bin/env python3
"""Framework implementation coverage trend report (P2).

Tracks, for each Android package, the number of real vs shallow (return-default)
methods in our boot.dex, plus the SDK declaration surface, so progress is
measurable over time (analogue of darwulator's conformance coverage).

Usage:
  coverage_trend.py report [--json]
  coverage_trend.py baseline [-o tests/abi/coverage_baseline.json]
  coverage_trend.py check [--baseline tests/abi/coverage_baseline.json]
"""
import argparse, gzip, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import gap_scan as gs
import behavior_report as br

BASELINE = os.path.join(ROOT, "tests", "abi", "coverage_baseline.json")


def snapshot():
    cov = br.framework_coverage()
    total_real = sum(v["real"] for v in cov.values())
    total_shallow = sum(v["shallow"] for v in cov.values())
    total_ov = sum(v["overlay_shallow"] for v in cov.values())
    boot = gs.parse_dex_method_bodies(open(os.path.join(ROOT, "tests", "phase0", "out", "boot.dex"), "rb").read())
    overlay_path = os.path.join(ROOT, "tests", "phase0", "out", "overlay.dex")
    ov_bodies = gs.parse_dex_method_bodies(open(overlay_path, "rb").read()) if os.path.isfile(overlay_path) else {}
    overlay_real = sum(1 for k, v in ov_bodies.items() if k.startswith("Landroid/") and v == "real")
    return {
        "packages": cov,
        "totals": {
            "real": total_real,
            "shallow": total_shallow,
            "overlay_shallow": total_ov,
            "overlay_real": overlay_real,
            "pct": round(100.0 * total_real / max(1, total_real + total_shallow), 2),
        },
    }


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("report")
    r.add_argument("--json", action="store_true")
    r.add_argument("--top", type=int, default=30)
    b = sub.add_parser("baseline")
    b.add_argument("-o", "--out", default=BASELINE)
    c = sub.add_parser("check")
    c.add_argument("--baseline", default=BASELINE)
    a = ap.parse_args()
    snap = snapshot()
    t = snap["totals"]
    if a.cmd == "report":
        if a.json:
            print(json.dumps(snap, indent=1, sort_keys=True))
            return 0
        print("FRAMEWORK_COVERAGE real=%d shallow=%d pct=%.2f%% overlay_shallow=%d overlay_real=%d" % (
            t["real"], t["shallow"], t["pct"], t["overlay_shallow"], t["overlay_real"]))
        for pkg in sorted(snap["packages"], key=lambda k: -snap["packages"][k]["real"])[:a.top]:
            v = snap["packages"][pkg]
            print("COVERAGE %-26s real=%4d shallow=%4d pct=%5.1f%% overlay=%5d" % (
                pkg, v["real"], v["shallow"], v["pct"], v["overlay_shallow"]))
        return 0
    if a.cmd == "baseline":
        json.dump(snap, open(a.out, "w"), indent=1, sort_keys=True)
        print("COVERAGE_BASELINE_WRITTEN real=%d shallow=%d pct=%.2f%% -> %s" % (
            t["real"], t["shallow"], t["pct"], a.out))
        return 0
    if a.cmd == "check":
        if not os.path.isfile(a.baseline):
            print("COVERAGE_BASELINE_MISSING")
            return 1
        old = json.load(open(a.baseline))
        ot = old["totals"]
        fail = False
        if t["real"] < ot["real"]:
            print("COVERAGE_REGRESSION real %d -> %d" % (ot["real"], t["real"]))
            fail = True
        if t["pct"] + 0.05 < ot["pct"]:
            print("COVERAGE_REGRESSION pct %.2f%% -> %.2f%%" % (ot["pct"], t["pct"]))
            fail = True
        if fail:
            print("COVERAGE_GATE_FAIL")
            return 1
        print("COVERAGE_GATE_PASS real=%d (base=%d) shallow=%d pct=%.2f%% (base=%.2f%%)" % (
            t["real"], ot["real"], t["shallow"], t["pct"], ot["pct"]))
        return 0


if __name__ == "__main__":
    sys.exit(main())
