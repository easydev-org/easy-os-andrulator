#!/usr/bin/env python3
"""S1.4: generate the `android.*` ABI overlay DEX from the SDK android.jar.

The overlay is a second DEX loaded after our hand-written boot.dex.  It carries:

  * every android.* class referenced by the APK corpus that boot.dex lacks
    (public SDK descriptors, hierarchy, fields, constructors and methods);
  * missing public methods/fields of classes that boot.dex already defines
    (same class descriptor; the VM merges members not already present).

The DEX is emitted directly (pure Python, exact JVM descriptors), so there is
no Kotlin compiler involvement and no nullability/override shadowing issues.
Bodies are minimal bytecode: return-default / const 0 / throw a stub
exception for abstract interface methods (the VM's generic return-default
logic is bypassed because the method now resolves to a real DEX method).

Usage:
  python3 tools/abi/gen_overlay.py [apk ...]
Writes tests/phase0/out/overlay.dex.
"""
import collections
import glob
import json
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import android_jar as aj
import gap_scan as gs
import gen_missing as gm

OUT_DEX = os.path.join(ROOT, "tests", "phase0", "out", "overlay.dex")

# ---------------------------------------------------------------------------
# DEX encoder
# ---------------------------------------------------------------------------
def _uleb(n):
    out = bytearray()
    while True:
        b = n & 0x7f
        n >>= 7
        if n:
            out.append(b | 0x80)
        else:
            out.append(b)
            return bytes(out)


def _sleb(n):
    out = bytearray()
    more = True
    while more:
        b = n & 0x7f
        n >>= 7
        if (n == 0 and not (b & 0x40)) or (n == -1 and (b & 0x40)):
            more = False
        else:
            b |= 0x80
        out.append(b)
    return bytes(out)


def _u4(x):
    return struct.pack("<I", x & 0xffffffff)


def _u2(x):
    return struct.pack("<H", x & 0xffff)


# Method access flags
ACC_PUBLIC = 0x0001
ACC_PRIVATE = 0x0002
ACC_STATIC = 0x0008
ACC_FINAL = 0x0010
ACC_SYNCHRONIZED = 0x0020
ACC_BRIDGE = 0x0040
ACC_VARARGS = 0x0080
ACC_NATIVE = 0x0100
ACC_ABSTRACT = 0x0400
ACC_STRICT = 0x0800
ACC_SYNTHETIC = 0x1000


def method_return_bytes(ret, stub_call=None):
    """Return-default bytecode for a descriptor.

    For reference returns, `stub_call` (a bytes blob from
    `stub_make_insns(desc)`) is used when provided so callers get a
    synthesized instance (same behavior as the VM generic stub) instead of
    null; primitive returns are const 0.
    """
    if ret == "V":
        return b"\x0e\x00\x00\x00"  # return-void; nop
    if ret in ("Z", "B", "C", "S", "I"):
        return b"\x12\x00\x0f\x00"  # const/4 v0, 0 ; return v0
    if ret == "J":
        return b"\x12\x00\x10\x00"  # const/4 v0, 0 ; return-wide v0
    if ret == "F":
        return b"\x12\x00\x11\x00"  # const/4 v0, 0 ; return v0
    if ret == "D":
        return b"\x12\x00\x12\x00"  # const/4 v0, 0 ; return-wide v0
    if stub_call is not None:
        return stub_call
    return b"\x12\x00\x0b\x00"  # const/4 v0, 0 ; return-object v0


def method_throw_stub_bytes():
    # throw new java/lang/UnsupportedOperationException()
    # new-instance v0, type@0000 ; invoke-direct {v0}, method@0000 ; throw v0
    return b"\x22\x00\x00\x00" + b"\x70\x00\x00\x00\x00\x00" + b"\x27\x00"


def _enc_signed_bytes(v, maxlen):
    """Minimal little-endian two's-complement encoding (1..maxlen bytes)."""
    v = int(v)
    out = bytearray()
    for n in range(1, maxlen + 1):
        lo = -(1 << (8 * n - 1))
        hi = (1 << (8 * n - 1)) - 1
        if lo <= v <= hi:
            out = bytearray((v & ((1 << (8 * n)) - 1)).to_bytes(n, "little"))
            return bytes(out)
    return (v & ((1 << (8 * maxlen)) - 1)).to_bytes(maxlen, "little")


def _enc_right_zero_bytes(v, maxlen):
    """Floating point: little-endian bytes with trailing zero bytes trimmed."""
    b = bytearray(v)
    n = len(b)
    while n > 0 and b[n - 1] == 0:
        n -= 1
    return bytes(b[:max(1, n)])


