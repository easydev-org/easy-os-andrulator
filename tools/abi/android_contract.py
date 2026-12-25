#!/usr/bin/env python3
"""Android SDK public API contract (the Android analogue of darwulator's
Apple `swiftinterface` / `apple_facade.py`).

Parses the SDK's `data/api-versions.xml` (shipped in the Android platform
package) into a machine-readable catalog of every public framework class and
its methods/fields/since-levels:

    { "classes": { "android/view/View": {
          "since": 1, "extends": "java/lang/Object",
          "methods": { "setTag(ILjava/lang/Object;)V": 1, ... },
          "fields":  { "VISIBLE": 0, ... } } },
      "stats": {...} }

Usage:
  python3 tools/abi/android_contract.py [api-versions.xml] [out.json]
Default out: tests/abi/android_contract.json.gz
"""
import json
import os
import sys
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def find_api_versions():
    env = os.environ.get("ANDROID_API_VERSIONS")
    if env and os.path.isfile(env):
        return env
    for p in (
        "/opt/android-tools/platform/android-35/data/api-versions.xml",
        "/tmp/pz/android-35/data/api-versions.xml",
        "/root/work/android/platforms/android-35/data/api-versions.xml",
    ):
        if os.path.isfile(p):
            return p
    return None


def parse(path):
    tree = ET.parse(path)
    root = tree.getroot()
    classes = {}

    def intish(v, default=0):
        if v is None:
            return default
        try:
            return int(v)
        except ValueError:
            return default

    for cls in root.findall("class"):
        name = cls.get("name")
        if not name:
            continue
        entry = {
            "since": intish(cls.get("since"), 0),
            "extends": None,
            "interfaces": [],
            "methods": {},
            "fields": {},
        }
        for ext in cls.findall("extends"):
            if ext.get("name"):
                entry["extends"] = ext.get("name")
        for imp in cls.findall("implements"):
            if imp.get("name"):
                entry["interfaces"].append(imp.get("name"))
        for m in cls.findall("method"):
            mn = m.get("name")
            if mn:
                entry["methods"][mn] = {
                    "since": intish(m.get("since"), 0),
                    "deprecated": intish(m.get("deprecated"), 0),
                    "removed": intish(m.get("removed"), 0),
                }
        for f in cls.findall("field"):
            fn = f.get("name")
            if fn:
                entry["fields"][fn] = {
                    "since": intish(f.get("since"), 0),
                    "deprecated": intish(f.get("deprecated"), 0),
                    "removed": intish(f.get("removed"), 0),
                }
        classes[name] = entry
    stats = {
        "classes": len(classes),
        "methods": sum(len(c["methods"]) for c in classes.values()),
        "fields": sum(len(c["fields"]) for c in classes.values()),
    }
    return {"source": os.path.basename(path), "classes": classes, "stats": stats}


def main():
    argv = sys.argv[1:]
    path = argv[0] if argv else find_api_versions()
    out = argv[1] if len(argv) > 1 else os.path.join(ROOT, "tests", "abi", "android_contract.json.gz")
    if not path or not os.path.isfile(path):
        print("ANDROID_CONTRACT_SKIP (api-versions.xml not found; set ANDROID_API_VERSIONS)")
        return 0
    data = parse(path)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    if out.endswith(".gz"):
        import gzip
        with gzip.open(out, "wt") as f:
            json.dump(data, f, separators=(",", ":"), sort_keys=True)
    else:
        json.dump(data, open(out, "w"), indent=1, sort_keys=True)
    print("ANDROID_CONTRACT_OK classes=%d methods=%d fields=%d -> %s" % (
        data["stats"]["classes"], data["stats"]["methods"], data["stats"]["fields"], out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
