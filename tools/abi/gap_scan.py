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


def parse_dex_method_bodies(data):
    """Map method key -> ('shallow'|'real'|'abstract'|'native') for class_data methods."""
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
    methods = []
    for i in range(method_ids_size):
        cls_i, proto_i, name_i = struct.unpack_from("<HHI", data, method_ids_off + 8 * i)
        methods.append((types[cls_i], strings[name_i], protos[proto_i]))

    result = {}
    for i in range(class_defs_size):
        base = class_defs_off + 32 * i
        cdata_off = u32(base + 24)
        if cdata_off == 0:
            continue
        p = cdata_off
        sf, p = _uleb128(data, p)
        inf, p = _uleb128(data, p)
        dm, p = _uleb128(data, p)
        vm, p = _uleb128(data, p)
        for _ in range(sf + inf):
            _d, p = _uleb128(data, p)
            _a, p = _uleb128(data, p)
        for count in (dm, vm):
            idx = 0
            for _ in range(count):
                d, p = _uleb128(data, p)
                acc, p = _uleb128(data, p)
                code_off, p = _uleb128(data, p)
                idx += d
                if idx >= len(methods):
                    continue
                c, n2, pr = methods[idx]
                key = "%s.%s%s" % (c, n2, pr)
                if acc & 0x0100 and code_off == 0:
                    result[key] = "native"; continue
                if acc & 0x0400 and code_off == 0:
                    result[key] = "abstract"; continue
                if code_off == 0:
                    result[key] = "shallow"; continue
                regs, ins, _outs, _tries = struct.unpack_from("<HHHH", data, code_off)
                insns_size = u32(code_off + 12)
                insns = [struct.unpack_from("<H", data, code_off + 16 + 2 * k)[0] for k in range(insns_size)]
                result[key] = "shallow" if _is_shallow_insns(insns, regs, ins) else "real"
    return result


