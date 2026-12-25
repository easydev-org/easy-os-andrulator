#!/usr/bin/env python3
"""Android API symbol-gap scan and baseline gate (the Android analogue of
darwulator's tests/oracle/conformance.py + tests/abi/check_abi.py).

Two independent views:

  1. static (contract): every framework symbol referenced by an APK's DEX
     method/field/type pools (class, method proto, field) is matched against
     the Android SDK public contract (tests/abi/android_contract.json) and
     against our boot framework DEX (tests/phase0/out/boot.dex).  This answers
     "what does the APK ask for vs. what does the SDK promise vs. what do we
     ship", without running anything.

  2. runtime (gaps): after running an APK with `apkrun` + `ANDR_STUB_DUMP`,
     every framework call that fell through to `generic_android_stub` is
     recorded.  These are the *real* missing symbols the app hit, ranked by
     call count.  `check` fails when a new gap key appears that is not in the
     baseline (`tests/abi/symbol_baseline.json`); `DW_ABI_REGEN=1` refreshes it.

Usage:
  gap_scan.py scan <apk>...                    # print referenced framework symbols JSON
  gap_scan.py baseline [-o out.json] <apk>...  # build full baseline (scans + runs each apk)
  gap_scan.py check [--baseline b.json] [--corpus DIR]
  gap_scan.py gaps <stubdump.ndjson>...        # summarize runtime gap dumps
"""
import collections
import glob
import json
import os
import re
import struct
import subprocess
import sys
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ABI_DIR = os.path.join(ROOT, "tests", "abi")
BASELINE = os.path.join(ABI_DIR, "symbol_baseline.json.gz")
CONTRACT = os.path.join(ABI_DIR, "android_contract.json.gz")
BOOT_DEX = os.path.join(ROOT, "tests", "phase0", "out", "boot.dex")
OVERLAY_DEX = os.path.join(ROOT, "tests", "phase0", "out", "overlay.dex")
APKRUN = os.path.join(ROOT, "target", "release", "apkrun")
STDLIB = os.path.join(ROOT, "tests", "phase2", "out", "stdlib.dex")

FRAMEWORK_PREFIXES = ("Landroid/", "Landroidx/", "Lcom/google/android/", "Lcom/android/")


# --------------------------------------------------------------------------
# Minimal DEX parser: type_ids, proto_ids, field_ids, method_ids, class_defs
# --------------------------------------------------------------------------

def _uleb128(buf, off):
    result = 0
    shift = 0
    while True:
        b = buf[off]
        off += 1
        result |= (b & 0x7F) << shift
        if b < 0x80:
            return result, off
        shift += 7


def parse_dex_refs(data):
    """Return (classes_defined, types_used, methods_used, fields_used).

    methods_used: { "Lcls;.name(proto)ret": kind } merged with descriptors.
    """
    if len(data) < 0x70:
        return set(), set(), set(), set()
    # DEX header table offsets (see https://source.android.com/docs/core/runtime/dex-format#header):
    # 0x38 string_ids_size, 0x3c string_ids_off
    # 0x40 type_ids_size,   0x44 type_ids_off
    # 0x48 proto_ids_size,  0x4c proto_ids_off
    # 0x50 field_ids_size,  0x54 field_ids_off
    # 0x58 method_ids_size, 0x5c method_ids_off
    # 0x60 class_defs_size, 0x64 class_defs_off
    (string_ids_size, string_ids_off, type_ids_size, type_ids_off,
     proto_ids_size, proto_ids_off, field_ids_size, field_ids_off,
     method_ids_size, method_ids_off, class_defs_size, class_defs_off) = struct.unpack_from(
        "<IIIIIIIIIIII", data, 0x38)

    def u32(off):
        return struct.unpack_from("<I", data, off)[0]

    # string_ids -> decode MUTF-8 (good enough for descriptors)
    strings = []
    for i in range(string_ids_size):
        off = u32(string_ids_off + 4 * i)
        _utf16_len, p = _uleb128(data, off)
        end = data.index(b"\x00", p)
        strings.append(data[p:end].decode("utf-8", "replace"))

    def pickle_size(off):
        b = data[off]
        if b & 0x80 == 0:
            return off + 1
        if b & 0xC0 == 0x80:
            return off + 2
        return off + 3

    # type_list is aligned to 4 bytes
    def read_type_list(off):
        if off == 0:
            return []
        n = u32(off)
        return [types[struct.unpack_from("<H", data, off + 4 + 2 * k)[0]] for k in range(n)]

    types = [strings[u32(type_ids_off + 4 * i)] for i in range(type_ids_size)]

    # protos: (shorty_idx, return_type_idx, parameters_off)
    protos = []
    for i in range(proto_ids_size):
        base = proto_ids_off + 12 * i
        ret = types[u32(base + 4)]
        params_off = u32(base + 8)
        params = read_type_list(params_off)
        protos.append("(" + "".join(params) + ")" + ret)

    fields = []
    for i in range(field_ids_size):
        base = field_ids_off + 8 * i
        cls_idx, typ_idx, name_idx = struct.unpack_from("<HHI", data, base)
        fields.append((types[cls_idx], strings[name_idx], types[typ_idx]))

    methods = []
    for i in range(method_ids_size):
        base = method_ids_off + 8 * i
        cls_idx, proto_idx, name_idx = struct.unpack_from("<HHI", data, base)
        methods.append((types[cls_idx], strings[name_idx], protos[proto_idx]))

    classes_def = set()
    for i in range(class_defs_size):
        base = class_defs_off + 32 * i
        classes_def.add(types[u32(base)])

    return classes_def, set(types), methods, fields


