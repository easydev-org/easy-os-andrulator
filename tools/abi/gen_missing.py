#!/usr/bin/env python3
"""S1.4: generate missing `android.*` API surface from the SDK android.jar.

Reads the static gap list (gap_scan.py summarize_static over a corpus) and the
real android.jar class-file signatures (tools/abi/android_jar.py), then:

  * generates tests/phase0/framework/gen/gen_abi_*.kt for missing top-level
    classes (and the transitive closure of android types referenced from the
    generated signatures, so the framework always compiles);
  * inserts missing members / nested classes into existing hand-written and
    gen_*.kt framework classes, directly inside the parsed class body;
  * excludes classes defined by the APKs themselves and impossible/private
    signatures;
  * never changes an existing Kotlin method signature (conflicting return
    types are fixed by the hand-maintained sources first).

Usage:
  python3 tools/abi/gen_missing.py [/tmp/realapps/*.apk ...]
  python3 tools/abi/gen_missing.py --check      # list gaps that would be generated
"""
import collections
import glob
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import android_jar as aj
import gap_scan as gs

FW_DIR = os.path.join(ROOT, "tests", "phase0", "framework")
GEN_DIR = os.path.join(FW_DIR, "gen")
GEN_PREFIX = "gen_abi_"

ACC_PRIVATE = aj.ACC_PRIVATE
ACC_FINAL = aj.ACC_FINAL
ACC_SYNTHETIC = aj.ACC_SYNTHETIC
ACC_BRIDGE = aj.ACC_BRIDGE
ACC_INTERFACE = aj.ACC_INTERFACE
ACC_ABSTRACT = aj.ACC_ABSTRACT
ACC_ENUM = aj.ACC_ENUM
ACC_STATIC = aj.ACC_STATIC

PRIM_KT = {"V": "Unit", "Z": "Boolean", "B": "Byte", "C": "Char", "S": "Short",
           "I": "Int", "J": "Long", "F": "Float", "D": "Double"}
ARR_KT = {"Z": "BooleanArray", "B": "ByteArray", "C": "CharArray", "S": "ShortArray",
          "I": "IntArray", "J": "LongArray", "F": "FloatArray", "D": "DoubleArray"}
KEYWORDS = {"in", "is", "as", "fun", "val", "var", "when", "typealias", "class",
            "package", "return", "null", "true", "false", "this", "object",
            "interface", "super", "typeof", "try", "throw", "for", "while", "do",
            "if", "else", "break", "continue", "import", "where", "by", "catch",
            "constructor", "delegate", "dynamic", "field", "file", "finally",
            "get", "set", "init", "out", "receiver", "param", "property", "setparam",
            "override"}


def ident(name):
    return "`%s`" % name if name in KEYWORDS else name


def desc_to_kt(desc):
    """Kotlin type text for a JVM descriptor (nullable for references/arrays)."""
    if desc in PRIM_KT:
        return PRIM_KT[desc]
    if desc.startswith("["):
        inner = desc[1:]
        if inner in PRIM_KT:
            return ARR_KT[inner] + "?"
        if inner.startswith("["):
            return "Array<%s>?" % desc_to_kt(inner).rstrip("?")
        return "Array<%s?>?" % desc_to_kt(inner).rstrip("?")
    if desc.startswith("L") and desc.endswith(";"):
        n = desc[1:-1]
        special = {
            "java/lang/String": "String?", "java/lang/Object": "Any?",
            "java/lang/CharSequence": "CharSequence?", "java/lang/Class": "Class<*>?",
            "java/lang/Number": "Number?", "java/lang/Runnable": "Runnable?",
            "java/lang/Throwable": "Throwable?", "java/lang/Exception": "Exception?",
            "java/lang/RuntimeException": "RuntimeException?", "java/lang/Error": "Error?",
            "java/lang/Comparable": "Comparable<Any?>?", "java/lang/Iterable": "Iterable<Any?>?",
            "java/lang/Enum": "Enum<*>?", "java/lang/Cloneable": "Cloneable?",
            "java/io/Serializable": "java.io.Serializable?", "java/io/File": "java.io.File?",
            "java/lang/Integer": "Int?", "java/lang/Long": "Long?",
            "java/lang/Boolean": "Boolean?", "java/lang/Float": "Float?",
            "java/lang/Double": "Double?", "java/lang/Short": "Short?",
            "java/lang/Byte": "Byte?", "java/lang/Character": "Char?",
            "java/lang/CharSequence[]": "Array<CharSequence?>?",
            "java/util/List": "MutableList<Any?>?", "java/util/ArrayList": "MutableList<Any?>?",
            "java/util/LinkedList": "MutableList<Any?>?", "java/util/AbstractList": "MutableList<Any?>?",
            "java/util/Set": "MutableSet<Any?>?", "java/util/HashSet": "MutableSet<Any?>?",
            "java/util/LinkedHashSet": "MutableSet<Any?>?", "java/util/TreeSet": "MutableSet<Any?>?",
            "java/util/Collection": "MutableCollection<Any?>?",
            "java/util/AbstractCollection": "MutableCollection<Any?>?",
            "java/util/Map": "MutableMap<Any?, Any?>?", "java/util/HashMap": "MutableMap<Any?, Any?>?",
            "java/util/LinkedHashMap": "MutableMap<Any?, Any?>?", "java/util/TreeMap": "MutableMap<Any?, Any?>?",
            "java/util/Map$Entry": "MutableMap.MutableEntry<Any?, Any?>?",
            "java/util/Iterator": "MutableIterator<Any?>?", "java/util/ListIterator": "MutableListIterator<Any?>?",
            "java/util/Comparator": "Comparator<Any?>?", "java/util/Enumeration": "java.util.Enumeration<Any?>?",
            "java/util/function/DoubleUnaryOperator": "java.util.function.DoubleUnaryOperator?",
            "java/util/function/Function": "java.util.function.Function<Any?, Any?>?",
            "java/util/function/Consumer": "java.util.function.Consumer<Any?>?",
            "java/util/function/Supplier": "java.util.function.Supplier<Any?>?",
            "java/util/function/Predicate": "java.util.function.Predicate<Any?>?",
        }
        if n in special:
            return special[n]
        if n.startswith("java/lang/ref/"):
            return "java.lang.ref.%s<Any?>?" % n.split("/")[-1]
        if n.startswith("java/util/concurrent/atomic/"):
            simple = n.split("/")[-1]
            if simple in ("AtomicInteger", "AtomicLong", "AtomicBoolean", "AtomicReference"):
                return "java.util.concurrent.atomic.%s%s?" % (simple, "<Any?>" if simple == "AtomicReference" else "")
        if n.startswith("java/"):
            return "Any?"
        parts = n.split("/")
        parts[-1] = parts[-1].replace("$", ".")
        return ".".join(parts) + "?"
    return "Any?"


