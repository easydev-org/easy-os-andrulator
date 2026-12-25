#!/usr/bin/env python3
"""S5.0 boundary audit: where is each framework class implemented?

Answers three questions for the "Rust-first" refactor (S5):
  1. which android.* classes are registered in Rust (java.rs / javautil.rs /
     fileio.rs) vs authored in Kotlin (tests/phase0/framework/*.kt) vs
     auto-generated stubs (gen/*.kt)?
  2. how many Kotlin `external fun` bridges cross into Rust, and which?
  3. what is the size split (lines) between Rust and Kotlin per area?

Writes a human report; `--json` emits machine-readable data for tracking.
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RUST_DIR = os.path.join(ROOT, "crates", "andrulator", "src")
FW_DIR = os.path.join(ROOT, "tests", "phase0", "framework")
GEN_DIR = os.path.join(FW_DIR, "gen")


def desc_to_name(d):
    # Landroid/view/View$Inner; -> android.view.View$Inner
    return d[1:-1].replace("/", ".")


def scan_rust():
    classes = set()
    methods = 0
    for f in ("java.rs", "javautil.rs", "fileio.rs", "net.rs", "regex.rs"):
        p = os.path.join(RUST_DIR, f)
        if not os.path.isfile(p):
            continue
        src = open(p, errors="replace").read()
        classes.update(re.findall(r'"(Landroid/[A-Za-z0-9/_$]+;)"', src))
        methods += len(re.findall(r'(?:reg_method|register_native)\("Landroid/', src))
    return classes, methods


def kotlin_classes(path):
    out = {}
    if not os.path.isfile(path):
        return out
    src = open(path, errors="replace").read()
    pkg = re.search(r"^package\s+([\w.]+)", src, re.M)
    pkg = pkg.group(1) if pkg else ""
    # top-level type declarations (approximate): class/interface/object/enum
    for m in re.finditer(r"^(?:open |abstract |sealed |data |enum |annotation )*(?:class|interface|object)\s+([A-Za-z_][A-Za-z0-9_]*)", src, re.M):
        name = m.group(1)
        full = (pkg + "." + name) if pkg else name
        out[full] = os.path.basename(path)
    return out


def scan_kotlin():
    hand = {}
    for fn in sorted(os.listdir(FW_DIR)):
        if fn.endswith(".kt"):
            hand.update(kotlin_classes(os.path.join(FW_DIR, fn)))
    gen = {}
    if os.path.isdir(GEN_DIR):
        for fn in sorted(os.listdir(GEN_DIR)):
            if fn.endswith(".kt"):
                gen.update(kotlin_classes(os.path.join(GEN_DIR, fn)))
    externs = []
    for fn in sorted(os.listdir(FW_DIR)):
        p = os.path.join(FW_DIR, fn)
        if not fn.endswith(".kt") or not os.path.isfile(p):
            continue
        src = open(p, errors="replace").read()
        # external fun nativeX(args): Ret
        for m in re.finditer(r"external\s+fun\s+([A-Za-z0-9_]+)\s*\(([^)]*)\)\s*:\s*([A-Za-z0-9_?<>]+)", src):
            externs.append((fn, m.group(1), m.group(3)))
    return hand, gen, externs


def line_counts():
    rust = 0
    for dn, _, fns in os.walk(RUST_DIR):
        for fn in fns:
            if fn.endswith(".rs"):
                rust += sum(1 for _ in open(os.path.join(dn, fn), errors="replace"))
    kt_hand = 0
    for fn in os.listdir(FW_DIR):
        if fn.endswith(".kt"):
            kt_hand += sum(1 for _ in open(os.path.join(FW_DIR, fn), errors="replace"))
    kt_gen = 0
    if os.path.isdir(GEN_DIR):
        for fn in os.listdir(GEN_DIR):
            if fn.endswith(".kt"):
                kt_gen += sum(1 for _ in open(os.path.join(GEN_DIR, fn), errors="replace"))
    return rust, kt_hand, kt_gen


def main():
    rust_cls, rust_methods = scan_rust()
    hand, gen, externs = scan_kotlin()
    rust_names = {desc_to_name(d): d for d in rust_cls}
    overlap = sorted(set(rust_names) & (set(hand) | set(gen)))
    only_rust = sorted(set(rust_names) - (set(hand) | set(gen)))
    data = {
        "rust_android_classes": len(rust_names),
        "kotlin_hand_classes": len(hand),
        "kotlin_gen_classes": len(gen),
        "overlap": overlap,
        "only_in_rust": only_rust,
        "kotlin_external_bridges": len(externs),
        "rust_android_registrations": rust_methods,
    }
    if "--json" in sys.argv:
        print(json.dumps(data, indent=1, sort_keys=True))
        return 0
    rust_lines, kt_hand_lines, kt_gen_lines = line_counts()
    print("== S5.0 Rust-first boundary audit ==")
    print("Rust (crates/andrulator/src): %d lines, %d android.* classes, %d android registrations" % (
        rust_lines, len(rust_names), rust_methods))
    print("Kotlin hand framework: %d lines, %d top-level types" % (kt_hand_lines, len(hand)))
    print("Kotlin generated stubs: %d lines, %d top-level types" % (kt_gen_lines, len(gen)))
    print("Kotlin -> Rust `external fun` bridges: %d" % len(externs))
    print("android.* classes in BOTH Rust and Kotlin: %d" % len(overlap))
    for n in overlap[:60]:
        print("  overlap %s" % n)
    print("android.* classes ONLY in Rust: %d" % len(only_rust))
    for n in only_rust[:60]:
        print("  rust-only %s" % n)
    print("-- Kotlin external bridges by owner (top 20):")
    from collections import Counter
    c = Counter(fn for fn, _n, _r in externs)
    for fn, n in c.most_common(20):
        print("  %3d  %s" % (n, fn))
    return 0


if __name__ == "__main__":
    sys.exit(main())