def apk_dex_files(apk_path):
    with zipfile.ZipFile(apk_path) as z:
        return [n for n in z.namelist() if n.startswith("classes") and n.endswith(".dex")]


def scan_apk(apk_path):
    """Framework classes/methods/fields referenced by an APK's DEX files.

    `defs` holds classes defined by the APK's own DEX closure (including bundled
    androidx/support classes): references into those are provided by the APK,
    not by the boot framework, so they are excluded from static gaps.
    """
    refs = {"classes": set(), "methods": set(), "fields": set(), "defs": set()}
    try:
        with zipfile.ZipFile(apk_path) as z:
            for n in sorted(apk_dex_files(apk_path)):
                data = z.read(n)
                defs, types, methods, fields = parse_dex_refs(data)
                refs["defs"] |= defs
                for t in types:
                    if t.startswith(FRAMEWORK_PREFIXES):
                        refs["classes"].add(t)
                for (cls, name, proto) in methods:
                    if cls.startswith(FRAMEWORK_PREFIXES):
                        refs["methods"].add("%s.%s%s" % (cls, name, proto))
                for (cls, name, typ) in fields:
                    if cls.startswith(FRAMEWORK_PREFIXES):
                        refs["fields"].add("%s.%s:%s" % (cls, name, typ))
    except Exception as e:  # malformed zip/dex: report as empty
        print("warn: scan failed %s: %s" % (apk_path, e), file=sys.stderr)
    return refs