def descriptor_default(desc, idx=2):
    if desc == "V":
        return "Unit"
    if desc == "Z":
        return "false"
    if desc == "B":
        return "0.toByte()"
    if desc == "C":
        return "'\\u0000'"
    if desc == "S":
        return "0.toShort()"
    if desc == "I":
        return "0"
    if desc == "J":
        return "0L"
    if desc == "F":
        return "0f"
    if desc == "D":
        return "0.0"
    if desc == "Ljava/lang/String;":
        return '""'
    if desc == "Ljava/lang/CharSequence;":
        return '""'
    kt = desc_to_kt(desc).rstrip("?")
    return 'Stub.make("%s", %d) as %s?' % (desc.replace("$", "\\$"), idx, kt)


def param_names(types):
    counts = collections.Counter()
    out = []
    for t in types:
        base = re.sub(r"[^a-z0-9]", "", t.split(".")[-1].split("<")[0].lower()) or "p"
        base = base[:14]
        if base in KEYWORDS:
            base += "P"
        counts[base] += 1
        n = base + str(counts[base]) if counts[base] > 1 else base
        out.append(ident(n))
    return out


def render_params(jparams):
    types = [desc_to_kt(p) for p in jparams]
    names = param_names(types)
    return ", ".join("%s: %s" % (names[i], types[i]) for i in range(len(types)))


# ---------------------------------------------------------------------------
# Kotlin source scanning
# ---------------------------------------------------------------------------
class_decl_re = re.compile(r'\b(?:(?:public|private|internal|protected|open|abstract|sealed|data|inner|enum|annotation|value|inline|expect|actual)\s+)*(class|interface|object)\s+([A-Za-z_][A-Za-z0-9_]*)')
comp_re = re.compile(r'\bcompanion\s+object(?:\s+([A-Za-z_][A-Za-z0-9_]*))?\s*\{')


def strip_code(src):
    out = []
    i = 0
    n = len(src)
    while i < n:
        c = src[i]
        if c == '/' and i + 1 < n and src[i + 1] == '/':
            j = src.find('\n', i)
            if j < 0: j = n
            out.append(' ' * (j - i)); i = j
        elif c == '/' and i + 1 < n and src[i + 1] == '*':
            j = src.find('*/', i + 2)
            j = n if j < 0 else j + 2
            out.append(''.join(ch if ch == '\n' else ' ' for ch in src[i:j])); i = j
        elif c == '"':
            if src[i:i + 3] == '"""':
                j = src.find('"""', i + 3)
                j = n if j < 0 else j + 3
            else:
                j = i + 1
                while j < n and src[j] != '"':
                    if src[j] == '\\': j += 1
                    j += 1
                j = min(n, j + 1)
            out.append(''.join(ch if ch == '\n' else ' ' for ch in src[i:j])); i = j
        elif c == "'":
            j = i + 1
            while j < n and src[j] != "'":
                if src[j] == '\\': j += 1
                j += 1
            j = min(n, j + 1)
            out.append(' ' * (j - i)); i = j
        else:
            out.append(c); i += 1
    return ''.join(out)