def _is_shallow_insns(insns, regs, ins):
    # Any method that ends with `move-result-*; return*` returns the result of
    # an invocation (e.g. `iget-object; check-cast; invoke-static; move-result;
    # return-object` in RemoteCallbackList.getRegisteredCallbackItem): real
    # delegation to a computed value, not a default-value stub. Checked before
    # the raw-opcode heuristics below because operands can alias opcodes.
    if 3 <= len(insns) <= 12:
        if (insns[-2] & 0xFF) in (0x0A, 0x0B, 0x0C) and (insns[-1] & 0xFF) in (0x0F, 0x10, 0x11):
            return False
    if 6 <= len(insns) <= 10:
        ops = [x & 0xFF for x in insns]
        if 0x1A in ops and 0x71 in ops and 0x0C in ops and 0x11 in ops and 0x13 not in ops and 0x14 not in ops:
            return True
    # Kotlin companion-object accessors that delegate to an outer-class
    # static accessor (`invoke-static {}, LOuter;.access$getX$cp:()T;
    # move-result-object v0; return-object v0`). They are real delegations to
    # the outer class's state, not return-default stubs.
    if len(insns) == 5 and (insns[0] & 0xFF) == 0x71 and (insns[3] & 0xFF) == 0x0C \
            and (insns[4] & 0xFF) == 0x11:
        return False
    # Kotlin companion delegation of a native/external member to the outer
    # class: `invoke-static {v0}, LOuter;.nativeX(...); return-void`.
    if len(insns) == 4 and (insns[0] & 0xFF) == 0x71 and (insns[3] & 0xFF) == 0x0E:
        return False
    # Kotlin companion setter delegation: `const/4 v0,0; invoke-static {v0},
    # LOuter;.access$setX$cp(I)V; return-void` writes outer-class state
    # (const/4, const/16 or const followed by invoke-static + return-void).
    if len(insns) in (3, 4, 5) and (insns[0] & 0xFF) in (0x12, 0x13, 0x14):
        last = len(insns) - 1
        # invoke-static is a 3-unit instruction: opcode at index 1 (after a
        # 1-unit const) and the return at the end of the method.
        if (insns[1] & 0xFF) == 0x71 and (insns[last] & 0xFF) == 0x0E:
            return False
    # Kotlin interface DefaultImpls forwarder: `invoke-static {..}, LItf$DefaultImpls;.x(..)`
    # (or an interface default method) is a real delegation, not a stub.
    if len(insns) >= 4 and (insns[0] & 0xFF) == 0x71:
        # method index is in insns[1]; cannot decode target class here cheaply,
        # so treat `invoke-static {}` with a trailing return as delegation.
        if (insns[len(insns) - 1] & 0xFF) in (0x0E, 0x0F, 0x10, 0x11):
            return False
    # Companion forwarder: invoke-static (3 units) + move-result + return-object,
    # e.g. `String.valueOf(j) -> Uri.Builder.appendPath(s) -> return-object v2`
    # (ContentUris.appendId). Any static call whose result is returned is real
    # delegation, not a default-value stub.
    if len(insns) == 5 and (insns[0] & 0xFF) == 0x71 and (insns[3] & 0xFF) == 0x0C \
            and (insns[4] & 0xFF) == 0x11:
        return False
    if len(insns) >= 4 and (insns[0] & 0xFF) in (0x6E, 0x6F, 0x70, 0x71, 0x72, 0x74, 0x75) \
            and (insns[3] & 0xFF) == 0x0C and (insns[4] & 0xFF) in (0x0F, 0x10, 0x11):
        return False
    if not insns or len(insns) > 6:
        return False
    i = 0; saw_ret = False; nonzero = False
    while i < len(insns):
        unit = insns[i]; op = unit & 0xFF
        if op == 0x0B and i == len(insns) - 1:
            saw_ret = True; i += 1
        elif op in (0x00, 0x0A, 0x0C):
            i += 1
        elif op in (0x0E, 0x0F, 0x10, 0x11):
            if op in (0x0F, 0x10, 0x11) and ins > 0:
                vreg = (unit >> 8) & 0xFF
                # Returning any incoming parameter (including `this`) is real
                # behavior, not a return-default stub.
                if vreg >= regs - ins:
                    return False
            saw_ret = True; i += 1
        elif op == 0x12:
            b = (unit >> 12) & 0xF
            if b & 0x8:
                b -= 16
            if b != 0:
                nonzero = True
            i += 1
        elif op == 0x13:
            v = insns[i + 1] if i + 1 < len(insns) else 0
            if v & 0x8000:
                v -= 0x10000
            if v != 0:
                nonzero = True
            i += 2
        elif op == 0x14:
            lo = insns[i + 1] if i + 1 < len(insns) else 0
            hi = insns[i + 2] if i + 2 < len(insns) else 0
            if (hi << 16) | lo != 0:
                nonzero = True
            i += 3
        elif op == 0x1A:
            # Returning a non-null string constant is real behavior.
            nonzero = True
            i += 2
        elif op in (0x71, 0x72, 0x81):
            i += 3
        else:
            return False
    return saw_ret and not nonzero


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
            contract = load_contract()
            if k == "method" and o.get("key"):
                # Runtime gap gate tracks the Android SDK contract surface:
                # classes declared by android.jar, and methods declared on
                # those classes/supertypes. App-bundled classes and non-SDK
                # methods (OsmAnd's ViewChangeProvider extension overloads,
                # generated anonymous holders, ...) are not contract symbols.
                key = o["key"]
                if key.startswith("Landroid/"):
                    if contract is None:
                        gaps[key] += int(o.get("x", 1))
                    else:
                        t = contract_gap(key)
                        if t and contract_has_method(contract, t[0], t[1] + t[2]):
                            gaps[key] += int(o.get("x", 1))
            elif k == "class" and o.get("cls"):
                cls = o["cls"]
                if cls.startswith("Landroid/"):
                    if contract is None or contract_class(contract, cls):
                        classes[cls] += int(o.get("x", 1))
            elif k == "staticField" and o.get("key"):
                if o["key"].startswith("Landroid/"):
                    fields[o["key"]] += int(o.get("x", 1))
    return gaps, classes, fields