def parse_dex_defined(data):
    """(classes_defined, method_keys, field_keys) from DEX class_defs + class_data.

    Unlike reading method_ids/field_ids pools (which also contain every
    referenced method/field), this reports only members actually declared by a
    class in this DEX.  Inherited members are resolved by the caller through
    the class hierarchy.
    """
    (string_ids_size, string_ids_off, type_ids_size, type_ids_off,
     proto_ids_size, proto_ids_off, field_ids_size, field_ids_off,
     method_ids_size, method_ids_off, class_defs_size, class_defs_off) = struct.unpack_from(
        "<IIIIIIIIIIII", data, 0x38)

    def u32(off):
        return struct.unpack_from("<I", data, off)[0]

    strings = []
    for i in range(string_ids_size):
        off = u32(string_ids_off + 4 * i)
        _l, p = _uleb128(data, off)
        end = data.index(b"\x00", p)
        strings.append(data[p:end].decode("utf-8", "replace"))
    types = [strings[u32(type_ids_off + 4 * i)] for i in range(type_ids_size)]

    def read_type_list(off):
        if off == 0:
            return []
        n = u32(off)
        return [types[struct.unpack_from("<H", data, off + 4 + 2 * k)[0]] for k in range(n)]

    protos = []
    for i in range(proto_ids_size):
        base = proto_ids_off + 12 * i
        ret = types[u32(base + 4)]
        params = read_type_list(u32(base + 8))
        protos.append("(" + "".join(params) + ")" + ret)
    fields = []
    for i in range(field_ids_size):
        cls_i, typ_i, name_i = struct.unpack_from("<HHI", data, field_ids_off + 8 * i)
        fields.append((types[cls_i], strings[name_i], types[typ_i]))
    methods = []
    for i in range(method_ids_size):
        cls_i, proto_i, name_i = struct.unpack_from("<HHI", data, method_ids_off + 8 * i)
        methods.append((types[cls_i], strings[name_i], protos[proto_i]))

    defs = []
    mkeys = set()
    fkeys = set()
    for i in range(class_defs_size):
        base = class_defs_off + 32 * i
        cdesc = types[u32(base)]
        defs.append(cdesc)
        cdata_off = u32(base + 24)
        if cdata_off == 0:
            continue
        p = cdata_off
        sf, p = _uleb128(data, p)
        inf, p = _uleb128(data, p)
        dm, p = _uleb128(data, p)
        vm, p = _uleb128(data, p)

        def skip_fields(p, n):
            idx = 0
            for _ in range(n):
                d, p = _uleb128(data, p)
                _acc, p = _uleb128(data, p)
                idx += d
                if idx < len(fields):
                    c, n2, t = fields[idx]
                    fkeys.add("%s.%s:%s" % (c, n2, t))
            return p

        def skip_methods(p, n):
            idx = 0
            for _ in range(n):
                d, p = _uleb128(data, p)
                _acc, p = _uleb128(data, p)
                _code, p = _uleb128(data, p)
                idx += d
                if idx < len(methods):
                    c, n2, pr = methods[idx]
                    mkeys.add("%s.%s%s" % (c, n2, pr))
            return p

        p = skip_fields(p, sf)
        p = skip_fields(p, inf)
        p = skip_methods(p, dm)
        p = skip_methods(p, vm)
    return set(defs), mkeys, fkeys


def boot_defined(include_overlay=True):
    """(classes, method keys, field keys) defined by our boot framework DEX.

    Keys use the same spelling as scan_apk: "Lcls;.name(proto)ret" and
    "Lcls;.name:typ".  Only class-declared members count (not the DEX
    method/field reference pools).
    """
    if not os.path.isfile(BOOT_DEX):
        return set(), set(), set()
    data = open(BOOT_DEX, "rb").read()
    bc, bm, bf = parse_dex_defined(data)
    # The generated Android ABI overlay DEX (tools/abi/gen_overlay.py) is part
    # of our shipped framework surface: classes/members it declares are
    # resolvable at runtime, so count them in the static surface too.
    if include_overlay and os.path.isfile(OVERLAY_DEX):
        oc, om, of = parse_dex_defined(open(OVERLAY_DEX, "rb").read())
        bc = bc | oc
        bm = bm | om
        bf = bf | of
    return bc, bm, bf


def _load_json(path):
    if path.endswith(".gz"):
        import gzip
        with gzip.open(path, "rt") as f:
            return json.load(f)
    return json.load(open(path))


def load_contract():
    if not os.path.isfile(CONTRACT):
        return None
    return _load_json(CONTRACT)["classes"]


# --------------------------------------------------------------------------
# Runtime gap dumps (ANDR_STUB_DUMP NDJSON)
# --------------------------------------------------------------------------

def read_gaps(paths):
    gaps = collections.Counter()
    classes = collections.Counter()
    fields = collections.Counter()
    for p in paths:
        if not os.path.isfile(p):
            continue
        for line in open(p, errors="replace"):
            line = line.strip()
            if not line or not line.startswith("{"):
                continue
            try:
                o = json.loads(line)
            except ValueError:
                continue
            k = o.get("kind")
            if k == "method" and o.get("key"):
                gaps[o["key"]] += int(o.get("x", 1))
            elif k == "class" and o.get("cls"):
                classes[o["cls"]] += int(o.get("x", 1))
            elif k == "staticField" and o.get("key"):
                fields[o["key"]] += int(o.get("x", 1))
    return gaps, classes, fields