def find_matching(clean, pos):
    depth = 0
    i = pos
    n = len(clean)
    while i < n:
        c = clean[i]
        if c == '{': depth += 1
        elif c == '}':
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return -1


class KtClass:
    def __init__(self, desc, kind, name, file, start, body_start, body_end, parent, companion):
        self.desc = desc
        self.kind = kind
        self.name = name
        self.file = file
        self.start = start
        self.body_start = body_start
        self.body_end = body_end
        self.parent = parent
        self.companion = companion


class KtFile:
    def __init__(self, path):
        self.path = path
        self.src = open(path, errors="replace").read()
        self.clean = strip_code(self.src)
        m = re.search(r'^\s*package\s+([\w.]+)', self.clean, re.M)
        self.pkg = m.group(1).replace('.', '/') if m else ""
        self.classes = {}
        self.parse()

    def parse(self):
        events = []
        for m in class_decl_re.finditer(self.clean):
            events.append((m.start(), m.end(), m.group(1), m.group(2)))
        for start, end, kind, name in events:
            brace = self.clean.find('{', end)
            if brace < 0: continue
            if len(self.clean[end:brace]) > 600: continue
            close = find_matching(self.clean, brace)
            if close < 0: continue
            parent = None
            for d, i in self.classes.items():
                if i.body_start < start < i.body_end:
                    if parent is None or (i.body_end - i.body_start) < (self.classes[parent].body_end - self.classes[parent].body_start):
                        parent = d
            if parent:
                outer = parent[1:-1].split('/')[-1]
                dirp = parent[1:-1].rsplit('/', 1)[0]
                desc = "L" + dirp + "/" + outer + "$" + name + ";"
            else:
                desc = "L" + (self.pkg + "/" if self.pkg else "") + name + ";"
            self.classes[desc] = KtClass(desc, kind, name, self, start, brace, close, parent, None)
        for d, info in list(self.classes.items()):
            best = None
            for m in comp_re.finditer(self.clean, info.body_start, info.body_end):
                owner = None
                for d2, i2 in self.classes.items():
                    if i2.body_start < m.start() < i2.body_end:
                        if owner is None or (i2.body_end - i2.body_start) < (self.classes[owner].body_end - self.classes[owner].body_start):
                            owner = d2
                if owner == d:
                    brace2 = self.clean.find('{', m.start())
                    close2 = find_matching(self.clean, brace2)
                    if close2 > 0:
                        best = (brace2, close2)
                        break
            info.companion = best


def load_sources():
    files = []
    for d in (FW_DIR, GEN_DIR):
        for fn in sorted(os.listdir(d)):
            if fn.endswith(".kt"):
                files.append(KtFile(os.path.join(d, fn)))
    classes = {}
    for f in files:
        classes.update(f.classes)
    return files, classes


# ---------------------------------------------------------------------------
# Planning
# ---------------------------------------------------------------------------
def is_private(x):
    return bool(x & ACC_PRIVATE)


def public_ctors(jc):
    return [(a, p) for a, n, p in jc["methods"] if n == "<init>" and not is_private(a) and not (a & ACC_SYNTHETIC)]


def jar_public_methods(jc, is_iface=False):
    out = []
    for acc, name, proto in jc["methods"]:
        if is_private(acc) or acc & ACC_BRIDGE or acc & ACC_SYNTHETIC:
            continue
        if name in ("<init>", "<clinit>"):
            continue
        out.append((acc, name, proto))
    return out


def jar_public_fields(jc, is_iface=False):
    out = []
    for name, (acc, typ, cv) in jc["fields"].items():
        if is_private(acc) or acc & ACC_SYNTHETIC:
            continue
        out.append((acc, name, typ, cv))
    return out


def unwrap(t):
    while t.startswith("["):
        t = t[1:]
    return t


def available(t, boot, all_known, jar):
    t = unwrap(t)
    if not t.startswith("L"):
        return True
    n = t[1:-1]
    if n.startswith(("java/", "javax/", "kotlin/", "org/xmlpull/")):
        return True
    if t in all_known:
        return True
    return n in jar and n.startswith("android/")


def check_method(t, proto, boot, all_known, jar):
    params, ret = aj.parse_proto(proto)
    for p in params + [ret]:
        if not available(p, boot, all_known, jar):
            return False
    return True