def _encode_static_value(typ, v, sidx):
    """DEX encoded_value: header byte = (arg << 5) | value_type."""
    if v is None:
        if typ in ("Z", "B", "S", "C", "I"):
            return bytes([0x04, 0x00])  # int 0 (1-byte arg)
        if typ == "J":
            return bytes([0x06, 0x00])
        if typ == "F":
            return bytes([0x10, 0x00])
        if typ == "D":
            return bytes([0x11, 0x00])
        return bytes([0x1e])  # VALUE_NULL
    if typ == "Z":
        return bytes([0x1f | ((1 if v else 0) << 5)])  # VALUE_BOOLEAN
    if typ == "B":
        return bytes([0x00 & 0x1f, int(v) & 0xff])  # VALUE_BYTE, arg=0
    if typ == "S":
        b = _enc_signed_bytes(v, 2)
        return bytes([0x02 | ((len(b) - 1) << 5)]) + b
    if typ == "C":
        u = int(v) & 0xffff
        b = u.to_bytes(2, "little")
        n = 1 if u <= 0xff else 2
        return bytes([0x03 | ((n - 1) << 5)]) + b[:n]
    if typ == "I":
        b = _enc_signed_bytes(v, 4)
        return bytes([0x04 | ((len(b) - 1) << 5)]) + b
    if typ == "J":
        b = _enc_signed_bytes(v, 8)
        return bytes([0x06 | ((len(b) - 1) << 5)]) + b
    if typ == "F":
        b = _enc_right_zero_bytes(struct.pack("<f", float(v)), 4)
        return bytes([0x10 | ((len(b) - 1) << 5)]) + b
    if typ == "D":
        b = _enc_right_zero_bytes(struct.pack("<d", float(v)), 8)
        return bytes([0x11 | ((len(b) - 1) << 5)]) + b
    if typ == "Ljava/lang/String;":
        idx = sidx.get(str(v), 0)
        b = idx.to_bytes(max(1, (idx.bit_length() + 7) // 8), "little")
        return bytes([0x17 | ((len(b) - 1) << 5)]) + b
    return bytes([0x1e])


class DexBuilder:
    def __init__(self):
        self.strings = {}   # str -> idx
        self.types = {}     # desc -> idx
        self.protos = {}    # (ret, params tuple) -> idx
        self.fields = {}    # (cls, name, typ) -> idx
        self.methods = {}   # (cls, name, proto) -> idx
        self.string_list = []
        self.type_list = []
        self.proto_list = []
        self.field_list = []
        self.method_list = []
        self.classes = []   # dicts
        self._added = set()

    def s(self, st):
        if st not in self.strings:
            self.strings[st] = len(self.string_list)
            self.string_list.append(st)
        return self.strings[st]

    def t(self, desc):
        if desc not in self.types:
            self.types[desc] = len(self.type_list)
            self.type_list.append(desc)
            self.s(desc)  # every type descriptor lives in the string table
        return self.types[desc]

    def p(self, ret, params):
        key = (ret, tuple(params))
        if key not in self.protos:
            self.protos[key] = len(self.proto_list)
            self.proto_list.append(key)
            def sh(x):
                return x if x in "VZBCSIJFD" else "L"
            self.s(sh(ret) + "".join(sh(p) for p in params))
            self.t(ret)
            for p in params:
                self.t(p)
        return self.protos[key]

    def f(self, cls, name, typ):
        key = (cls, name, typ)
        if key not in self.fields:
            self.fields[key] = len(self.field_list)
            self.field_list.append(key)
            self.s(name)
            self.t(cls); self.t(typ)
        return self.fields[key]

    def m(self, cls, name, proto):
        key = (cls, name, proto)
        if key not in self.methods:
            self.methods[key] = len(self.method_list)
            self.method_list.append(key)
            self.s(name)
            self.t(cls)
            ret, params = proto
            self.t(ret)
            for p in params:
                self.t(p)
        return self.methods[key]

    def add_class(self, desc, access, superclass, interfaces, static_fields, inst_fields,
                  direct_methods, virtual_methods, static_values=None):
        if desc in self._added:
            return
        self._added.add(desc)
        # static_values are kept in the same order as static_fields; build()
        # reorders both together by the final field_ids index (DEX requires
        # encoded_array values in field_ids order).
        for typ, cv in (static_values or []):
            if typ == "Ljava/lang/String;" and isinstance(cv, str):
                self.s(cv)
        self.t(desc)
        self.t("Landru/stub/Stub;")
        self.s("make")
        self.p("Ljava/lang/Object;", ["Ljava/lang/String;", "I"])
        # register the Stub.make method id in the method table
        self.methods.setdefault(("Landru/stub/Stub;", "make", ("Ljava/lang/Object;", ("Ljava/lang/String;", "I"))), len(self.method_list))
        if len(self.method_list) < len(self.methods):
            self.method_list.append(("Landru/stub/Stub;", "make", ("Ljava/lang/Object;", ("Ljava/lang/String;", "I"))))
        for code in [m[4] for m in direct_methods] + [m[4] for m in virtual_methods]:
            if isinstance(code, tuple) and code and code[0] == "stubret":
                self.s(code[1])
        if superclass:
            self.t(superclass)
        for i in interfaces:
            self.t(i)
        for acc, name, typ, cv in static_fields:
            self.f(desc, name, typ)
        for acc, name, typ in inst_fields:
            self.f(desc, name, typ)
        for acc, name, ret, params, code in direct_methods:
            self.p(ret, params)
            self.m(desc, name, (ret, tuple(params)))
        for acc, name, ret, params, code in virtual_methods:
            self.p(ret, params)
            self.m(desc, name, (ret, tuple(params)))
        self.classes.append({
            "desc": desc, "access": access, "super": superclass, "interfaces": interfaces,
            "static_fields": static_fields, "inst_fields": inst_fields,
            "direct_methods": direct_methods, "virtual_methods": virtual_methods,
            "static_values": static_values or [],
        })

    def build(self):
        # --- sort tables in DEX required order ---------------------------
        # string_ids sorted by UTF-16 code units (approximate via utf8/utf16 key)
        strings = sorted(self.string_list, key=lambda s: [ord(c) for c in s])
        sidx = {s: i for i, s in enumerate(strings)}
        # types sorted by descriptor string index
        types = sorted(self.type_list, key=lambda d: sidx[d])
        tidx = {d: i for i, d in enumerate(types)}
        # protos sorted by (return type index, param type list)
        protos = sorted(self.proto_list, key=lambda p: (tidx[p[0]], tuple(tidx[x] for x in p[1])))
        pidx = {p: i for i, p in enumerate(protos)}
        # fields sorted by (class, name, type)
        fields = sorted(self.field_list, key=lambda f: (tidx[f[0]], sidx[f[1]], tidx[f[2]]))
        fidx = {f: i for i, f in enumerate(fields)}
        # methods sorted by (class, name, proto)
        methods = sorted(self.method_list, key=lambda m: (tidx[m[0]], sidx[m[1]], pidx[m[2]]))
        midx = {m: i for i, m in enumerate(methods)}

        # --- layout --------------------------------------------------------
        header_size = 0x70
        off = header_size
        sections = []

        def align4(x):
            return (x + 3) & ~3

        # string_ids
        string_ids_off = align4(off)
        off = string_ids_off + 4 * len(strings)
        type_ids_off = align4(off)
        off = type_ids_off + 4 * len(types)
        proto_ids_off = align4(off)
        off = proto_ids_off + 12 * len(protos)
        field_ids_off = align4(off)
        off = field_ids_off + 8 * len(fields)
        method_ids_off = align4(off)
        off = method_ids_off + 8 * len(methods)
        class_defs_off = align4(off)
        off = class_defs_off + 32 * len(self.classes)

        blob = bytearray()

        def put_at(target, data):
            nonlocal blob
            if len(blob) < target:
                blob.extend(b"\x00" * (target - len(blob)))
            if len(blob) > target:
                raise ValueError("overlapping layout")
            blob.extend(data)

        def place(data, align=1):
            nonlocal off
            o = (off + align - 1) // align * align if align > 1 else off
            if o > off:
                off = o
            start = off
            off += len(data)
            return start, data

        placements = []  # (offset, bytes)
        # string_data
        string_data_off = {}
        for i, s in enumerate(strings):
            enc = s.encode("utf-8")  # DEX MUTF-8; ASCII/UTF-8 adequate for descriptors/names
            utf16_len = len(s)
            d = _uleb(utf16_len) + enc + b"\x00"
            o, data = place(d)
            string_data_off[i] = o
            placements.append((o, data))
        # type_list for protos (params)
        type_list_off = {}
        type_lists = []
        for ret, params in protos:
            if params:
                key = tuple(tidx[x] for x in params)
                if key not in type_list_off and key not in type_lists:
                    type_lists.append(key)
        for key in type_lists:
            d = _u4(len(key)) + b"".join(_u2(x) for x in key)
            o, data = place(d, 4)
            type_list_off[key] = o
            placements.append((o, data))
        # interface type lists for classes
        iface_list_off = {}
        for c in self.classes:
            if c["interfaces"]:
                key = tuple(tidx[x] for x in c["interfaces"])
                if key not in iface_list_off:
                    d = _u4(len(key)) + b"".join(_u2(x) for x in key)
                    o, data = place(d, 4)
                    iface_list_off[key] = o
                    placements.append((o, data))

        def enc_insns_size(insns):
            return len(insns) // 2

        # code items for methods with code
        code_off = {}
        for ci, c in enumerate(self.classes):
            for acc, name, ret, params, code in c["direct_methods"] + c["virtual_methods"]:
                if code is None:
                    continue
                key = (ci, name, ret, tuple(params), acc)
                if key in code_off:
                    continue
                if isinstance(code, tuple) and code and code[0] == "stubret":
                    # invoke-static {v0,v1}, Stub.make(desc, 2) -> move-result-object v0
                    # v0 = const-string desc; v1 = 2
                    rdesc = code[1]
                    str_idx = sidx[rdesc]
                    mk = midx[("Landru/stub/Stub;", "make", ("Ljava/lang/Object;", ("Ljava/lang/String;", "I")))]
                    insns = bytearray()
                    # const-string v0, string@idx (format 21c)
                    insns += b"\x1a" + b"\x00" + _u2(str_idx)
                    # const/4 v1, 2
                    insns += b"\x12" + b"\x21"
                    # invoke-static {v0, v1}, method@mk (format 35c: 0x71, A=2, C=v0? need order)
                    # 35c encoding: op | A(4)|G(4) | BBBB | F(4)|C(4)|D(4)|E(4)
                    # args in {C, D, E, F, G}: we use C=v0, D=v1
                    insns += b"\x71" + b"\x22" + _u2(mk) + b"\x10" + b"\x00"
                    # move-result-object v0
                    insns += b"\x0c" + b"\x00"
                    # return-object v0
                    insns += b"\x11" + b"\x00"
                    # pad to 4-byte multiple
                    while len(insns) % 4:
                        insns += b"\x00"
                    insns = bytes(insns)
                elif isinstance(code, tuple) and code and code[0] == "ctor":
                    sup = c["super"]
                    sp = tuple(code[3])
                    insns = b"\x0e\x00\x00\x00"  # return-void
                    if sup and sup != "Ljava/lang/Object;":
                        if ("V", ()) in [k[2] for k in midx if k[0] == sup and k[1] == "<init>"]:
                            insns = b"\x70\x10\x00\x00" + _u2(midx[(sup, "<init>", ("V", ()))]) + b"\x0e\x00\x00\x00"
                        else:
                            # no no-arg super ctor in overlay: cannot call; leave return-void
                            pass
                else:
                    insns = code
                # registers_size: at least 1 for local v0 + params (approx)
                regs = max(1, sum(2 if p in ("J", "D") else 1 for p in params)) + 2
                ins_size = sum(2 if p in ("J", "D") else 1 for p in params)
                outs_size = 0
                tries_size = 0
                debug_info_off = 0
                hdr = _u2(regs) + _u2(ins_size) + _u2(outs_size) + _u2(tries_size) + _u4(debug_info_off) + _u4(len(insns) // 2)
                data = hdr + insns
                if len(data) % 4:
                    data += b"\x00" * (4 - len(data) % 4)
                o, d = place(data, 4)
                code_off[key] = o
                placements.append((o, d))

        # class_data items (after code)
        class_data_off = {}
        for ci, c in enumerate(self.classes):
            sf = sorted([(fidx[(c["desc"], n, t)], a) for a, n, t, cv in c["static_fields"]])
            inf = sorted([(fidx[(c["desc"], n, t)], a) for a, n, t in c["inst_fields"]])
            dm = []
            for acc, name, ret, params, code in c["direct_methods"]:
                mi = midx[(c["desc"], name, (ret, tuple(params)))]
                key = (ci, name, ret, tuple(params), acc)
                dm.append((mi, acc, code_off.get(key, 0) if code is not None else 0))
            dm.sort()
            vm = []
            for acc, name, ret, params, code in c["virtual_methods"]:
                mi = midx[(c["desc"], name, (ret, tuple(params)))]
                key = (ci, name, ret, tuple(params), acc)
                vm.append((mi, acc, code_off.get(key, 0) if code is not None else 0))
            vm.sort()
            if not (sf or inf or dm or vm):
                class_data_off[ci] = 0
                continue
            buf = bytearray()
            buf += _uleb(len(sf)) + _uleb(len(inf)) + _uleb(len(dm)) + _uleb(len(vm))
            prev = 0
            for idx, acc in sf:
                buf += _uleb(idx - prev) + _uleb(acc)
                prev = idx
            prev = 0
            for idx, acc in inf:
                buf += _uleb(idx - prev) + _uleb(acc)
                prev = idx
            prev = 0
            for idx, acc, co in dm:
                buf += _uleb(idx - prev) + _uleb(acc) + _uleb(co)
                prev = idx
            prev = 0
            for idx, acc, co in vm:
                buf += _uleb(idx - prev) + _uleb(acc) + _uleb(co)
                prev = idx
            o, d = place(bytes(buf))
            class_data_off[ci] = o
            placements.append((o, d))

        # static values (encoded_array) for classes with constants
        sv_off = {}
        for ci, c in enumerate(self.classes):
            if not c["static_values"]:
                continue
            by_idx = sorted(zip([(fidx[(c["desc"], n, t)], a) for a, n, t, cv in c["static_fields"]],
                                c["static_values"]), key=lambda x: x[0][0])
            vals = [v for _, v in by_idx]
            buf = bytearray(_uleb(len(vals)))
            for typ, v in vals:
                buf += _encode_static_value(typ, v, sidx)
            o, d = place(bytes(buf))
            sv_off[ci] = o
            placements.append((o, d))

        end = off
        image = bytearray(end)
        for o, d in placements:
            image[o:o + len(d)] = d

        # --- write tables -------------------------------------------------
        def wr(off2, data):
            image[off2:off2 + len(data)] = data

        sids = b"".join(_u4(string_data_off[i]) for i in range(len(strings)))
        wr(string_ids_off, sids)
        tids = b"".join(_u4(sidx[t]) for t in types)
        wr(type_ids_off, tids)
        pids = bytearray()
        for ret, params in protos:
            shorty = ret if ret in "VZBCSIJFD" else "L"
            if ret in ("V", "Z", "B", "C", "S", "I", "J", "F", "D"):
                shorty = "V" if ret == "V" else ("I" if ret in "IBCSI" else ret)
            def sh(x):
                return x if x in "VZBCSIJFD" else "L"
            shorty = sh(ret) + "".join(sh(p) for p in params)
            pids += _u4(sidx[shorty]) + _u4(tidx[ret]) + _u4(type_list_off.get(tuple(tidx[x] for x in params), 0) if params else 0)
        wr(proto_ids_off, bytes(pids))
        fids = b"".join(_u2(tidx[c]) + _u2(tidx[t]) + _u4(sidx[n]) for (c, n, t) in fields)
        wr(field_ids_off, fids)
        mids = b"".join(_u2(tidx[c]) + _u2(pidx[p]) + _u4(sidx[n]) for (c, n, p) in methods)
        wr(method_ids_off, mids)
        cdefs = bytearray()
        for ci, c in enumerate(self.classes):
            cdefs += _u4(tidx[c["desc"]]) + _u4(c["access"])
            cdefs += _u4(tidx[c["super"]] if c["super"] else 0xffffffff)
            ifaces_off = iface_list_off.get(tuple(tidx[x] for x in c["interfaces"]), 0) if c["interfaces"] else 0
            cdefs += _u4(ifaces_off) + _u4(0xffffffff) + _u4(0)
            cdefs += _u4(class_data_off.get(ci, 0)) + _u4(sv_off.get(ci, 0))
        wr(class_defs_off, bytes(cdefs))

        # header
        hdr = bytearray(0x70)
        hdr[0:8] = b"dex\n035\x00"
        struct.pack_into("<I", hdr, 0x20, end)          # file_size
        struct.pack_into("<I", hdr, 0x24, 0x70)         # header_size
        struct.pack_into("<I", hdr, 0x28, 0x12345678)   # endian_tag
        struct.pack_into("<I", hdr, 0x2c, 0)            # link_size
        struct.pack_into("<I", hdr, 0x30, 0)            # link_off
        struct.pack_into("<I", hdr, 0x34, 0)            # map_off
        struct.pack_into("<I", hdr, 0x38, len(strings))
        struct.pack_into("<I", hdr, 0x3c, string_ids_off)
        struct.pack_into("<I", hdr, 0x40, len(types))
        struct.pack_into("<I", hdr, 0x44, type_ids_off)
        struct.pack_into("<I", hdr, 0x48, len(protos))
        struct.pack_into("<I", hdr, 0x4c, proto_ids_off)
        struct.pack_into("<I", hdr, 0x50, len(fields))
        struct.pack_into("<I", hdr, 0x54, field_ids_off)
        struct.pack_into("<I", hdr, 0x58, len(methods))
        struct.pack_into("<I", hdr, 0x5c, method_ids_off)
        struct.pack_into("<I", hdr, 0x60, len(self.classes))
        struct.pack_into("<I", hdr, 0x64, class_defs_off)
        struct.pack_into("<I", hdr, 0x68, 0)            # data_size (unused by parser)
        struct.pack_into("<I", hdr, 0x6c, 0)            # data_off
        image[0:0x70] = hdr
        # adler32 checksum at 8, sha1 signature at 12 (optional; parser ignores)
        import zlib, hashlib
        sig = hashlib.sha1(image[0x20:]).digest()
        image[12:32] = sig
        struct.pack_into("<I", image, 8, zlib.adler32(image[12:]) & 0xffffffff)
        return bytes(image)


# ---------------------------------------------------------------------------
# Plan + emit overlay
# ---------------------------------------------------------------------------
def code_for(ret):
    return method_return_bytes(ret)


def descriptor_has_method(jc, name, proto):
    return any(n == name and p == proto for a, n, p in jc["methods"])


def compute_extra_members(jar, s, boot_sets, gen):
    def resolve_member(cls, name, proto, typ=None):
        seen = set()
        stack = [cls]
        while stack:
            c = stack.pop(0)
            if c in seen:
                continue
            seen.add(c)
            jc = jar.get(c[1:-1])
            if jc:
                if typ is None:
                    for a, n2, p2 in jc["methods"]:
                        if n2 == name and p2 == proto:
                            return c
                else:
                    if name in jc["fields"]:
                        return c
                if jc.get("super"):
                    stack.append("L" + jc["super"] + ";")
                for i in jc.get("interfaces", []):
                    stack.append("L" + i + ";")
        return None

    miss_m = collections.defaultdict(list)
    miss_f = collections.defaultdict(list)
    for m in s["missing_methods"]:
        cls, rest = m.split(";.", 1)
        cls += ";"
        name = rest.split("(")[0]
        proto = rest[len(name):]
        own = resolve_member(cls, name, proto)
        if own is None:
            if cls in boot_sets[0] or cls in gen or cls[1:-1] in jar:
                own = cls
            else:
                continue
        if own.startswith("Ljava/"):
            own = cls
        if own != cls and own not in boot_sets[0] and own not in gen:
            own = cls
        if any(n == name and p == proto for n, p in miss_m[own]):
            continue
        if (name + proto) in boot_sets[1]:
            continue
        miss_m[own].append((name, proto))
    for f in s["missing_fields"]:
        cls, rest = f.split(";.", 1)
        cls += ";"
        fname, ftyp = tuple(rest.split(":", 1))
        own = resolve_member(cls, fname, None, typ=ftyp)
        if own is not None:
            if own.startswith("Ljava/"):
                own = cls
            if own != cls and own not in boot_sets[0] and own not in gen:
                own = cls
            if (fname + ":" + ftyp) in boot_sets[2]:
                continue
            if not any(n == fname and t == ftyp for n, t in miss_f[own]):
                miss_f[own].append((fname, ftyp))
            continue
        if cls in boot_sets[0] or cls in gen:
            if (fname + ":" + ftyp) in boot_sets[2]:
                continue
            if not any(n == fname and t == ftyp for n, t in miss_f[cls]):
                miss_f[cls].append((fname, ftyp))
    return miss_m, miss_f


SURFACE_PATH = os.path.join(ROOT, "tests", "abi", "android_surface.json.gz")


def load_surface(path=SURFACE_PATH):
    import gzip
    with gzip.open(path, "rt") as f:
        return json.load(f)["classes"]


def full_surface_gaps(surface, boot_sets, jar, all_known):
    """Return (missing classes, miss_m, miss_f) for the whole SDK surface.

    missing classes are all android/* surface classes the boot framework does
    not define; miss_m/miss_f are members declared by the SDK on classes that
    boot does define but which cannot be resolved through the boot hierarchy.
    """
    boot_c, boot_m, boot_f, boot_hier = boot_sets[0], boot_sets[1], boot_sets[2], boot_sets[3] if len(boot_sets) > 3 else {}
    gen = set()
    for d in surface:
        if d in boot_c or d in all_known:
            continue
        gen.add(d)
    # closure: any android/* type referenced from the generated surface that
    # exists in android.jar and is not defined by boot/hand sources must be
    # generated too (surface already includes all public android/* classes, so
    # this is only for nested/package-private refs in signatures).
    miss_m = collections.defaultdict(list)
    miss_f = collections.defaultdict(list)
    for d, sc in surface.items():
        if d not in boot_c:
            continue
        jc = jar.get(d[1:-1])
        if not jc:
            continue
        for key in sc["methods"]:
            if not gs.boot_has_member(boot_m, boot_hier, d, key):
                name = key.split("(", 1)[0]
                proto = key[len(name):]
                miss_m[d].append((name, proto))
        for key in sc["fields"]:
            if not gs.boot_has_member(boot_f, boot_hier, d, key):
                name, typ = key.split(":", 1)
                miss_f[d].append((name, typ))
    return gen, miss_m, miss_f


def full_surface_console_extra(surface, boot_c, boot_m, boot_f, boot_hier, all_known, jar):
    """Additional surface methods/fields for classes that boot defines but the
    boot DEX hierarchy cannot resolve, plus constructors for new classes."""
    pass


def emit_overlay(jar, s, boot_sets, classes, all_known, gen, only=None, only_cls=None, extra_m=None, extra_f=None):
    emit_overlay._extra_m = dict(extra_m or {})
    emit_overlay._extra_f = dict(extra_f or {})
    b = DexBuilder()
    for desc in (sorted(gen | getattr(emit_overlay, "_extra_classes", set())) if only != 'members' else []):
        jc = jar.get(desc[1:-1])
        if jc is None:
            jc = {"access": aj.ACC_PUBLIC, "super": "java/lang/Object", "interfaces": [], "fields": {}, "methods": []}
        access = jc["access"] & ~ACC_SYNTHETIC
        is_iface = bool(access & aj.ACC_INTERFACE)
        is_enum = bool(access & aj.ACC_ENUM)
        sup = jc.get("super")
        superclass = ("L" + sup + ";") if sup else None
        interfaces = ["L" + i + ";" for i in jc.get("interfaces", [])]
        # static/instance fields
        static_fields = []
        inst_fields = []
        static_values = []
        for fname, (a, typ, cv) in jc["fields"].items():
            if a & (aj.ACC_PRIVATE | aj.ACC_SYNTHETIC):
                continue
            if a & aj.ACC_STATIC:
                static_fields.append((a, fname, typ, cv))
                static_values.append((typ, cv))
            else:
                inst_fields.append((a, fname, typ))
        direct = []
        virtual = []
        # constructors (new classes only)
        if not is_iface and not is_enum:
            ctors = [(a, p) for a, n, p in jc["methods"] if n == "<init>" and not (a & (aj.ACC_PRIVATE | aj.ACC_SYNTHETIC))]
            if not ctors:
                ctors = [(ACC_PUBLIC, "()V")]
            for a, proto in ctors:
                params, ret = aj.parse_proto(proto)
                direct.append((a | ACC_PUBLIC, "<init>", "V", params, ("ctor", None, params, [])))
        for a, name, proto in gm.jar_public_methods(jc, is_iface):
            if name in ("<init>", "<clinit>"):
                continue
            params, ret = aj.parse_proto(proto)
            if is_iface and not (a & aj.ACC_STATIC) and not (a & aj.ACC_ABSTRACT):
                a |= aj.ACC_ABSTRACT
            if (not is_iface) and (a & aj.ACC_ABSTRACT):
                # concrete class with abstract method (SDK abstract class): make class abstract
                pass
            # static -> direct, instance -> virtual
            if a & aj.ACC_STATIC:
                code = None if (a & aj.ACC_ABSTRACT) else code_for(ret)
                direct.append((a, name, ret, params, code))
            else:
                code = None if (a & aj.ACC_ABSTRACT) or is_iface else code_for(ret)
                virtual.append((a, name, ret, params, code))
        # if any virtual method has code=None (abstract), mark class abstract
        if any(c is None for a, n, r, p, c in virtual):
            access |= aj.ACC_ABSTRACT
        # extra APK-referenced members not in android.jar (Object/Enum-inherited
        # toString/ordinal, newer-SDK APIs): declare them on the new class too.
        _xm = getattr(emit_overlay, "_extra_m", {})
        _xf = getattr(emit_overlay, "_extra_f", {})
        for name2, proto in _xm.get(desc, []):
            params, ret = aj.parse_proto(proto)
            if any(n == name2 and p == proto for a, n, p in jc["methods"]):
                continue
            if descriptor_has_method(jc, name2, proto):
                continue
            acc = aj.ACC_PUBLIC | (aj.ACC_STATIC if False else 0)
            code = code_for(ret)
            if is_iface:
                virtual.append((acc, name2, ret, params, None))
            else:
                virtual.append((acc, name2, ret, params, code))
        for fname, ftyp in _xf.get(desc, []):
            if fname in jc["fields"]:
                continue
            inst_fields.append((aj.ACC_PUBLIC, fname, ftyp))
        if any(c is None for a, n, r, p, c in virtual):
            access |= aj.ACC_ABSTRACT
        b.add_class(desc, access, superclass, interfaces, static_fields, inst_fields,
                    direct, virtual, static_values)

    # Keep the computed miss lists for new-class extra members (set inside
    # emit_overlay after grouping).
    for cls in sorted(set([k for k in s["missing_fields"]])):
        pass
    for m in s["missing_methods"]:
        pass
    # group missing methods/fields, resolving members declared on a jar
    # supertype to the declaring class (the DEX method/field ref names the
    # declaring class, but javac/AndroidX stubs sometimes reference through a
    # subclass in older/newer API combinations).
    def resolve_member(cls, name, proto, typ=None):
        seen = set()
        stack = [cls]
        while stack:
            c = stack.pop(0)
            if c in seen:
                continue
            seen.add(c)
            jc = jar.get(c[1:-1])
            if jc:
                if typ is None:
                    for a, n2, p2 in jc["methods"]:
                        if n2 == name and p2 == proto:
                            return c
                else:
                    if name in jc["fields"]:
                        return c
                if jc.get("super"):
                    stack.append("L" + jc["super"] + ";")
                for i in jc.get("interfaces", []):
                    stack.append("L" + i + ";")
        return None

    miss_m = collections.defaultdict(list)
    miss_f = collections.defaultdict(list)
    for m in s["missing_methods"]:
        cls, rest = m.split(";.", 1)
        cls += ";"
        name = rest.split("(")[0]
        proto = rest[len(name):]
        own = resolve_member(cls, name, proto)
        if own is None:
            # APK references an API newer than the API-35 jar (or a hidden one):
            # declare it on the referenced class.
            if cls in boot_sets[0] or cls in gen or cls[1:-1] in jar:
                own = cls
            else:
                continue
        if own.startswith("Ljava/"):
            # Object/Enum-inherited method (toString/hashCode/ordinal/...):
            # declare on the Android class itself.
            own = cls
        if own != cls and own not in boot_sets[0] and own not in gen:
            continue
        miss_m[own].append((name, proto))
    for f in s["missing_fields"]:
        cls, rest = f.split(";.", 1)
        cls += ";"
        fname, ftyp = tuple(rest.split(":", 1))
        own = resolve_member(cls, fname, None, typ=ftyp)
        if own is not None:
            if own.startswith("Ljava/"):
                own = cls
            if own == cls or own in boot_sets[0] or own in gen:
                miss_f[own].append((fname, ftyp))
            continue
        # APK references a field not in API-35 android.jar (newer SDK / hidden):
        # declare it on the referenced owner so the symbol resolves.
        if cls in boot_sets[0] or cls in gen:
            miss_f[cls].append((fname, ftyp))
    # APK references methods not found in android.jar (newer SDK APIs, inherited
    # java.lang.Object/Enum methods, etc.): declare on the owner.
    for m in s["missing_methods"]:
        cls, rest = m.split(";.", 1)
        cls += ";"
        name2 = rest.split("(")[0]
        proto = rest[len(name2):]
        if any(n == name2 and p == proto for n, p in miss_m.get(cls, [])):
            continue
        if cls in boot_sets[0]:
            if (name2 + proto) not in boot_sets[1]:
                miss_m[cls].append((name2, proto))
        elif cls in gen:
            miss_m[cls].append((name2, proto))
    for f in s["missing_fields"]:
        cls, rest = f.split(";.", 1)
        cls += ";"
        fname, ftyp = tuple(rest.split(":", 1))
        if any(n == fname and t == ftyp for n, t in miss_f.get(cls, [])):
            continue
        if cls in boot_sets[0]:
            if (fname + ":" + ftyp) not in boot_sets[2]:
                miss_f[cls].append((fname, ftyp))
        elif cls in gen:
            miss_f[cls].append((fname, ftyp))

    if extra_m is not None:
        miss_m = collections.defaultdict(list, extra_m)
    if extra_f is not None:
        miss_f = collections.defaultdict(list, extra_f)
    # Shape-only overlay entries: existing boot classes whose SDK jar shape
    # (interface/abstract/enum, interfaces, superclass) differs from our hand
    # framework. The VM merges these structural attributes into the boot class
    # so Class.isInterface()/getModifiers()/instanceof match android.jar.
    shape_only = getattr(emit_overlay, "_shape_only", set())
    emit_overlay._extra_m = dict(miss_m)
    emit_overlay._extra_f = dict(miss_f)
    if os.environ.get("GEN_OVERLAY_DEBUG"):
        import sys as _sys
        print("emit_overlay only=", only, "miss_m keys=", len(miss_m), "boot_c=", len(boot_sets[0]), "existing cand=", len([c for c in miss_m if c in boot_sets[0]]), file=_sys.stderr)
    for cls in (sorted(set(list(miss_m.keys()) + list(miss_f.keys()) + list(shape_only))) if only != 'new' else []):
        if cls not in boot_sets[0]:
            continue
        if only_cls and not cls[1:-1].startswith(only_cls):
            continue
        jc = jar.get(cls[1:-1])
        if jc is None:
            # synthetic class for APK-referenced class not in API-35 jar: only
            # members explicitly referenced by the corpus.
            jc = {"access": aj.ACC_PUBLIC, "super": "java/lang/Object", "interfaces": [], "fields": {}, "methods": []}
        # re-filter: only emit members not already defined in the core boot DEX
        miss_m[cls] = [(n, p) for n, p in miss_m.get(cls, []) if (n + p) not in boot_sets[1]]
        miss_f[cls] = [(n, t) for n, t in miss_f.get(cls, []) if (n + ":" + t) not in boot_sets[2]]
        if cls in shape_only:
            # shape-only: no member additions, but still emit class def
            pass
        is_iface = bool(jc["access"] & aj.ACC_INTERFACE)
        is_enum = bool(jc["access"] & aj.ACC_ENUM)
        existing_fields = {k.split(";.", 1)[1] for k in boot_sets[2] if k.startswith(cls + ".")}
        existing_methods = {k.split(";.", 1)[1] for k in boot_sets[1] if k.startswith(cls + ".")}
        sf = []
        inf = []
        sv = []
        for fname, typ in sorted(set(miss_f.get(cls, []))):
            if (fname + ":" + typ) in existing_fields:
                continue
            acc = 0; cv = None
            for n2, (a, t2, c2) in jc["fields"].items():
                if n2 == fname:
                    acc = a; cv = c2; break
            if gm.is_private(acc) or acc & aj.ACC_SYNTHETIC:
                continue
            if acc & aj.ACC_STATIC:
                sf.append((acc, fname, typ, cv)); sv.append((typ, cv))
            else:
                inf.append((acc, fname, typ))
            existing_fields.add(fname + ":" + typ)
        direct = []
        virtual = []
        for name, proto in sorted(set(miss_m.get(cls, []))):
            if (name + proto) in existing_methods or name == "<clinit>":
                continue
            acc = 0; found = False
            for a, n2, p2 in jc["methods"]:
                if n2 == name and p2 == proto:
                    acc = a; found = True; break
            if not found or gm.is_private(acc) or acc & (aj.ACC_SYNTHETIC | ACC_BRIDGE):
                continue
            params, ret = aj.parse_proto(proto)
            existing_methods.add(name + proto)
            if name == "<init>":
                direct.append((acc, "<init>", "V", params, ("ctor", None, params, [])))
            elif acc & aj.ACC_STATIC:
                direct.append((acc, name, ret, params, code_for(ret)))
            else:
                code = None if (acc & aj.ACC_ABSTRACT) or is_iface or is_enum else code_for(ret)
                virtual.append((acc, name, ret, params, code))
        # extra APK-referenced members the jar doesn't have (newer-SDK methods,
        # Object/Enum-inherited methods): declare them on the existing class too.
        for name2, proto in miss_m.get(cls, []):
            if any(n == name2 and p == proto for a, n, p, c in [(a, n, p, c) for a, n, ret2, p, c in direct] + [(a, n, p, c) for a, n, ret2, p, c in virtual]):
                continue
            if descriptor_has_method(jc, name2, proto):
                continue
            if (name2 + proto) in boot_sets[1]:
                continue
            if any(n == name2 and p == proto for n, p in miss_m.get(cls, [])):
                params, ret = aj.parse_proto(proto)
                virtual.append((aj.ACC_PUBLIC, name2, ret, params, code_for(ret)))
        if not (sf or inf or direct or virtual) and cls not in shape_only:
            continue
        if os.environ.get("GEN_OVERLAY_DEBUG"):
            import sys as _sys
            print("existing overlay", cls, "sf", len(sf), "inf", len(inf), "direct", len(direct), "virtual", len(virtual), file=_sys.stderr)
        # same hierarchy as boot: use jar hierarchy (boot classes mirror it)
        sup = jc.get("super")
        superclass = ("L" + sup + ";") if sup else None
        interfaces = ["L" + i + ";" for i in jc.get("interfaces", [])]
        access = jc["access"] & ~ACC_SYNTHETIC
        if any(c is None for a, n, r, p, c in virtual):
            access |= aj.ACC_ABSTRACT
        b.add_class(cls, access, superclass, interfaces, sf, inf, direct, virtual, sv)

    # Hierarchy-only definitions: boot classes whose android.jar superclass is
    # more specific than the one in our boot DEX. No members are added.
    boot_hier = boot_sets[3] if len(boot_sets) > 3 else {}
    for cls, (bsup, bifaces) in sorted(boot_hier.items()):
        jc = jar.get(cls[1:-1])
        if not jc:
            continue
        js = jc.get("super")
        if not js or js == "java/lang/Object":
            continue
        jd = "L" + js + ";"
        if jd == bsup:
            continue
        # only when the jar super is itself a framework/android class
        if not jd.startswith("Landroid/"):
            continue
        b.add_class(cls, jc["access"] & ~ACC_SYNTHETIC, jd,
                    ["L" + i + ";" for i in jc.get("interfaces", [])],
                    [], [], [], [], [])
    return b.build()


def main():
    args = []
    skip_next = False
    VALUE_OPTS = ("--only-class", "--drop", "--keep", "--list")
    for i, a in enumerate(sys.argv[1:]):
        if skip_next:
            skip_next = False; continue
        if a in VALUE_OPTS:
            skip_next = True; continue
        if a.startswith("--"):
            continue
        args.append(a)
    apks = []
    for a in args:
        apks.extend(sorted(glob.glob(a)) if any(ch in a for ch in "*?[") else [a])
    if not apks:
        apks = sorted(glob.glob("/tmp/realapps/*.apk"))
    jar = aj.load_jar()
    gm.JAR_GLOBAL.clear(); gm.JAR_GLOBAL.update(jar)
    boot_c, boot_m, boot_f = gs.boot_defined(include_overlay=False)
    boot_hier = gs.boot_hierarchy(include_overlay=False)
    boot_sets = (boot_c, boot_m, boot_f, boot_hier)
    files, classes = gm.load_sources()
    gm.build_kt_hierarchy(files, classes, jar)
    all_known = set(boot_c) | set(classes)
    full_mode = ("--corpus" not in sys.argv)
    if full_mode:
        surface = load_surface()
        gen, full_m, full_f = full_surface_gaps(surface, boot_sets, jar, all_known)
        # synth `s` dict for emit_overlay (existing classes path uses extra_m/f)
        s = {"missing_classes": sorted(gen), "missing_methods": [], "missing_fields": []}
        extra_m_override, extra_f_override = full_m, full_f
        extra_classes = set()
        only_cls = None
        only = None
        if "--new-only" in sys.argv:
            only = "new"
        elif "--members-only" in sys.argv:
            only = "members"
        for i, a in enumerate(sys.argv):
            if a == "--only-class" and i + 1 < len(sys.argv):
                only_cls = sys.argv[i + 1]
        if only_cls:
            gen = set(c for c in gen if c[1:-1].startswith(only_cls))
        emit_overlay._extra_classes = extra_classes
        # shape-only entries for existing boot classes
        boot_meta = gs.boot_class_meta(include_overlay=False)
        shape_only = set()
        for d in list(boot_c):
            jc = jar.get(d[1:-1])
            if not jc:
                continue
            bm = boot_meta.get(d)
            if not bm:
                continue
            ja = jc["access"]
            want_iface = bool(ja & aj.ACC_INTERFACE)
            want_abs = bool(ja & aj.ACC_ABSTRACT)
            have_iface = bool(bm["access"] & aj.ACC_INTERFACE)
            have_abs = bool(bm["access"] & aj.ACC_ABSTRACT)
            jif = set("L" + i + ";" for i in jc.get("interfaces", []))
            oif = set(bm.get("interfaces", []))
            js = "L" + jc["super"] + ";" if jc.get("super") else None
            need = (want_iface != have_iface) or (want_abs != have_abs) or bool(jif - oif) or (js and bm.get("super") in (None, "Ljava/lang/Object;") and js != "Ljava/lang/Object;")
            if need:
                shape_only.add(d)
        emit_overlay._shape_only = shape_only
        data = emit_overlay(jar, s, boot_sets, classes, all_known | gen, gen, only=only,
                            only_cls=only_cls, extra_m=extra_m_override, extra_f=extra_f_override)
        os.makedirs(os.path.dirname(OUT_DEX), exist_ok=True)
        open(OUT_DEX, "wb").write(data)
        print("gen_overlay(full): classes=%d bytes=%d -> %s" % (len(gen), len(data), OUT_DEX))
        return 0
    # --corpus mode (legacy APK-driven overlay)
    _orig_bd = gs.boot_defined
    _orig_bh = gs.boot_hierarchy
    gs.boot_defined = lambda: _orig_bd(include_overlay=False)
    gs._BOOT_HIER_CACHE.clear()
    gs.boot_hierarchy = lambda: _orig_bh(include_overlay=False)
    s = gs.summarize_static(apks)
    gs.boot_defined = _orig_bd
    gs.boot_hierarchy = _orig_bh
    gs._BOOT_HIER_CACHE.clear()
    gen = set()
    extra_classes = set()
    for c in s["missing_classes"]:
        if c[1:-1] not in jar:
            extra_classes.add(c)
            continue
        if jar[c[1:-1]]["access"] & (aj.ACC_PRIVATE | aj.ACC_SYNTHETIC):
            continue
        gen.add(c)
    seeds = set(gen)
    for m in s["missing_methods"]:
        cls, rest = m.split(";.", 1)
        name2 = rest.split("(")[0]
        for t in re.findall(r"L[^;]+;", rest[len(name2):]):
            seeds.add(t)
    for f in s["missing_fields"]:
        cls, rest = f.split(";.", 1)
        typ = rest.split(":", 1)[1]
        if typ.startswith(("L", "[")):
            seeds.add(gm.unwrap(typ))
    for t in list(seeds):
        t = gm.unwrap(t)
        if t.startswith("Landroid/") and t[1:-1] in jar and t not in boot_c and t not in classes:
            if not (jar[t[1:-1]]["access"] & (aj.ACC_PRIVATE | aj.ACC_SYNTHETIC)):
                gen.add(t)
    rounds = 0
    while True:
        rounds += 1
        added = set()
        for d in list(gen):
            if "$" in d[1:-1]:
                outer = "L" + d[1:-1].rsplit("$", 1)[0] + ";"
                if outer[1:-1] in jar and outer not in boot_c and outer not in classes and outer not in gen:
                    added.add(outer)
            jc = jar.get(d[1:-1])
            if not jc:
                continue
            refs = set()
            if jc.get("super"):
                refs.add("L" + jc["super"] + ";")
            for i in jc.get("interfaces", []):
                refs.add("L" + i + ";")
            for a, p in gm.public_ctors(jc):
                for t in aj.parse_proto(p)[0]:
                    refs.add(gm.unwrap(t))
            for acc, n2, p2 in gm.jar_public_methods(jc):
                params, ret = aj.parse_proto(p2)
                for t in params + [ret]:
                    refs.add(gm.unwrap(t))
            for acc, fname, typ, cv in gm.jar_public_fields(jc):
                refs.add(gm.unwrap(typ))
            for t in refs:
                if t.startswith("Landroid/") and t[1:-1] in jar and t not in boot_c and t not in classes and t not in gen:
                    if not (jar[t[1:-1]]["access"] & (aj.ACC_PRIVATE | aj.ACC_SYNTHETIC)):
                        added.add(t)
        if not added:
            break
        gen |= added
        if rounds > 60:
            raise SystemExit("closure did not converge")
    only_cls = None
    for i, a in enumerate(sys.argv):
        if a == "--only-class" and i + 1 < len(sys.argv):
            only_cls = sys.argv[i + 1]
    only = None
    if "--plain" in sys.argv:
        gen = set(c for c in gen if c in s["missing_classes"])
    if "--closure-only" in sys.argv:
        gen = set(c for c in gen if c not in s["missing_classes"])
    drop = None
    for i, a in enumerate(sys.argv):
        if a == "--drop" and i + 1 < len(sys.argv):
            drop = set(sys.argv[i+1].split(","))
    if drop:
        gen = set(c for c in gen if c[1:-1] not in drop)
    keep = None
    for i, a in enumerate(sys.argv):
        if a == "--keep" and i + 1 < len(sys.argv):
            keep = set(sys.argv[i+1].split(","))
    if keep:
        gen = set(c for c in gen if c[1:-1] in keep)
    only_cls = None
    for i, a in enumerate(sys.argv):
        if a == "--only-class" and i + 1 < len(sys.argv):
            only_cls = sys.argv[i + 1]
    if "--new-only" in sys.argv:
        only = "new"
    elif "--members-only" in sys.argv:
        only = "members"
    if only_cls:
        gen = set(c for c in gen if c[1:-1].startswith(only_cls))
    if "--list" in sys.argv:
        i = sys.argv.index("--list")
        want = set(sys.argv[i+1].split(","))
        gen = set(c for c in gen if c[1:-1] in want)
    emit_overlay._extra_classes = extra_classes
    # Pre-compute the extra APK-referenced members per class (new and existing
    # classes) so both emission loops can add them.
    extra_m, extra_f = compute_extra_members(jar, s, boot_sets, gen | extra_classes)
    data = emit_overlay(jar, s, boot_sets, classes, all_known | gen, gen, only=only,
                        only_cls=only_cls, extra_m=extra_m, extra_f=extra_f)
    os.makedirs(os.path.dirname(OUT_DEX), exist_ok=True)
    open(OUT_DEX, "wb").write(data)
    print("gen_overlay: classes=%d bytes=%d -> %s" % (len(gen), len(data), OUT_DEX))
    return 0


if __name__ == "__main__":
    sys.exit(main())