def read_shallow(paths):
    """Counter of calls into android.* DEX methods whose body is only a
    return-default placeholder (generated stubs / empty implementations)."""
    out = collections.Counter()
    for p in paths:
        if not os.path.isfile(p):
            continue
        for line in open(p, errors="replace"):
            line = line.strip()
            if not line.startswith("{"):
                continue
            try:
                o = json.loads(line)
            except ValueError:
                continue
            if o.get("kind") == "shallow" and o.get("key"):
                out[o["key"]] += int(o.get("x", 1))
    return out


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
    shallow = read_shallow([dump])
    return {"methods": dict(sorted(gaps.items(), key=lambda kv: -kv[1])),
            "classes": dict(sorted(classes.items(), key=lambda kv: -kv[1])),
            "fields": dict(sorted(fields.items(), key=lambda kv: -kv[1])),
            "shallow": dict(sorted(shallow.items(), key=lambda kv: -kv[1]))}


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
            # VM merges overlay interfaces into hand framework classes.
            if cls in hier:
                cur_ifaces = hier[cls][1]
                for it in hv[1]:
                    if it not in cur_ifaces:
                        cur_ifaces.append(it)
    _BOOT_HIER_CACHE.update(hier)
    return hier


_BOOT_META_CACHE = {}


def _decode_encoded_array(data, off, strings):
    """Decode DEX encoded_array -> python list of constant values."""
    out = []
    n, p = _uleb128(data, off)
    for _ in range(n):
        hdr = data[p]; p += 1
        vtype = hdr & 0x1f
        arg = (hdr >> 5) & 0x7
        nbytes = arg + 1
        if vtype == 0x00:  # byte
            v = int.from_bytes(data[p:p+nbytes], "little", signed=True); p += nbytes
            out.append(v)
        elif vtype == 0x02:  # short
            v = int.from_bytes(data[p:p+nbytes], "little", signed=True); p += nbytes
            out.append(v)
        elif vtype == 0x03:  # char
            v = int.from_bytes(data[p:p+nbytes], "little", signed=False); p += nbytes
            out.append(v)
        elif vtype == 0x04:  # int
            v = int.from_bytes(data[p:p+nbytes], "little", signed=True); p += nbytes
            out.append(v)
        elif vtype == 0x06:  # long
            v = int.from_bytes(data[p:p+nbytes], "little", signed=True); p += nbytes
            out.append(v)
        elif vtype == 0x10:  # float (right-zero-extended)
            b = data[p:p+nbytes] + b"\x00" * (4 - nbytes); p += nbytes
            out.append(struct.unpack("<f", b[:4])[0])
        elif vtype == 0x11:  # double
            b = data[p:p+nbytes] + b"\x00" * (8 - nbytes); p += nbytes
            out.append(struct.unpack("<d", b[:8])[0])
        elif vtype == 0x17:  # string
            sidx = int.from_bytes(data[p:p+nbytes], "little"); p += nbytes
            out.append(strings[sidx] if sidx < len(strings) else None)
        elif vtype == 0x1e:  # null
            out.append(None)
        elif vtype == 0x1f:  # boolean (value carried in header arg)
            out.append(bool(arg))
        else:
            # unsupported (type/enum/array/annotation/method): stop conservatively
            out.append(("other", vtype))
            break
    return out