def compute_plan(jar, s, bc, bm, bf, classes):
    miss_c = set(s["missing_classes"])
    miss_m_by = collections.defaultdict(list)
    for m in s["missing_methods"]:
        cls, rest = m.split(";.", 1)
        name = rest.split("(")[0]
        miss_m_by[cls].append((name, rest[len(name):]))
    miss_f_by = collections.defaultdict(list)
    for f in s["missing_fields"]:
        cls, rest = f.split(";.", 1)
        name, typ = rest.split(":", 1)
        miss_f_by[cls].append((name, typ))

    # new classes to generate: every missing android class present in jar, and
    # the transitive closure of android types referenced from signatures.
    gen = set()
    for c in miss_c:
        if c in classes:
            continue
        if c[1:-1] not in jar:
            continue
        if jar[c[1:-1]]["access"] & (ACC_PRIVATE | ACC_SYNTHETIC):
            continue
        gen.add(c)
    seeds = set(gen)
    for mlist in miss_m_by.values():
        for name, proto in mlist:
            params, ret = aj.parse_proto(proto)
            for t in params + [ret]:
                seeds.add(unwrap(t))
    for flist in miss_f_by.values():
        for name, typ in flist:
            seeds.add(unwrap(typ))
    for t in list(seeds):
        if t.startswith("Landroid/") and t[1:-1] in jar and t not in bc and t not in classes:
            if not (jar[t[1:-1]]["access"] & (ACC_PRIVATE | ACC_SYNTHETIC)):
                gen.add(t)

    while True:
        added = set()
        for d in list(gen):
            jc = jar.get(d[1:-1])
            if not jc:
                continue
            refs = set()
            if jc.get("super"):
                refs.add("L" + jc["super"] + ";")
            for i in jc.get("interfaces", []):
                refs.add("L" + i + ";")
            for acc, name, proto in jar_public_methods(jc):
                params, ret = aj.parse_proto(proto)
                for t in params + [ret]:
                    refs.add(unwrap(t))
            for acc, name, typ, cv in jar_public_fields(jc):
                refs.add(unwrap(typ))
            for t in refs:
                if t.startswith("Landroid/") and t[1:-1] in jar and t not in bc and t not in classes and t not in gen:
                    if not (jar[t[1:-1]]["access"] & (ACC_PRIVATE | ACC_SYNTHETIC)):
                        added.add(t)
        if not added:
            break
        gen |= added

    all_known = set(bc) | gen | set(classes)
    return gen, all_known, miss_m_by, miss_f_by


# ---------------------------------------------------------------------------
# Rendering new classes
# ---------------------------------------------------------------------------
def kt_simple(desc):
    n = desc[1:-1]
    return n.rsplit("/", 1)[-1].split("$")[-1]


def kt_fq(desc):
    n = desc[1:-1]
    parts = n.split("/")
    last = parts[-1].replace("$", ".")
    if len(parts) == 1:
        return last
    return ".".join(parts[:-1]) + "." + last


def super_ref(desc):
    return desc_to_kt(desc).rstrip("?")


def ctor_super_call(jc, proto, jar, known, depth=0):
    """Return `permission args` string after `super(...)` for a new class."""
    sup = jc.get("super")
    if not sup or sup == "java/lang/Object":
        return ""
    sup_desc = "L" + sup + ";"
    params, _ = aj.parse_proto(proto)
    names = param_names([desc_to_kt(p) for p in params])
    sn = sup
    if sn.startswith("java/"):
        if params and params[0] == "Ljava/lang/String;":
            return "super(%s)" % names[0]
        if params and params[0] == "Ljava/lang/Throwable;":
            return "super(%s)" % names[0]
        return "super()"
    sjc = jar.get(sn)
    if sdesc_in_known(sup_desc, known) and sdesc_in_known(sup_desc, set(known)):
        pass
    if sdesc_is_kt(sup_desc, known):
        # our Kotlin superclass: inspect its source-declared constructor arity
        # by convention: android superclasses in the framework generally have
        # (Context, AttributeSet...) or () constructors.  Use matching first
        # param if it is Context/AttributeSet and the superclass accepts it.
        kt_ctors = known[sup_desc]
        cur = params
        if "()" in kt_ctors or not kt_ctors:
            return "super()"
        # try match arity/prefix
        for c in kt_ctors:
            if len(c) == len(cur) and all(a == b for a, b in zip(c, cur)):
                return "super(%s)" % ", ".join(names)
            if len(c) == len(cur):
                return "super(%s)" % ", ".join(
                    names[i] if desc_to_kt(cur[i]) == desc_to_kt(c[i]) else default_super_arg(cur[i])
                    for i in range(len(cur)))
        if params and params[0] == "Landroid/content/Context;":
            return "super(%s)" % names[0] if kt_ctors else "super()"
        first = kt_ctors[0]
        return "super(%s)" % ", ".join(default_super_arg(c) for c in first)
    if not sjc:
        return "super()"
    ctors = public_ctors(sjc)
    if not ctors:
        return "super()"
    if any(p == "()V" for a, p in ctors):
        return "super()"
    if any(p == proto for a, p in ctors):
        return "super(%s)" % ", ".join(names)
    a, p = ctors[0]
    sparams, _ = aj.parse_proto(p)
    return "super(%s)" % ", ".join(default_super_arg(x) for x in sparams)