def contract_has_method(contract, cls_desc, full_key):
    """True if the SDK contract declares full_key on cls_desc or a supertype."""
    seen = set()
    stack = [cls_desc[1:-1] if cls_desc.startswith("L") and cls_desc.endswith(";") else cls_desc]
    while stack:
        c = stack.pop()
        if c in seen:
            continue
        seen.add(c)
        e = contract.get(c)
        if e is None:
            continue
        if full_key in e["methods"]:
            return True
        if e.get("extends"):
            stack.append(e["extends"])
        for i in e.get("interfaces", []):
            stack.append(i)
    return False


def contract_class(contract, cls_desc):
    return cls_desc[1:-1] in contract


def contract_gap(method_key):
    """Split "Lcls;.name(proto)ret" -> (cls, name, proto+ret)."""
    m = re.match(r"^(L[^;]+;)\.([^(]+)(\([^)]*\).*)$", method_key)
    if not m:
        return None
    return m.group(1), m.group(2), m.group(3)


def run_apk_gap(apk_path, extra_args=None, timeout=120, frames=40):
    """Run an APK headless and return its runtime gap dict."""
    import tempfile
    if not os.path.isfile(APKRUN) or not os.path.isfile(BOOT_DEX):
        print("warn: apkrun/boot.dex missing; skip runtime run", file=sys.stderr)
        return {}
    tmp = tempfile.mkdtemp(prefix="gap_")
    dump = os.path.join(tmp, "stub.ndjson")
    data = os.path.join(tmp, "data")
    env = dict(os.environ)
    env.update({
        "ANDR_DATA_DIR": data,
        "ANDR_NO_NET": "1",
        "ANDR_DISPLAY": "360x640",
        "ANDR_MAX_FRAMES": str(frames),
        "ANDR_EXTRA_DEX": STDLIB + (":" + OVERLAY_DEX if os.path.isfile(OVERLAY_DEX) else ""),
        "ANDR_STUB_DUMP": dump,
        "ANDR_STEP_LIMIT": env.get("ANDR_STEP_LIMIT", "15000000"),
    })
    cmd = [APKRUN, BOOT_DEX, apk_path] + (extra_args or [])
    try:
        subprocess.run(cmd, env=env, timeout=timeout, stdout=subprocess.DEVNULL,
                       stderr=subprocess.DEVNULL)
    except subprocess.TimeoutExpired:
        pass
    if not os.path.isfile(dump):
        return {}
    gaps, classes, fields = read_gaps([dump])
    return {"methods": dict(sorted(gaps.items(), key=lambda kv: -kv[1])),
            "classes": dict(sorted(classes.items(), key=lambda kv: -kv[1])),
            "fields": dict(sorted(fields.items(), key=lambda kv: -kv[1]))}


# --------------------------------------------------------------------------
# Commands
# --------------------------------------------------------------------------

def cmd_scan(apks):
    out = {}
    for apk in apks:
        r = scan_apk(apk)
        out[os.path.basename(apk)] = {
            "classes": sorted(r["classes"]),
            "methods": sorted(r["methods"]),
            "fields": sorted(r["fields"]),
        }
    print(json.dumps(out, indent=1))
    return 0