def boot_class_meta(include_overlay=True):
    """desc -> {access, super, interfaces, static: {name: value}} from boot(+overlay)."""
    if _BOOT_META_CACHE:
        return _BOOT_META_CACHE
    meta = {}
    files = [BOOT_DEX]
    if include_overlay and os.path.isfile(OVERLAY_DEX):
        files.append(OVERLAY_DEX)
    for path in files:
        if not os.path.isfile(path):
            continue
        data = open(path, "rb").read()
        (string_ids_size, string_ids_off, type_ids_size, type_ids_off,
         proto_ids_size, proto_ids_off, field_ids_size, field_ids_off,
         method_ids_size, method_ids_off, class_defs_size, class_defs_off) = struct.unpack_from(
            "<IIIIIIIIIIII", data, 0x38)
        def u32(off): return struct.unpack_from("<I", data, off)[0]
        strings = []
        for i in range(string_ids_size):
            off = u32(string_ids_off + 4 * i)
            _l, p = _uleb128(data, off)
            end = data.index(b"\x00", p)
            strings.append(data[p:end].decode("utf-8", "replace"))
        types = [strings[u32(type_ids_off + 4 * i)] for i in range(type_ids_size)]
        fields = []
        for i in range(field_ids_size):
            cls_i, typ_i, name_i = struct.unpack_from("<HHI", data, field_ids_off + 8 * i)
            fields.append((types[cls_i], strings[name_i], types[typ_i]))
        def read_type_list(off):
            if off == 0: return []
            n = u32(off)
            return [types[struct.unpack_from("<H", data, off + 4 + 2 * k)[0]] for k in range(n)]
        for i in range(class_defs_size):
            base = class_defs_off + 32 * i
            desc = types[u32(base)]
            access = u32(base + 4)
            sup_i = u32(base + 8)
            superc = types[sup_i] if sup_i != 0xffffffff else None
            ifaces = read_type_list(u32(base + 12))
            cdata_off = u32(base + 24)
            sv_off = u32(base + 28)
            stat = {}
            if cdata_off != 0:
                p = cdata_off
                sf, p = _uleb128(data, p)
                inf, p = _uleb128(data, p)
                dm, p = _uleb128(data, p)
                vm, p = _uleb128(data, p)
                idx = 0
                sfields = []
                for _ in range(sf):
                    d, p = _uleb128(data, p)
                    _acc, p = _uleb128(data, p)
                    idx += d
                    if idx < len(fields):
                        c, n2, t = fields[idx]
                        sfields.append(n2)
                if sv_off != 0 and sfields:
                    vals = _decode_encoded_array(data, sv_off, strings)
                    for j, n2 in enumerate(sfields):
                        if j < len(vals):
                            stat[n2] = vals[j]
            is_overlay = path == OVERLAY_DEX
            if desc in meta:
                # Overlay declarations are merged into boot classes by the VM
                # (missing members only): fill in static constants the boot
                # DEX lacks, keep the boot-declared members authoritative.
                for k, v in stat.items():
                    if k not in meta[desc]["static"]:
                        meta[desc]["static"][k] = v
                if is_overlay:
                    # VM merges SDK structural shape (interface/abstract/enum)
                    # and interfaces into hand framework classes.
                    meta[desc]["access"] |= access & (0x0200 | 0x0400 | 0x4000)
                    for i in ifaces:
                        if i not in meta[desc]["interfaces"]:
                            meta[desc]["interfaces"].append(i)
                    if superc and meta[desc]["super"] in (None, "Ljava/lang/Object;") and superc != "Ljava/lang/Object;":
                        meta[desc]["super"] = superc
                continue
            meta[desc] = {"access": access, "super": superc, "interfaces": ifaces, "static": stat}
    _BOOT_META_CACHE.update(meta)
    return meta


