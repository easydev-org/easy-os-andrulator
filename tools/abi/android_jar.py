#!/usr/bin/env python3
"""Pure-Python reader for the Android SDK android.jar (class file signatures).

`api-versions.xml` only has names + since levels; generating Kotlin/Rust
declarations needs real JVM descriptors (method/field signatures), access flags
(class vs interface vs enum, abstract/final/static) and ConstantValue attributes.
This module parses `android.jar` class files without external tools.
"""
import io
import os
import struct
import zipfile

ACC_PUBLIC = 0x0001
ACC_PRIVATE = 0x0002
ACC_PROTECTED = 0x0004
ACC_STATIC = 0x0008
ACC_FINAL = 0x0010
ACC_BRIDGE = 0x0040
ACC_VARARGS = 0x0080
ACC_NATIVE = 0x0100
ACC_INTERFACE = 0x0200
ACC_ABSTRACT = 0x0400
ACC_SYNTHETIC = 0x1000
ACC_ANNOTATION = 0x2000
ACC_ENUM = 0x4000


def parse_classfile(b):
    p = 8
    cp_n = struct.unpack_from(">H", b, p)[0]
    p += 2
    cp = [None] * cp_n
    i = 1
    while i < cp_n:
        tag = b[p]
        p += 1
        if tag == 1:
            l = struct.unpack_from(">H", b, p)[0]
            p += 2
            cp[i] = b[p:p + l].decode("utf-8", "replace")
            p += l
        elif tag in (7, 8, 16, 19, 20):
            idx = struct.unpack_from(">H", b, p)[0]
            p += 2
            if tag == 7:
                cp[i] = ("class", idx)
        elif tag == 15:
            p += 3
        elif tag == 3:
            cp[i] = struct.unpack_from(">i", b, p)[0]; p += 4
        elif tag == 4:
            cp[i] = struct.unpack_from(">f", b, p)[0]; p += 4
        elif tag == 5:
            cp[i] = struct.unpack_from(">q", b, p)[0]; p += 8
            i += 1
        elif tag == 6:
            cp[i] = struct.unpack_from(">d", b, p)[0]; p += 8
            i += 1
        elif tag in (9, 10, 11, 12, 17, 18):
            p += 4
        else:
            raise ValueError("bad cp tag %d" % tag)
        i += 1

    def utf(idx):
        v = cp[idx]
        return v if isinstance(v, str) else ""

    def const(idx):
        v = cp[idx]
        if isinstance(v, str):
            return v
        if isinstance(v, tuple):
            return ("class", utf(v[1]))
        return v

    acc, this_i, sup_i = struct.unpack_from(">HHH", b, p)
    p += 6
    this_name = utf(struct.unpack_from(">H", b, cp[this_i][1])[0]) if False else cp[this_i][1]
    this_name = utf(this_name)
    sup_name = utf(cp[sup_i][1]) if sup_i else None
    ni = struct.unpack_from(">H", b, p)[0]
    p += 2
    ifaces = []
    for _ in range(ni):
        ci = struct.unpack_from(">H", b, p)[0]
        p += 2
        ifaces.append(utf(cp[ci][1]))

    def read_attrs(p):
        na = struct.unpack_from(">H", b, p)[0]
        p += 2
        attrs = []
        for _ in range(na):
            an_i, al = struct.unpack_from(">HI", b, p)
            p += 6
            attrs.append((utf(an_i), b[p:p + al]))
            p += al
        return attrs, p

    nf = struct.unpack_from(">H", b, p)[0]
    p += 2
    fields = {}
    for _ in range(nf):
        a, n_i, d_i = struct.unpack_from(">HHH", b, p)
        p += 6
        attrs, p = read_attrs(p)
        cv = None
        for an, data in attrs:
            if an == "ConstantValue":
                ci = struct.unpack_from(">H", data, 0)[0]
                cv = const(ci)
        fields[utf(n_i)] = (a, utf(d_i), cv)

    nm = struct.unpack_from(">H", b, p)[0]
    p += 2
    methods = []
    for _ in range(nm):
        a, n_i, d_i = struct.unpack_from(">HHH", b, p)
        p += 6
        _attrs, p = read_attrs(p)
        methods.append((a, utf(n_i), utf(d_i)))
    return {
        "access": acc,
        "name": this_name,
        "super": sup_name,
        "interfaces": ifaces,
        "fields": fields,
        "methods": methods,
    }


def load_jar(path=None):
    """Load class signatures from an android.jar path or platform.zip.

    With no explicit path, honor ANDROID_JAR / ANDROID_PLATFORM_ZIP from the
    environment before falling back to the historical /opt/android-tools path.
    """
    if path is None:
        path = (os.environ.get("ANDROID_JAR")
                or os.environ.get("ANDROID_PLATFORM_ZIP")
                or "/opt/android-tools/platform.zip")
    if path.endswith(".zip"):
        z = zipfile.ZipFile(path)
        data = z.read("android-35/android.jar")
        zf = zipfile.ZipFile(io.BytesIO(data))
    else:
        zf = zipfile.ZipFile(path)
    out = {}
    for n in zf.namelist():
        if n.endswith(".class"):
            out[n[:-6]] = parse_classfile(zf.read(n))
    return out


def parse_proto(desc):
    """'(ILjava/lang/String;)V' -> (['I', 'Ljava/lang/String;'], 'V')."""
    assert desc[0] == "(", desc
    params = []
    i = 1
    while desc[i] != ")":
        c = desc[i]
        if c == "L":
            j = desc.index(";", i)
            params.append(desc[i:j + 1])
            i = j + 1
        elif c == "[":
            j = i
            while desc[j] == "[":
                j += 1
            if desc[j] == "L":
                k = desc.index(";", j)
                params.append(desc[i:k + 1])
                i = k + 1
            else:
                params.append(desc[i:j + 1])
                i = j + 1
        else:
            params.append(c)
            i += 1
    return params, desc[i + 1:]


if __name__ == "__main__":
    jar = load_jar()
    print("classes", len(jar))
    for n in ("android/view/View", "android/widget/TextView", "android/text/TextWatcher"):
        c = jar[n]
        print(n, hex(c["access"]), c["super"], c["interfaces"][:3], len(c["fields"]), len(c["methods"]))