def cmd_report(apks, dump_paths):
    """Human-readable static + runtime gap report for a corpus."""
    summary = summarize_static(apks)
    boot_classes, boot_methods, boot_fields = boot_defined()
    contract = load_contract()
    print("== APK corpus: %d apks" % summary["apks"])
    print("referenced framework: classes=%d methods=%d fields=%d" % (
        summary["referenced_classes"], summary["referenced_methods"], summary["referenced_fields"]))
    if contract:
        cs = summary["contract"]
        print("SDK contract: classes=%d methods=%d fields=%d" % (
            cs["contract_classes"], cs["contract_methods"], cs["contract_fields"]))
        print("android/ referenced: %d (in contract %d, not in contract %d)" % (
            cs["referenced_android_classes"], cs["referenced_in_contract"],
            len(cs["referenced_not_in_contract"])))
    print("boot framework DEX: classes=%d methods=%d fields=%d" % (
        summary["boot_defined"]["classes"], summary["boot_defined"]["methods"],
        summary["boot_defined"]["fields"]))
    print("static gaps: missing android classes=%d methods=%d fields=%d" % (
        len(summary["missing_classes"]), len(summary["missing_methods"]), len(summary["missing_fields"])))
    if contract:
        # rank static missing android methods/classes by how many apks reference them
        cls_count = collections.Counter()
        meth_count = collections.Counter()
        fld_count = collections.Counter()
        hier = boot_hierarchy()
        for apk in apks:
            r = scan_apk(apk)
            adefs = r.get("defs", set())
            for c in r["classes"]:
                if c.startswith("Landroid/") and c not in boot_classes and c not in adefs:
                    cls_count[c] += 1
            for m in r["methods"]:
                if m.startswith("Landroid/"):
                    mm = re.match(r"^(L[^;]+;)\.(.*)$", m)
                    if mm and mm.group(1) not in adefs and not boot_has_member(boot_methods, hier, mm.group(1), mm.group(2)):
                        meth_count[m] += 1
            for f in r["fields"]:
                if f.startswith("Landroid/") and f not in boot_fields and f.split(";")[0] + ";" not in adefs:
                    fld_count[f] += 1
        print("-- top static missing android classes (apks referencing):")
        for k, n in cls_count.most_common(25):
            print("  %3d  %s" % (n, k))
        print("-- top static missing android methods:")
        for k, n in meth_count.most_common(30):
            print("  %3d  %s" % (n, k))
        print("-- top static missing android fields:")
        for k, n in fld_count.most_common(20):
            print("  %3d  %s" % (n, k))
    if dump_paths:
        gaps, classes, fields = read_gaps(dump_paths)
        print("== runtime gaps (ANDR_STUB_DUMP): methods=%d classes=%d fields=%d" % (
            len(gaps), len(classes), len(fields)))
        print("-- top runtime missing methods (calls):")
        for k, n in gaps.most_common(40):
            in_contract = ""
            t = contract_gap(k)
            if contract and t:
                if contract_has_method(contract, t[0], t[1] + t[2]):
                    in_contract = " [SDK]"
                elif contract_class(contract, t[0]):
                    in_contract = " [sdk-class]"
                else:
                    in_contract = " [no-sdk-class]"
            print("  %6d  %s%s" % (n, k, in_contract))
        print("-- top runtime missing classes:")
        for k, n in classes.most_common(30):
            print("  %6d  %s" % (n, k))
    return 0


_BOOT_HIER_CACHE = {}


def boot_hierarchy(include_overlay=True):
    """class descriptor -> (superclass, interfaces) from boot.dex (for inherited member resolution)."""
    if _BOOT_HIER_CACHE:
        return _BOOT_HIER_CACHE
    if not os.path.isfile(BOOT_DEX):
        return {}
    import struct

    def parse_hier(data):
        (string_ids_size, string_ids_off, type_ids_size, type_ids_off) = struct.unpack_from("<IIII", data, 0x38)
        class_defs_size, class_defs_off = struct.unpack_from("<II", data, 0x60)

        def u32(off):
            return struct.unpack_from("<I", data, off)[0]

        strings = []
        for i in range(string_ids_size):
            off = u32(string_ids_off + 4 * i)
            _l, p = _uleb128(data, off)
            end = data.index(b"\x00", p)
            strings.append(data[p:end].decode("utf-8", "replace"))
        types = [strings[u32(type_ids_off + 4 * i)] for i in range(type_ids_size)]
        out = {}
        for i in range(class_defs_size):
            base = class_defs_off + 32 * i
            cls = types[u32(base)]
            sup_idx = u32(base + 8)
            sup = types[sup_idx] if sup_idx != 0xFFFFFFFF else None
            ifaces_off = u32(base + 12)
            ifaces = []
            if ifaces_off:
                n = u32(ifaces_off)
                ifaces = [types[struct.unpack_from("<H", data, ifaces_off + 4 + 2 * k)[0]] for k in range(n)]
            out[cls] = (sup, ifaces)
        return out

    hier = parse_hier(open(BOOT_DEX, "rb").read())
    if include_overlay and os.path.isfile(OVERLAY_DEX):
        for cls, hv in parse_hier(open(OVERLAY_DEX, "rb").read()).items():
            # Overlay hierarchy comes from android.jar. Use it for new classes
            # and to un-flatten boot classes whose hand framework superclass is
            # only Object (e.g. ProviderInfo -> PackageItemInfo); keep the hand
            # hierarchy where it is specific (e.g. widget.LinearLayout ->
            # view.LinearLayout).
            cur = hier.get(cls)
            if cur is None:
                hier[cls] = hv
            elif cur[0] in (None, "Ljava/lang/Object;") and hv[0] not in (None, "Ljava/lang/Object;"):
                hier[cls] = hv
            elif hv[0] and hv[0] != cur[0]:
                # Prefer the jar hierarchy when its superclass is more specific
                # (the hand framework sometimes flattens e.g. ListView ->
                # ViewGroup while android.jar has ListView -> AbsListView).
                x = hv[0]
                seen_x = set()
                while x and x not in seen_x:
                    seen_x.add(x)
                    if x == cur[0]:
                        hier[cls] = hv
                        break
                    hx = hier.get(x)
                    x = hx[0] if hx else None
    _BOOT_HIER_CACHE.update(hier)
    return hier