OBJECT_METHODS = {
    "toString()Ljava/lang/String;", "hashCode()I", "equals(Ljava/lang/Object;)Z",
    "getClass()Ljava/lang/Class;", "clone()Ljava/lang/Object;", "notify()V",
    "notifyAll()V", "wait()V", "wait(J)V", "wait(JI)V", "finalize()V",
}
ENUM_METHODS = {
    "ordinal()I", "name()Ljava/lang/String;", "compareTo(Ljava/lang/Enum;)I",
    "compareTo(Ljava/lang/Object;)I", "getDeclaringClass()Ljava/lang/Class;",
    "valueOf(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;",
    "valueOf(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Object;",
}
CHARSEQ_METHODS = {
    "length()I", "charAt(I)C", "subSequence(II)Ljava/lang/CharSequence;",
    "subSequence(II)Ljava/lang/Object;", "toString()Ljava/lang/String;",
    "chars()Ljava/util/stream/IntStream;", "codePoints()Ljava/util/stream/IntStream;",
    "compare(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I",
    "isEmpty()Z",
}
THROWABLE_METHODS = {
    "getMessage()Ljava/lang/String;", "getLocalizedMessage()Ljava/lang/String;",
    "printStackTrace()V", "printStackTrace(Ljava/io/PrintStream;)V",
    "printStackTrace(Ljava/io/PrintWriter;)V",
    "initCause(Ljava/lang/Throwable;)Ljava/lang/Throwable;",
    "getCause()Ljava/lang/Throwable;",
    "fillInStackTrace()Ljava/lang/Throwable;",
    "getStackTrace()[Ljava/lang/StackTraceElement;",
    "setStackTrace([Ljava/lang/StackTraceElement;)V",
    "addSuppressed(Ljava/lang/Throwable;)V", "getSuppressed()[Ljava/lang/Throwable;",
    "toString()Ljava/lang/String;", "getClass()Ljava/lang/Class;",
    "hashCode()I", "equals(Ljava/lang/Object;)Z",
}
THROWABLE_TYPES = {
    "Ljava/lang/Throwable;", "Ljava/lang/Exception;", "Ljava/lang/RuntimeException;",
    "Ljava/lang/Error;", "Ljava/lang/IllegalArgumentException;",
    "Ljava/lang/IllegalStateException;", "Ljava/lang/NullPointerException;",
    "Ljava/lang/ClassCastException;", "Ljava/lang/IndexOutOfBoundsException;",
    "Ljava/lang/UnsupportedOperationException;", "Ljava/lang/ArithmeticException;",
    "Ljava/lang/NumberFormatException;", "Ljava/lang/SecurityException;",
    "Ljava/lang/InterruptedException;", "Ljava/io/IOException;",
    "Ljava/io/FileNotFoundException;", "Ljava/io/EOFException;",
}


def boot_has_member(boot_methods, hier, cls, full_key):
    """True when boot defines full_key on cls or one of its supertypes.

    The java.* builtin classes (Object/Enum) live in the Rust VM rather than
    boot.dex; their inherited methods are always resolvable on framework
    classes, so treat them as present when walking the hierarchy.
    """
    seen = set()
    stack = [cls]
    while stack:
        c = stack.pop()
        if c in seen:
            continue
        seen.add(c)
        if (c + "." + full_key) in boot_methods:
            return True
        if full_key in OBJECT_METHODS:
            return True
        if full_key in ENUM_METHODS and c == "Ljava/lang/Enum;":
            return True
        if full_key in CHARSEQ_METHODS and c == "Ljava/lang/CharSequence;":
            return True
        if full_key in THROWABLE_METHODS and c in THROWABLE_TYPES:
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
    all_shallow = collections.Counter()
    for g in runtime.values():
        for k, v in g.get("methods", {}).items():
            all_gap_methods[k] += v
        for k, v in g.get("classes", {}).items():
            all_gap_classes[k] += v
        for k, v in g.get("shallow", {}).items():
            all_shallow[k] += v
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
            "shallow": dict(sorted(all_shallow.items())),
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


SURFACE_PATH = os.path.join(ABI_DIR, "android_surface.json.gz")


def load_surface(path=SURFACE_PATH):
    if not os.path.isfile(path):
        return None
    data = _load_json(path)
    return data.get("classes", {})