def default_super_arg(desc):
    if desc == "Ljava/lang/String;":
        return '""'
    if desc == "I":
        return "0"
    if desc == "J":
        return "0L"
    if desc == "Z":
        return "false"
    if desc == "F":
        return "0f"
    if desc == "D":
        return "0.0"
    if desc == "Landroid/content/Context;":
        return "null"
    if desc == "Landroid/content/res/Resources;":
        return "null"
    if desc == "Landroid/util/AttributeSet;":
        return "null"
    return "null"


def sdesc_is_kt(desc, known):
    return False


def sdesc_in_known(desc, known):
    return False


def render_new_class(desc, jar, all_known, gen, boot, indent=""):
    jc = jar[desc[1:-1]]
    name = kt_simple(desc)
    is_iface = bool(jc["access"] & ACC_INTERFACE)
    is_enum = bool(jc["access"] & ACC_ENUM)
    is_abstract = bool(jc["access"] & ACC_ABSTRACT)
    sup = jc.get("super")
    ifaces = ["L" + i + ";" for i in jc.get("interfaces", [])]

    def ref_ok(d):
        return d in all_known or d in boot or d in gen

    ext = []
    if is_enum:
        # Kotlin enum implicitly extends Enum; superclass java.lang.Enum -> none
        for i in ifaces:
            if ref_ok(i):
                ext.append(super_ref(i))
    elif is_iface:
        for i in ifaces:
            if ref_ok(i) and i != "Ljava/lang/Object;":
                ext.append(super_ref(i))
    else:
        if sup and sup != "java/lang/Object" and ref_ok("L" + sup + ";"):
            ext.append(super_ref("L" + sup + ";"))
        for i in ifaces:
            if ref_ok(i):
                ext.append(super_ref(i))
    ext_s = (" : " + ", ".join(ext)) if ext else ""

    body = []
    ind = indent + "    "
    inner_ind = ind + "    "

    if is_enum:
        consts = [fn for fn, (acc, typ, cv) in jc["fields"].items()
                  if (acc & ACC_STATIC) and (acc & 0x4000) and typ == desc[1:-1]]
        if not consts:
            consts = [fn for fn, (acc, typ, cv) in jc["fields"].items()
                      if (acc & ACC_STATIC) and (acc & 0x4000)]
        if not consts:
            consts = ["A"]
        body.append(ind + "enum class %s%s {" % (name, ext_s))
        body.append(inner_ind + ", ".join(ident(c) for c in consts) + ";")
        members = render_members(desc, jc, jar, all_known, gen, boot, inner_ind, is_iface, is_enum)
        body.extend(members)
        body.append(ind + "}")
        return body

    hdr_kw = "interface" if is_iface else ("open class" if not is_abstract else "abstract class")
    hdr = ind + "%s %s%s" % (hdr_kw, name, ext_s)
    body.append(hdr + (" {" if not is_iface else " {"))

    if not is_iface:
        ctors = public_ctors(jc)
        if not ctors:
            # implicit no-arg constructor: if superclass requires args, add it
            sc = ctor_super_call(jc, "()V", jar, {})
            if sc:
                body.append(ind + "    constructor() : %s" % sc)
        else:
            seen = set()
            for acc, proto in ctors:
                params, _ = aj.parse_proto(proto)
                if proto in seen:
                    continue
                seen.add(proto)
                sc = ctor_super_call(jc, proto, jar, {})
                plist = render_params(params)
                if sc:
                    body.append(ind + "    constructor(%s) : %s" % (plist, sc))
                else:
                    body.append(ind + "    constructor(%s)" % plist)
    members = render_members(desc, jc, jar, all_known, gen, boot, ind + "    ", is_iface, is_enum)
    body.extend(members)
    body.append(ind + "}")
    return body