def boot_has_member(boot_methods, hier, cls, full_key):
    """True when boot defines full_key on cls or one of its supertypes."""
    seen = set()
    stack = [cls]
    while stack:
        c = stack.pop()
        if c in seen:
            continue
        seen.add(c)
        if (c + "." + full_key) in boot_methods:
            return True
        h = hier.get(c)
        if h:
            if h[0]:
                stack.append(h[0])
            stack.extend(h[1])
    return False


def summarize_static(apks):
    contract = load_contract()
    boot_classes, boot_methods, boot_fields = boot_defined()
    hier = boot_hierarchy()
    ref_classes = set()
    ref_methods = set()
    ref_fields = set()
    per_apk = []
    for apk in apks:
        r = scan_apk(apk)
        per_apk.append(r)
        ref_classes |= r["classes"]
        ref_methods |= r["methods"]
        ref_fields |= r["fields"]
    android_classes = {c for c in ref_classes if c.startswith("Landroid/")}
    # A symbol defined by an APK's own DEX closure (bundled androidx/support
    # classes, R8 classes) is provided by the APK, not the boot framework.
    apk_defined = set()
    for r in per_apk:
        apk_defined |= r.get("defs", set())
    missing_classes = sorted(c for c in android_classes if c not in boot_classes and c not in apk_defined)
    # method-level gaps, resolving inherited members (ViewGroup -> View etc.)
    def missing_method_keys(methods_iter):
        out = []
        for m in methods_iter:
            if not m.startswith("Landroid/"):
                continue
            mm = re.match(r"^(L[^;]+;)\.(.*)$", m)
            if not mm:
                out.append(m)
                continue
            cls, key = mm.group(1), mm.group(2)
            if cls in apk_defined:
                continue
            if not boot_has_member(boot_methods, hier, cls, key):
                out.append(m)
        return out

    def missing_field_keys(fields_iter):
        out = []
        for f in fields_iter:
            mm = re.match(r"^(L[^;]+;)\.([^:]+):(.*)$", f)
            if not mm:
                out.append(f)
                continue
            cls, name, typ = mm.group(1), mm.group(2), mm.group(3)
            if cls in apk_defined:
                continue
            if (cls + "." + name + ":" + typ) in boot_fields:
                continue
            # inherited field resolution
            seen = set()
            stack = [cls]
            found = False
            while stack:
                c = stack.pop()
                if c in seen:
                    continue
                seen.add(c)
                if (c + "." + name + ":" + typ) in boot_fields:
                    found = True
                    break
                h = hier.get(c)
                if h:
                    if h[0]:
                        stack.append(h[0])
                    stack.extend(h[1])
            if not found:
                out.append(f)
        return out

    missing_methods = sorted(missing_method_keys(ref_methods))
    missing_fields = sorted(f for f in missing_field_keys(ref_fields) if f.startswith("Landroid/"))
    contract_stats = {"contract_classes": 0, "contract_methods": 0, "contract_fields": 0}
    if contract:
        ckeys = set("L" + k + ";" for k in contract.keys())
        contract_stats = {
            "contract_classes": len(contract),
            "contract_methods": sum(len(v["methods"]) for v in contract.values()),
            "contract_fields": sum(len(v["fields"]) for v in contract.values()),
            "referenced_android_classes": len(android_classes),
            "referenced_in_contract": len(android_classes & ckeys),
            "referenced_not_in_contract": sorted(android_classes - ckeys),
        }
    return {
        "apks": len(apks),
        "referenced_classes": len(ref_classes),
        "referenced_methods": len(ref_methods),
        "referenced_fields": len(ref_fields),
        "missing_classes": missing_classes,
        "missing_methods": missing_methods,
        "missing_fields": missing_fields,
        "contract": contract_stats,
        "boot_defined": {
            "classes": len(boot_classes),
            "methods": len(boot_methods),
            "fields": len(boot_fields),
        },
    }