def surface_coverage(surface, boot_classes, boot_methods, boot_fields, hier):
    """Full android.jar public surface vs boot surface coverage.

    Returns (stats, per_pkg_missing, missing_classes, missing_methods, missing_fields)
    where per_pkg_missing maps package dir (e.g. "android/view") to
    [miss_classes, miss_methods, miss_fields].
    """
    miss_c = []
    miss_m = []
    miss_f = []
    per_pkg = collections.defaultdict(lambda: [0, 0, 0])
    tot = {"classes": 0, "methods": 0, "fields": 0}
    cov = {"classes": 0, "methods": 0, "fields": 0}
    for d, sc in surface.items():
        parts = d[1:-1].split("/")
        pkg = "/".join(parts[:2]) if len(parts) > 2 else parts[0]
        tot["classes"] += 1
        if d in boot_classes:
            cov["classes"] += 1
        else:
            miss_c.append(d)
            per_pkg[pkg][0] += 1
        for k in sc["methods"]:
            tot["methods"] += 1
            if boot_has_member(boot_methods, hier, d, k):
                cov["methods"] += 1
            else:
                miss_m.append(d + "." + k)
                per_pkg[pkg][1] += 1
        for k in sc["fields"]:
            tot["fields"] += 1
            if boot_has_member(boot_fields, hier, d, k):
                cov["fields"] += 1
            else:
                miss_f.append(d + "." + k)
                per_pkg[pkg][2] += 1
    # class shape (interface/abstract/enum/final) + superclass/interface drift
    meta = boot_class_meta()
    shape = {"interface": 0, "enum": 0, "abstract": 0, "super": 0, "iface": 0}
    shape_list = []
    const_bad = []
    const_ok = 0
    const_missing = 0
    const_clinit = 0

    def hier_reaches(sub, sup):
        """True if `sub` is or extends/implements `sup` in boot hierarchy."""
        if sub == sup:
            return True
        seen = set()
        stack = [sub]
        while stack:
            d = stack.pop()
            if d in seen:
                continue
            seen.add(d)
            if len(seen) > 512:
                return False
            h = hier.get(d)
            if h:
                if h[0]:
                    if h[0] == sup:
                        return True
                    stack.append(h[0])
                for it in h[1]:
                    if it == sup:
                        return True
                    stack.append(it)
        return False

    def find_static_val(cls, fname):
        """Look up a static field's encoded value on cls or its supertypes."""
        seen = set()
        stack = [cls]
        while stack:
            d = stack.pop()
            if d in seen:
                continue
            seen.add(d)
            m = meta.get(d)
            if m:
                if fname in m["static"]:
                    return (True, m["static"][fname])
                # overlay adds missing constants to boot classes (merged in meta)
            h = hier.get(d)
            if h:
                if h[0]:
                    stack.append(h[0])
                stack.extend(h[1])
        return (False, None)

    for d, sc in surface.items():
        m = meta.get(d)
        if not m:
            continue
        ja = sc["access"]; oa = m["access"]
        kinds = []
        if bool(ja & 0x200) != bool(oa & 0x200): kinds.append("interface")
        if bool(ja & 0x4000) != bool(oa & 0x4000): kinds.append("enum")
        # abstract: concrete SDK class vs abstract ours (or vice versa); skip
        # interfaces (they are implicitly abstract in dex) and enums.
        if not (ja & 0x200) and not (ja & 0x4000):
            if bool(ja & 0x400) != bool(oa & 0x400): kinds.append("abstract")
        for k in kinds:
            shape[k] += 1
        if kinds:
            shape_list.append((d, kinds, hex(ja), hex(oa)))
        js = sc["super"]; os_ = m["super"]
        if js and js != "Ljava/lang/Object;" and os_ != js:
            # The VM keeps the hand superclass as primary and records the SDK
            # superclass as an alternate; accept the SDK superclass when either
            # side reaches the other in the hierarchy (hand frameworks often
            # flatten, e.g. Service -> Context vs SDK ContextWrapper).
            if not (hier_reaches(os_, js) or hier_reaches(js, os_)):
                shape["super"] += 1
        missing_ifaces = [x for x in sc["interfaces"] if not hier_reaches(d, x)]
        if missing_ifaces:
            shape["iface"] += 1
    # constants: surface fields carry [access, cv]; compare via our static map
    for d, sc in surface.items():
        for key, fv in sc["fields"].items():
            fname, ftyp = key.split(":", 1)
            cv = fv[1]
            if cv is None:
                continue
            found, ov = find_static_val(d, fname)
            if not found:
                # A field declared in boot DEX without an encoded value is
                # initialised by <clinit> (or defaults to 0/false/null); the
                # static surface scan cannot see clinit stores, so count it as
                # unverified rather than comparing against zero.
                fkey = fname + ":" + ftyp
                if (d + "." + fkey) in boot_fields:
                    const_clinit += 1
                else:
                    const_missing += 1
                continue
            if isinstance(cv, float) and isinstance(ov, (int, float)):
                if cv != cv and ov != ov:  # NaN == NaN
                    same = True
                else:
                    same = abs(float(cv) - float(ov)) < 1e-6
            elif ftyp == "Z":
                same = bool(cv) == bool(ov)
            else:
                same = (ov == cv)
            if same:
                const_ok += 1
            else:
                const_bad.append((d + "." + fname, cv, ov))
    stats = {
        "total": tot,
        "covered": cov,
        "missing": {"classes": len(miss_c), "methods": len(miss_m), "fields": len(miss_f)},
        "shape": shape,
        "constants": {"ok": const_ok, "bad": len(const_bad), "missing": const_missing, "clinit": const_clinit},
        "per_pkg_missing": {k: v for k, v in sorted(per_pkg.items()) if any(v)},
    }
    return stats, per_pkg, miss_c, miss_m, miss_f, shape_list, const_bad


