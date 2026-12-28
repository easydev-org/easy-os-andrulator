#!/usr/bin/env python3
"""Android SDK full ABI surface extraction (Android analogue of darwulator's
Apple SDK `swiftinterface` / `apple_facade.json`).

Unlike `api-versions.xml` (names + since levels only), android.jar carries the
real JVM signatures: class access flags (interface/abstract/enum), superclass,
interfaces, every public method descriptor and every public field descriptor
plus its ConstantValue.

Output (tests/abi/android_surface.json.gz):
  {
    "classes": {
      "android/view/View": {
        "access": 0x21, "super": "java/lang/Object",
        "interfaces": [...],
        "methods": { "onClick(Landroid/view/View;)V": 0x401, ... },
        "fields": { "VISIBLE:I": [0x19, 0], ... }
      }, ...
    },
    "stats": {...}
  }

Usage:
  python3 tools/abi/android_surface.py [android.jar] [out.json.gz]
"""
import collections
import gzip
import io
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import android_jar as aj

OUT = os.path.join(ROOT, "tests", "abi", "android_surface.json.gz")

JAR_CANDIDATES = (
    "/root/sandbox-ws/android-sdk/platforms/android-35/android.jar",
    "/root/android-sdk/platforms/android-35/android.jar",
    "/opt/android-tools/android-35/android.jar",
    "/opt/android-tools/platform.zip",
)


def find_jar():
    env = os.environ.get("ANDROID_JAR")
    if env and os.path.isfile(env):
        return env
    for p in JAR_CANDIDATES:
        if os.path.isfile(p):
            return p
    return None


def build_surface(jar=None, only_prefix="android/"):
    """Return the public ABI surface dict for classes under `only_prefix`."""
    if jar is None:
        jar = aj.load_jar(find_jar())
    classes = {}
    totals = collections.Counter()
    for name, cd in jar.items():
        if only_prefix and not name.startswith(only_prefix):
            continue
        if name.startswith("android/support/"):
            # legacy support library stubs shipped in the SDK jar
            continue
        access = cd["access"]
        if access & aj.ACC_SYNTHETIC:
            continue
        if not (access & aj.ACC_PUBLIC):
            continue
        methods = {}
        for a, mn, md in cd["methods"]:
            if not (a & aj.ACC_PUBLIC):
                continue
            if a & (aj.ACC_SYNTHETIC | aj.ACC_BRIDGE):
                continue
            if mn.startswith("access$"):
                continue
            methods[mn + md] = a
        fields = {}
        for fn, (a, ft, cv) in cd["fields"].items():
            if not (a & aj.ACC_PUBLIC):
                continue
            if a & aj.ACC_SYNTHETIC:
                continue
            # Keep ConstantValue when it is a primitive/String constant.
            val = cv if isinstance(cv, (int, float, str, bool)) or cv is None else None
            if isinstance(cv, tuple):
                val = None
            fields[fn + ":" + ft] = [a, val]
        ifaces = ["L" + i + ";" for i in cd.get("interfaces", [])]
        classes["L" + name + ";"] = {
            "access": access,
            "super": ("L" + cd["super"] + ";") if cd.get("super") else None,
            "interfaces": ifaces,
            "methods": methods,
            "fields": fields,
        }
        totals["classes"] += 1
        totals["methods"] += len(methods)
        totals["fields"] += len(fields)
    return {"classes": classes, "stats": dict(totals)}


def main():
    argv = sys.argv[1:]
    jar_path = argv[0] if argv else find_jar()
    out = argv[1] if len(argv) > 1 else OUT
    if not jar_path or not os.path.isfile(jar_path):
        print("ANDROID_SURFACE_SKIP (android.jar not found; set ANDROID_JAR)")
        return 0
    jar = aj.load_jar(jar_path)
    data = build_surface(jar)
    data["source"] = os.path.basename(jar_path)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with gzip.GzipFile(out, "wb", mtime=0) as gf, io.TextIOWrapper(gf) as f:
        json.dump(data, f, separators=(",", ":"), sort_keys=True)
    st = data["stats"]
    print("ANDROID_SURFACE_OK classes=%d methods=%d fields=%d -> %s" % (
        st["classes"], st["methods"], st["fields"], out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