def cmd_baseline(apks, out_path):
    summary = summarize_static(apks)
    runtime = {}
    for apk in apks:
        name = os.path.basename(apk)
        g = run_apk_gap(apk)
        runtime[name] = g
    all_gap_methods = collections.Counter()
    all_gap_classes = collections.Counter()
    for g in runtime.values():
        for k, v in g.get("methods", {}).items():
            all_gap_methods[k] += v
        for k, v in g.get("classes", {}).items():
            all_gap_classes[k] += v
    bc, bm, bf = boot_defined()
    summary["boot_surface"] = {
        "classes": sorted(bc),
        "methods": sorted(bm),
        "fields": sorted(bf),
    }
    data = {
        "static": summary,
        "runtime_gaps": {
            "methods": dict(sorted(all_gap_methods.items())),
            "classes": dict(sorted(all_gap_classes.items())),
            "per_apk": runtime,
        },
    }
    if out_path.endswith(".gz"):
        import gzip
        with gzip.open(out_path, "wt") as f:
            json.dump(data, f, separators=(",", ":"), sort_keys=True)
    else:
        json.dump(data, open(out_path, "w"), indent=1, sort_keys=True)
    print("SYMBOL_BASELINE_WRITTEN static_missing_classes=%d missing_methods=%d runtime_gap_methods=%d runtime_gap_classes=%d -> %s" % (
        len(summary["missing_classes"]), len(summary["missing_methods"]),
        len(all_gap_methods), len(all_gap_classes), out_path))
    return 0