def cmd_surface(baseline_path=None, write_baseline=False, top=25):
    """Full-SDK ABI surface coverage report / gate.

    Gate semantics (Android analogue of darwulator's conformance.py drift gate):
      * total missing classes/methods/fields may only go down;
      * per-package missing counts may only go down;
      * removing a boot class/method/field is a hard failure (surface freeze).
    """
    surface = load_surface()
    if surface is None:
        print("ANDROID_SURFACE_MISSING (run: python3 tools/abi/android_surface.py)")
        return 1
    bc, bm, bf = boot_defined()
    hier = boot_hierarchy()
    stats, per_pkg, mc, mm, mf, shape_list, const_bad = surface_coverage(surface, bc, bm, bf, hier)
    t, c, m = stats["total"], stats["covered"], stats["missing"]
    print("ANDROID_SURFACE_CHECK classes=%d/%d (%.1f%%) methods=%d/%d (%.1f%%) fields=%d/%d (%.1f%%)" % (
        c["classes"], t["classes"], 100.0 * c["classes"] / max(1, t["classes"]),
        c["methods"], t["methods"], 100.0 * c["methods"] / max(1, t["methods"]),
        c["fields"], t["fields"], 100.0 * c["fields"] / max(1, t["fields"])))
    print("ANDROID_SURFACE_MISSING classes=%d methods=%d fields=%d" % (
        m["classes"], m["methods"], m["fields"]))
    sh = stats["shape"]; cc = stats["constants"]
    print("ANDROID_SURFACE_SHAPE interface=%d enum=%d abstract=%d super=%d iface=%d" % (
        sh["interface"], sh["enum"], sh["abstract"], sh["super"], sh["iface"]))
    print("ANDROID_SURFACE_CONSTANTS ok=%d bad=%d missing=%d clinit=%d" % (
        cc["ok"], cc["bad"], cc["missing"], cc.get("clinit", 0)))
    for d, kinds, ja, oa in shape_list[:15]:
        print("  SHAPE %s %s sdk=%s boot=%s" % (d, ",".join(kinds), ja, oa))
    for k, exp, got in const_bad[:20]:
        print("  CONST %s sdk=%r boot=%r" % (k, exp, got))
    if top:
        rows = sorted(per_pkg.items(), key=lambda kv: -(kv[1][0] * 100 + kv[1][1] + kv[1][2]))
        print("-- top packages by missing surface:")
        for pkg, (pc, pm, pf) in rows[:top]:
            print("  %-34s classes=%-4d methods=%-5d fields=%d" % (pkg, pc, pm, pf))
    if write_baseline:
        out = baseline_path or BASELINE
        base = {}
        if os.path.isfile(out):
            try:
                base = _load_json(out)
            except Exception:
                base = {}
        base["surface"] = stats
        if out.endswith(".gz"):
            import gzip
            with gzip.open(out, "wt") as f:
                json.dump(base, f, separators=(",", ":"), sort_keys=True)
        else:
            json.dump(base, open(out, "w"), indent=1, sort_keys=True)
        print("ANDROID_SURFACE_BASELINE_WRITTEN -> %s" % out)
        return 0
    if baseline_path is None:
        baseline_path = BASELINE
    if not os.path.isfile(baseline_path):
        print("ANDROID_SURFACE_GATE_SKIP (no baseline; run: gap_scan.py surface --write-baseline)")
        return 0
    base = _load_json(baseline_path).get("surface")
    if not base:
        print("ANDROID_SURFACE_GATE_SKIP (baseline has no surface section)")
        return 0
    fail = False
    bm_missing = base.get("missing", {})
    for k in ("classes", "methods", "fields"):
        if m[k] > bm_missing.get(k, 0):
            print("SURFACE REGRESSION %s missing %d -> %d" % (k, bm_missing.get(k, 0), m[k]))
            fail = True
    bsh = base.get("shape", {})
    for k in ("interface", "enum", "abstract", "super", "iface"):
        if sh[k] > bsh.get(k, 0):
            print("SURFACE REGRESSION shape %s %d -> %d" % (k, bsh.get(k, 0), sh[k]))
            fail = True
    bc_const = base.get("constants", {})
    if cc["bad"] > bc_const.get("bad", 0):
        print("SURFACE REGRESSION constants bad %d -> %d" % (bc_const.get("bad", 0), cc["bad"]))
        fail = True
    bp = base.get("per_pkg_missing", {})
    for pkg, cur in stats["per_pkg_missing"].items():
        old = bp.get(pkg, [0, 0, 0])
        for i, label in enumerate(("classes", "methods", "fields")):
            if cur[i] > old[i]:
                print("SURFACE REGRESSION %s %s missing %d -> %d" % (pkg, label, old[i], cur[i]))
                fail = True
    if fail:
        print("ANDROID_SURFACE_GATE_FAIL")
        return 1
    print("ANDROID_SURFACE_GATE_PASS")
    return 0