def render_members(desc, jc, jar, all_known, gen, boot, ind, is_iface, is_enum):
    lines = []
    fields = jar_public_fields(jc, is_iface)
    static_fields = []
    inst_fields = []
    for acc, name, typ, cv in fields:
        if is_enum and typ == desc[1:-1] and (acc & ACC_STATIC):
            continue  # enum constants already in enum header
        if name in ("$VALUES", "Companion", "INSTANCE", "$ENTRIES", "CREATOR") or name.startswith("$"):
            continue
        if acc & ACC_STATIC:
            static_fields.append((acc, name, typ, cv))
        else:
            inst_fields.append((acc, name, typ, cv))

    for acc, name, typ, cv in inst_fields:
        kt = desc_to_kt(typ)
        keyword = "val" if acc & ACC_FINAL else "var"
        init = field_default(desc, typ, cv)
        ns = ident(name)
        if is_iface:
            # interfaces have no instance fields; use a property with getter
            lines.append("%sval %s: %s get() = %s" % (ind, ns, kt.rstrip("?"), init))
        else:
            lines.append("%s@JvmField %s %s: %s = %s" % (ind, keyword, ns, kt, init))

    static_methods = []
    inst_methods = []
    for acc, name, proto in jar_public_methods(jc, is_iface):
        if is_enum and name in ("values", "valueOf", "getEntries"):
            continue
        if not check_method(desc, proto, boot, all_known, jar):
            continue
        if name.startswith("access$"):
            continue
        if acc & ACC_STATIC:
            static_methods.append((acc, name, proto))
        else:
            inst_methods.append((acc, name, proto))

    for acc, name, proto in inst_methods:
        params, ret = aj.parse_proto(proto)
        plist = render_params(params)
        rk = desc_to_kt(ret)
        nm = ident(name)
        if is_iface:
            if ret == "V":
                lines.append("%sfun %s(%s) { }" % (ind, nm, plist))
            else:
                lines.append("%sfun %s(%s): %s = %s" % (ind, nm, plist, rk, descriptor_default(ret, 2)))
        else:
            if ret == "V":
                lines.append("%sopen fun %s(%s) { }" % (ind, nm, plist))
            else:
                # Interface method implementations need `open` too; classes are open
                lines.append("%sopen fun %s(%s): %s = %s" % (ind, nm, plist, rk, descriptor_default(ret, 2)))

    if static_fields or static_methods:
        lines.append("%scompanion object {" % ind)
        cind = ind + "    "
        for acc, name, typ, cv in static_fields:
            kt = desc_to_kt(typ)
            ns = ident(name)
            init = field_default(desc, typ, cv)
            if cv is not None:
                if isinstance(cv, str) and not typ.startswith("Ljava/lang/String;"):
                    init = field_default(desc, typ, cv)
                elif typ == "Ljava/lang/String;":
                    init = '"%s"' % cv.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
                else:
                    init = field_default(desc, typ, cv)
            if acc & ACC_FINAL and not typ.startswith("["):
                if cv is not None and typ in ("I", "J", "F", "D", "Z", "B", "S", "C", "Ljava/lang/String;"):
                    lines.append("%sconst val %s: %s = %s" % (cind, ns, kt, init))
                else:
                    lines.append("%s@JvmField val %s: %s = %s" % (cind, ns, kt, init))
            else:
                lines.append("%s@JvmField var %s: %s = %s" % (cind, ns, kt, init))
        for acc, name, proto in static_methods:
            params, ret = aj.parse_proto(proto)
            plist = render_params(params)
            rk = desc_to_kt(ret)
            nm = ident(name)
            if ret == "V":
                lines.append("%s@JvmStatic fun %s(%s) { }" % (cind, nm, plist))
            else:
                lines.append("%s@JvmStatic fun %s(%s): %s = %s" % (cind, nm, plist, rk, descriptor_default(ret, 3)))
        lines.append("%s}" % ind)
    return lines


def field_default(desc, typ, cv):
    if cv is not None:
        if typ == "Ljava/lang/String;":
            return '"%s"' % str(cv).replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
        if typ == "I":
            return str(int(cv))
        if typ == "J":
            return str(int(cv)) + "L"
        if typ == "F":
            return repr(float(cv)) + "f"
        if typ == "D":
            return repr(float(cv))
        if typ == "Z":
            return "true" if cv else "false"
        if typ == "B":
            return str(int(cv)) + ".toByte()"
        if typ == "S":
            return str(int(cv)) + ".toShort()"
        if typ == "C":
            return str(int(cv))
    return descriptor_default(typ, 2)


# ---------------------------------------------------------------------------
# Inserting members into existing classes
# ---------------------------------------------------------------------------
def method_exists_in_source(src_clean, body_start, body_end, name, nparams):
    # Scan the class body for a method with the same name and JVM parameter
    # count by parsing its parameter list (approximate by splitting commas at
    # top level).
    body = src_clean[body_start:body_end]
    pat = re.compile(r'\bfun\s+(?:<[^>]*>\s*)?' + re.escape(name) + r'\s*\(')
    for m in pat.finditer(body):
        i = m.end()
        depth = 1
        start = i
        while i < len(body) and depth > 0:
            c = body[i]
            if c in "([<": depth += 1
            elif c in ")]>":
                depth -= 1
            i += 1
        params = body[start:i - 1].strip()
        if not params:
            n = 0
        else:
            n = 1
            d = 0
            for c in params:
                if c in "([<": d += 1
                elif c in ")]>": d -= 1
                elif c == ',' and d == 0: n += 1
        if n == nparams:
            return True
    return False


def class_has_property(src_clean, body_start, body_end, name):
    body = src_clean[body_start:body_end]
    return bool(re.search(r'\b(?:val|var)\s+' + re.escape(name) + r'\b', body))