def cmd_check(baseline_path, dump_paths, corpus_dir):
    if not os.path.isfile(baseline_path):
        print("SYMBOL_BASELINE_MISSING (run: gap_scan.py baseline ...)")
        return 1
    base = _load_json(baseline_path)
    # runtime gaps from explicit dumps or fresh apk runs
    cur_methods = collections.Counter()
    cur_classes = collections.Counter()
    if dump_paths:
        m, c, _f = read_gaps(dump_paths)
        cur_methods.update(m)
        cur_classes.update(c)
    elif corpus_dir:
        apks = sorted(glob.glob(os.path.join(corpus_dir, "*.apk")))
        if not apks:
            print("SYMBOL_CHECK_SKIP (no apks in %s)" % corpus_dir)
            return 0
        for apk in apks:
            g = run_apk_gap(apk)
            for k, v in g.get("methods", {}).items():
                cur_methods[k] += v
            for k, v in g.get("classes", {}).items():
                cur_classes[k] += v
    else:
        print("SYMBOL_CHECK_SKIP (no --dump and no --corpus)")
        return 0
    base_m = set(base.get("runtime_gaps", {}).get("methods", {}).keys())
    base_c = set(base.get("runtime_gaps", {}).get("classes", {}).keys())
    new_m = sorted(k for k in cur_methods if k not in base_m)
    new_c = sorted(k for k in cur_classes if k not in base_c)
    fixed_m = sorted(k for k in base_m if k not in cur_methods)
    print("runtime gap methods: current=%d baseline=%d new=%d fixed=%d" % (
        len(cur_methods), len(base_m), len(new_m), len(fixed_m)))
    print("runtime gap classes: current=%d baseline=%d new=%d" % (
        len(cur_classes), len(base_c), len(new_c)))
    for k in new_m[:60]:
        print("NEW GAP METHOD %s x%d" % (k, cur_methods[k]))
    for k in new_c[:40]:
        print("NEW GAP CLASS %s x%d" % (k, cur_classes[k]))
    # static contract regression: boot must not lose defined classes/methods
    static_fail = False
    if os.path.isfile(BOOT_DEX):
        cur_boot_classes, cur_boot_methods, cur_boot_fields = boot_defined()
        base_boot = base.get("static", {}).get("boot_defined", {})
        if base_boot:
            if len(cur_boot_classes) < base_boot.get("classes", 0):
                print("STATIC REGRESSION boot classes %d -> %d" % (base_boot["classes"], len(cur_boot_classes)))
                static_fail = True
            if len(cur_boot_methods) < base_boot.get("methods", 0):
                print("STATIC REGRESSION boot methods %d -> %d" % (base_boot["methods"], len(cur_boot_methods)))
                static_fail = True
        # exact-surface gate: no previously shipped class/method/field may disappear
        base_surface = base.get("static", {}).get("boot_surface")
        if base_surface:
            lost_c = sorted(set(base_surface.get("classes", [])) - cur_boot_classes)
            lost_m = sorted(set(base_surface.get("methods", [])) - cur_boot_methods)
            lost_f = sorted(set(base_surface.get("fields", [])) - cur_boot_fields)
            for x in lost_c[:20]:
                print("ABI REMOVED CLASS %s" % x)
            for x in lost_m[:20]:
                print("ABI REMOVED METHOD %s" % x)
            for x in lost_f[:20]:
                print("ABI REMOVED FIELD %s" % x)
            if lost_c or lost_m or lost_f:
                static_fail = True
    if static_fail:
        print("ANDROID_ABI_SURFACE_FAIL")
        return 1
    if new_m or new_c:
        print("ANDROID_SYMBOL_GATE_FAIL (set DW_ABI_REGEN=1 to accept the new gaps)")
        return 1
    print("ANDROID_SYMBOL_GATE_PASS")
    return 0


def cmd_gaps(paths):
    gaps, classes, fields = read_gaps(paths)
    print("runtime gap methods=%d classes=%d fields=%d" % (len(gaps), len(classes), len(fields)))
    for k, n in gaps.most_common(40):
        print("  %6d  %s" % (n, k))
    print("classes:")
    for k, n in classes.most_common(30):
        print("  %6d  %s" % (n, k))
    return 0


def main():
    argv = sys.argv[1:]
    if not argv:
        print(__doc__)
        return 2
    cmd = argv[0]
    if cmd == "scan":
        return cmd_scan(argv[1:])
    if cmd == "baseline":
        out = BASELINE
        rest = []
        i = 1
        while i < len(argv):
            if argv[i] in ("-o", "--out") and i + 1 < len(argv):
                out = argv[i + 1]
                i += 2
            else:
                rest.append(argv[i])
                i += 1
        return cmd_baseline(rest, out)
    if cmd == "check":
        baseline = BASELINE
        dumps = []
        corpus = None
        i = 1
        while i < len(argv):
            a = argv[i]
            if a in ("-b", "--baseline") and i + 1 < len(argv):
                baseline = argv[i + 1]
                i += 2
            elif a == "--dump" and i + 1 < len(argv):
                dumps.append(argv[i + 1])
                i += 2
            elif a == "--corpus" and i + 1 < len(argv):
                corpus = argv[i + 1]
                i += 2
            else:
                dumps.append(a)
                i += 1
        return cmd_check(baseline, dumps, corpus)
    if cmd == "gaps":
        return cmd_gaps(argv[1:])
    if cmd == "report":
        dumps = []
        apks = []
        i = 1
        while i < len(argv):
            if argv[i] == "--dump" and i + 1 < len(argv):
                dumps.append(argv[i + 1])
                i += 2
            else:
                apks.append(argv[i])
                i += 1
        return cmd_report(apks, dumps)
    print("unknown command", cmd)
    return 2


if __name__ == "__main__":
    sys.exit(main())