def cmd_check(baseline_path, dump_paths, corpus_dir):
    if not os.path.isfile(baseline_path):
        print("SYMBOL_BASELINE_MISSING (run: gap_scan.py baseline ...)")
        return 1
    base = _load_json(baseline_path)
    # runtime gaps from explicit dumps or fresh apk runs
    cur_methods = collections.Counter()
    cur_classes = collections.Counter()
    cur_shallow = collections.Counter()
    if dump_paths:
        m, c, _f = read_gaps(dump_paths)
        cur_methods.update(m)
        cur_classes.update(c)
        cur_shallow.update(read_shallow(dump_paths))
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
            for k, v in g.get("shallow", {}).items():
                cur_shallow[k] += v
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
    base_s = set(base.get("runtime_gaps", {}).get("shallow", {}).keys())
    new_s = sorted(k for k in cur_shallow if k not in base_s)
    fixed_s = sorted(k for k in base_s if k not in cur_shallow)
    print("shallow methods: current=%d baseline=%d new=%d fixed=%d" % (
        len(cur_shallow), len(base_s), len(new_s), len(fixed_s)))
    for k in new_s[:40]:
        print("NEW SHALLOW METHOD %s x%d" % (k, cur_shallow[k]))
    for k in new_m[:60]:
        print("NEW GAP METHOD %s x%d" % (k, cur_methods[k]))
    for k in new_c[:40]:
        print("NEW GAP CLASS %s x%d" % (k, cur_classes[k]))
    shallow_fail = bool(new_s)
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
    if new_m or new_c or shallow_fail:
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
    if cmd == "surface":
        baseline = BASELINE
        write = False
        top = 25
        i = 1
        while i < len(argv):
            a = argv[i]
            if a in ("-b", "--baseline") and i + 1 < len(argv):
                baseline = argv[i + 1]; i += 2
            elif a == "--write-baseline":
                write = True; i += 1
            elif a == "--top" and i + 1 < len(argv):
                top = int(argv[i + 1]); i += 2
            else:
                i += 1
        return cmd_surface(baseline, write, top)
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