def gen_for_existing(desc, ktcls, jar, boot, gen, all_known, miss_m_by, miss_f_by):
    """Return (class_body_insertions, companion_insertions) text lists."""
    jc = jar[desc[1:-1]] if desc[1:-1] in jar else None
    src = ktcls.file.clean
    cls_inserts = []
    comp_inserts = []
    name_in_jar = desc[1:-1]

    # Nested classes that are missing: insert inside class body
    for mc in sorted(gen):
        if mc.startswith(desc[:-1] + "$"):
            rest = mc[len(desc):-1]
            if "$" in rest:
                continue  # deeper nested handled when parent generated
            # if the nested class's outer is this class
            nlines = render_new_class(mc, jar, all_known, gen, boot, "    ")
            text = "\n" + "\n".join(nlines) + "\n"
            cls_inserts.append((ktcls.body_end, text))

    if jc is None:
        return cls_inserts, comp_inserts

    # Missing methods
    for name, proto in miss_m_by.get(desc, []):
        params, ret = aj.parse_proto(proto)
        if not check_method(desc, proto, boot, all_known, jar):
            continue
        # find method metadata in jar (static?)
        acc = 0
        found = False
        for a, n2, p2 in jc["methods"]:
            if n2 == name and p2 == proto:
                acc = a
                found = True
                break
        if not found:
            continue
        if is_private(acc):
            continue
        if name in ("<init>", "<clinit>"):
            continue
        if method_exists_in_source(src, ktcls.body_start, ktcls.body_end, name, len(params)):
            continue
        plist = render_params(params)
        rk = desc_to_kt(ret)
        nm = ident(name)
        is_static = bool(acc & ACC_STATIC)
        if ret == "V":
            decl = "fun %s(%s) { }" % (nm, plist)
        else:
            decl = "fun %s(%s): %s = %s" % (nm, plist, rk, descriptor_default(ret, 2))
        if is_static:
            if ktcls.companion:
                comp_inserts.append("\n    @JvmStatic " + decl)
            else:
                comp_inserts.append("\n    companion object {\n        @JvmStatic " + decl + "\n    }\n")
        else:
            cls_inserts.append("\n    open " + decl)

    # Missing fields
    for fname, ftyp in miss_f_by.get(desc, []):
        if not check_method(desc, "()" + ftyp, boot, all_known, jar):
            pass
        if not available(ftyp, boot, all_known, jar):
            continue
        acc = 0
        cv = None
        found = False
        for n2, (a, t2, c2) in jc["fields"].items():
            if n2 == fname:
                acc = a; cv = c2; found = True
                break
        if not found:
            continue
        if is_private(acc) or acc & ACC_SYNTHETIC:
            continue
        if class_has_property(src, ktcls.body_start, ktcls.body_end, fname):
            continue
        kt = desc_to_kt(ftyp)
        init = field_default(desc, ftyp, cv)
        ns = ident(fname)
        is_static = bool(acc & ACC_STATIC)
        if is_static:
            decl = "@JvmField %s %s: %s = %s" % ("val" if acc & ACC_FINAL and cv is not None else "var", ns, kt, init)
            if ktcls.companion:
                comp_inserts.append("\n    " + decl)
            else:
                comp_inserts.append("\n    companion object {\n        " + decl + "\n    }\n")
        else:
            cls_inserts.append("\n    @JvmField %s %s: %s = %s" % ("val" if acc & ACC_FINAL else "var", ns, kt, init))

    # Missing constructors on existing classes (only classes with explicit ctors)
    for name, proto in miss_m_by.get(desc, []):
        if name != "<init>":
            continue
        params, _ = aj.parse_proto(proto)
        if not check_method(desc, proto, boot, all_known, jar):
            continue
        # find existing ctor arity (Kotlin secondary constructors + primary)
        body = src[ktcls.body_start:ktcls.body_end]
        exists = False
        for m in re.finditer(r'\bconstructor\s*\(', body):
            i = m.end()
            depth = 1
            st = i
            while i < len(body) and depth > 0:
                c = body[i]
                if c in "([<": depth += 1
                elif c in ")]>": depth -= 1
                i += 1
            ps = body[st:i - 1].strip()
            n = 0 if not ps else 1
            d = 0
            for c in ps:
                if c in "([<": d += 1
                elif c in ")]>": d -= 1
                elif c == ',' and d == 0: n += 1
            if n == len(params):
                exists = True
                break
        if exists:
            continue
        plist = render_params(params)
        # Find the jar superclass to determine super call
        sc = ctor_super_call({"super": jc.get("super")}, proto, jar, {})
        if sc:
            cls_inserts.append("\n    constructor(%s) : %s" % (plist, sc))
        else:
            cls_inserts.append("\n    constructor(%s)" % plist)
    return cls_inserts, comp_inserts


# ---------------------------------------------------------------------------
# Main
# ---------------------------------------------------------------------------
def main():
    check_only = "--check" in sys.argv
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    apks = []
    for a in args:
        apks.extend(sorted(glob.glob(a)) if any(ch in a for ch in "*?[") else [a])
    if not apks:
        apks = sorted(glob.glob("/tmp/realapps/*.apk"))
    jar = aj.load_jar()
    s = gs.summarize_static(apks)
    bc, bm, bf = gs.boot_defined()
    files, classes = load_sources()
    gen, all_known, miss_m_by, miss_f_by = compute_plan(jar, s, bc, bm, bf, classes)
    print("generator: missing classes=%d methods=%d fields=%d; new classes (closure)=%d" % (
        len(s["missing_classes"]), len(s["missing_methods"]), len(s["missing_fields"]), len(gen)))
    if check_only:
        return 0

    # --- 1. edits to existing sources ---
    per_file = {}  # path -> list of (offset, text, order)
    order = 0
    for desc, ktcls in classes.items():
        cls_ins, comp_ins = gen_for_existing(desc, ktcls, jar, bc, gen, all_known, miss_m_by, miss_f_by)
        for off, text in cls_ins:
            per_file.setdefault(ktcls.file.path, []).append((off, text, order)); order += 1
        if ktcls.companion:
            coff = ktcls.companion[1]
            for text in comp_ins:
                per_file.setdefault(ktcls.file.path, []).append((coff, text, order)); order += 1
    for path, edits in per_file.items():
        src = open(path).read()
        # group by offset, preserve insertion order
        byoff = collections.defaultdict(list)
        for off, text, _ in edits:
            byoff[off].append(text)
        for off in sorted(byoff.keys(), reverse=True):
            src = src[:off] + "".join(byoff[off]) + src[off:]
        open(path, "w").write(src)
        print("updated", os.path.relpath(path, ROOT), "insertions=%d" % len(edits))

    # --- 2. generate gen_abi_*.kt for new top-level classes ---
    # Remove previously generated gen_abi files (except the manually maintained
    # gen_abi_hand.kt if present).
    for fn in sorted(os.listdir(GEN_DIR)):
        if fn.startswith(GEN_PREFIX) and fn.endswith(".kt"):
            os.remove(os.path.join(GEN_DIR, fn))

    # nested classes whose outer is newly generated are emitted inside the outer class
    new_nested_children = set()
    for c in gen:
        if "$" in c[1:-1]:
            outer = c[1:-1].rsplit("$", 1)[0]
            if ("L" + outer + ";") in gen:
                new_nested_children.add(c)
    top = [c for c in gen if c not in new_nested_children and not (c in classes)]
    # top-level only (no $) -> file grouping by package; nested whose outer is
    # an existing hand class already inserted above.
    top = [c for c in top if "$" not in c[1:-1]]

    by_pkg = collections.defaultdict(list)
    for c in sorted(top):
        pkg = c[1:-1].rsplit("/", 1)[0].replace("/", ".")
        by_pkg[pkg].append(c)

    rendered = {}
    for pkg, clist in by_pkg.items():
        texts = []
        for c in clist:
            lines = render_new_class(c, jar, all_known, gen, bc)
            # append newly generated nested classes inside this class
            kids = []
            _collect_nested(c, gen, new_nested_children, jar, all_known, bc, lines, kids)
            texts.append("\n".join(lines))
        rendered[pkg] = texts

    # split into files of ~40 classes
    out_files = []
    cur = []
    cur_pkg = None
    for pkg in sorted(rendered):
        chunks = rendered[pkg]
        for text in chunks:
            if cur_pkg is not None and (cur_pkg != pkg and len(cur) >= 20):
                out_files.append((cur_pkg, cur)); cur = []
            if not cur:
                cur_pkg = pkg
            cur.append(text)
            if len(cur) >= 40:
                out_files.append((cur_pkg, cur)); cur = []; cur_pkg = None
    if cur:
        out_files.append((cur_pkg, cur))

    for i, (pkg, texts) in enumerate(out_files):
        path = os.path.join(GEN_DIR, "%s%02d.kt" % (GEN_PREFIX, i))
        head = "package %s\n\nimport andru.stub.Stub\n\n" % pkg
        open(path, "w").write(head + "\n\n".join(texts) + "\n")
    print("wrote %d gen_abi_*.kt files, %d top-level classes" % (len(out_files), len(top)))
    return 0


def _collect_nested(outer, gen, new_nested_children, jar, all_known, boot, lines, kids):
    direct = sorted(c for c in gen if c in new_nested_children and c.startswith(outer[:-1] + "$") and "$" not in c[len(outer):-1])
    # lines currently end with the class closing "}" at 0 indent
    for c in direct:
        if c in kids:
            continue
        kids.append(c)
        nlines = render_new_class(c, jar, all_known, gen, boot, "    ")
        _collect_nested(c, gen, new_nested_children, jar, all_known, boot, nlines, kids)
        # insert before final "}"
        lines[-1: -1] = [""] + nlines


if __name__ == "__main__":
    sys.exit(main())
