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
        if n == "android/util/SparseArray": return "android.util.SparseArray<Any?>?"
        if n == "android/util/LongSparseArray": return "android.util.LongSparseArray<Any?>?"
        if n == "android/util/SparseArray[]": return "Array<android.util.SparseArray<Any?>?>?"
        if n == "android/graphics/Point": return "android.graphics.Point?"
        if n == "android/util/Size": return "android.util.Size?"
        if n == "android/util/SizeF": return "android.util.SizeF?"
        if n == "android/util/Property": return "android.util.Property?"
        if n == "android/animation/PropertyValuesHolder": return "android.animation.PropertyValuesHolder?"
        if n == "android/content/res/Resources$Theme": return "android.content.res.Resources.Theme?"
        if n == "android/content/res/Resources": return "android.content.res.Resources?"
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


def desc_to_kt_nn(desc):
    kt = desc_to_kt(desc)
    if kt.endswith("?"):
        inner = kt[:-1]
        if inner in ("Any", "Integer", "Number"):
            return kt
        return inner
    return kt


def descriptor_default(desc, idx=2, nn=False):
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
    return 'andru.stub.Stub.make("%s", %d) as %s' % (desc.replace("$", "\\$"), idx, kt)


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


def render_params(jparams, nullable=None):
    """Render Kotlin parameter list. `nullable` optionally overrides per-param
    nullability (for exact override matching against Kotlin supertypes)."""
    types = []
    for i, p in enumerate(jparams):
        kt = desc_to_kt(p)
        if nullable is not None and i < len(nullable):
            if nullable[i]:
                if not kt.endswith("?"):
                    kt += "?"
            else:
                kt = kt.rstrip("?")
        types.append(kt)
    names = param_names(types)
    return ", ".join("%s: %s" % (names[i], types[i]) for i in range(len(types)))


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


def find_body_brace(clean, pos):
    """Find the '{' opening a class body after the name at pos, or -1 for a
    bodyless declaration (e.g. `open class ComponentActivity : Activity()`)."""
    i = pos
    n = len(clean)
    depth = 0
    while i < n:
        c = clean[i]
        if c in "([<": depth += 1
        elif c in ")]>":
            if depth > 0: depth -= 1
        elif depth == 0 and c == '{':
            return i
        elif depth == 0 and c == '\n':
            return -1
        elif depth == 0 and c == '}':
            return -1
        i += 1
    return -1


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
            brace = find_body_brace(self.clean, end)
            if brace < 0:
                brace = end
                close = end
            else:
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
                    brace2 = find_body_brace(self.clean, m.end())
                    if brace2 < 0:
                        continue
                    close2 = find_matching(self.clean, brace2)
                    if close2 > 0:
                        best = (brace2, close2)
                        break
            info.companion = best


def load_sources():
    files = []
    for d in (FW_DIR, GEN_DIR):
        for fn in sorted(os.listdir(d)):
            if fn.endswith(".kt") and not fn.startswith(GEN_PREFIX):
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


def kt_exception_base(jc):
    cur = jc.get("super")
    seen = set()
    while cur and cur not in seen:
        seen.add(cur)
        if cur in ("java/lang/Exception", "java/lang/RuntimeException", "java/lang/Error",
                   "java/lang/IllegalArgumentException", "java/lang/IllegalStateException",
                   "java/io/IOException", "java/lang/SecurityException"):
            return "L" + cur + ";"
        j2 = JAR_GLOBAL.get(cur)
        cur = j2.get("super") if j2 else None
    return None


def compute_plan(jar, s, bc, bm, bf, classes):
    miss_c = set(s["missing_classes"])
    miss_m_by = collections.defaultdict(list)
    for m in s["missing_methods"]:
        cls, rest = m.split(";.", 1)
        cls = cls + ";"
        name = rest.split("(")[0]
        miss_m_by[cls].append((name, rest[len(name):]))
    miss_f_by = collections.defaultdict(list)
    for f in s["missing_fields"]:
        cls, rest = f.split(";.", 1)
        cls = cls + ";"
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
            if "$" in d[1:-1]:
                outer = "L" + d[1:-1].rsplit("$", 1)[0] + ";"
                if outer[1:-1] in jar and outer not in bc and outer not in gen and not (jar[outer[1:-1]]["access"] & (ACC_PRIVATE | ACC_SYNTHETIC)):
                    added.add(outer)
            jc0 = jar.get(d[1:-1])
            if jc0:
                for a0, p0 in public_ctors(jc0):
                    for t0 in aj.parse_proto(p0)[0]:
                        if t0.startswith("Landroid/") and t0[1:-1] in jar and t0 not in bc and t0 not in gen and t0 not in classes and not (jar[t0[1:-1]]["access"] & (ACC_PRIVATE | ACC_SYNTHETIC)):
                            added.add(t0)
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
    KT_GEN.clear(); KT_GEN.update(gen)
    # Kotlin-visible supertypes of generated classes (for `override` detection)
    for d in gen:
        jc = jar.get(d[1:-1])
        if not jc:
            continue
        KT_CTORS[d] = []
        for a, p in public_ctors(jc):
            ps, _ = aj.parse_proto(p)
            KT_CTORS[d].append(ps)
        sups = []
        ex = kt_exception_base(jc)
        if ex and not (jc["access"] & (ACC_INTERFACE | ACC_ENUM)):
            sups.append(ex)
        KT_IFACES[d] = ["L" + i + ";" for i in jc.get("interfaces", [])]
        KT_METHODS[d] = {}
        if not (jc["access"] & ACC_ENUM):
            for a2, n2, p2 in jar_public_methods(jc, bool(jc["access"] & ACC_INTERFACE)):
                ps, ret = aj.parse_proto(p2)
                ps_null = [True] * len(ps)
                rt_null = False
                KT_METHODS[d][(n2, len(ps))] = (ps_null, rt_null, [kt_simple_type(desc_to_kt(x)) for x in ps])
        if jc.get("super"):
            sd = "L" + jc["super"] + ";"
            if sd in all_known or sd.startswith(("Ljava/", "Ljavax/")):
                sups.append(sd)
        for i in jc.get("interfaces", []):
            idsc = "L" + i + ";"
            if idsc in all_known or idsc.startswith(("Ljava/", "Ljavax/")):
                sups.append(idsc)
        KT_SUPERS[d] = sups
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


def ctor_super_call(jc, proto, jar, known, depth=0, eff_super=None):
    """Return `permission args` string after `super(...)` for a new class."""
    sup = eff_super if eff_super is not None else jc.get("super")
    if not sup or sup == "java/lang/Object":
        return ""
    sup_desc = "L" + sup + ";"
    params, _ = aj.parse_proto(proto)
    names = param_names([desc_to_kt(p) for p in params])
    if sup_desc in KT_CTORS:
        kt_ctors = KT_CTORS[sup_desc]
        if not kt_ctors:
            return "super()"
        # exact arity match preferred
        for c in kt_ctors:
            if len(c) == len(params):
                return "super(%s)" % ", ".join(
                    (names[i] + "!!" if params[i].startswith("L") else names[i]) if (c[i] == params[i] or c[i] == "Ljava/lang/Object;") else default_super_arg(c[i])
                    for i in range(len(c)))
        for c in kt_ctors:
            if len(c) < len(params):
                return "super(%s)" % ", ".join(
                    (names[i] + "!!" if params[i].startswith("L") else names[i]) if i < len(names) and (c[i] == params[i] or c[i] == "Ljava/lang/Object;") else default_super_arg(c[i])
                    for i in range(len(c)))
        # Kotlin super needs more args: pad defaults
        kc = kt_ctors[0]
        args = list(names[:len(params)])
        for t in kc[len(params):]:
            args.append(default_super_arg(t))
        return "super(%s)" % ", ".join(args)
    sn = sup
    if sn.startswith("java/"):
        for i, pt in enumerate(params):
            if pt == "Ljava/lang/String;":
                return "super(%s)" % names[i]
        for i, pt in enumerate(params):
            if pt == "Ljava/lang/Throwable;":
                return "super(%s)" % names[i]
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
    if desc in ("B", "S", "C"):
        return "0"
    if desc.startswith("["):
        kt = desc_to_kt(desc).rstrip("?")
        return 'andru.stub.Stub.make("%s", 0) as %s' % (desc.replace("$", "\\$"), kt)
    if desc.startswith("L"):
        kt = desc_to_kt(desc).rstrip("?")
        return 'andru.stub.Stub.make("%s", 0) as %s' % (desc.replace("$", "\\$"), kt)
    return "null"


def sdesc_is_kt(desc, known):
    return False


def sdesc_in_known(desc, known):
    return False


KT_GEN = set()   # descriptors generated by gen_abi (not hand/legacy-gen)
JAR_GLOBAL = {}
KT_IFACES = {}
KT_FIELDS = {}
KT_KIND = {}     # desc -> 'class'|'interface'|'object'|'enum' from Kotlin source
KT_CTORS = {}    # desc -> list of parameter descriptor lists (rough)
KT_SUPERS = {}   # desc -> list of supertype descriptors (from Kotlin source)
KT_METHODS = {}  # desc -> set of (name, nparams) declared in Kotlin source


def kt_simple_type(t):
    t = t.strip()
    if t.startswith("("):  # function type
        return "Function"
    t = t.split("<")[0] if "<" in t and not t.startswith("Array<") else t
    t = t.replace("?", "").replace("kotlin.", "").strip()
    if t.startswith("Array<"):
        return "Array"
    if t.endswith("Array"):
        return t.replace("Int", "int").replace("Long", "long").replace("Byte", "byte").replace("Char", "char").replace("Boolean", "boolean").replace("Float", "float").replace("Double", "double").replace("Short", "short")
    if "." in t:
        t = t.split(".")[-1]
    return t


def kt_param_types(jparams):
    out = []
    for p in jparams:
        kt = desc_to_kt(p).rstrip("?")
        if p in ARR_KT:
            out.append(kt.replace("Int", "int").replace("Long", "long").replace("Byte", "byte").replace("Char", "char").replace("Boolean", "boolean").replace("Float", "float").replace("Double", "double").replace("Short", "short"))
        elif p == "Ljava/lang/Object;":
            out.append("Any")
        elif p.startswith("["):
            out.append("Array")
        else:
            out.append(kt.split(".")[-1])
    return out


def kt_inherited_gen(desc, name, nparams, jar, all_known, proto=None):
    """Return (is_override, param_nullable|None, ret_nullable|None)."""
    if name in ("toString", "hashCode"):
        return True, None, False
    if name == "equals" and nparams == 1:
        return True, [True], False
    want = kt_param_types(aj.parse_proto(proto)[0]) if proto else None
    seen = set()
    stack = list(KT_SUPERS.get(desc, []))
    while stack:
        c = stack.pop()
        if c in seen:
            continue
        seen.add(c)
        m = KT_METHODS.get(c, {}).get((name, nparams))
        if m is not None and want is not None and m[2] == want:
            return True, m[0], m[1]
        if c in KT_GEN and c[1:-1] in jar:
            for a2, n2, p2 in jar[c[1:-1]]["methods"]:
                if n2 == name:
                    ps, _ = aj.parse_proto(p2)
                    if len(ps) == nparams and (proto is None or p2 == proto):
                        # generated interface/class methods use nullable refs + non-null returns
                        return True, [True] * nparams, False
        stack.extend(KT_SUPERS.get(c, []))
    return False, None, None


def kt_super_class_for(desc, jar, all_known, gen, boot):
    """Choose a Kotlin superclass for a generated class, or None.

    Only Java/Kotlin exception classes and generated classes are inherited;
    Kotlin framework classes with complex constructors/nullability are not,
    which keeps generated stubs compilable and avoids Kotlin override inference
    pitfalls (the VM still resolves calls through the DEX hierarchy we declare).
    """
    jc = jar.get(desc[1:-1])
    if not jc:
        return None
    cur = jc.get("super")
    # exceptions: find the nearest Exception/RuntimeException/Error ancestor
    chain = []
    seen = set()
    while cur and cur not in seen and len(chain) < 16:
        seen.add(cur)
        chain.append(cur)
        j2 = jar.get(cur)
        cur = j2.get("super") if j2 else None
    for i, nm in enumerate(chain):
        if nm in ("java/lang/Exception", "java/lang/RuntimeException", "java/lang/Error",
                  "java/lang/IllegalArgumentException", "java/lang/IllegalStateException",
                  "java/io/IOException", "java/lang/SecurityException"):
            return nm
    return None


def render_new_class(desc, jar, all_known, gen, boot, indent=""):
    jc = jar[desc[1:-1]]
    name = kt_simple(desc)
    is_iface = bool(jc["access"] & ACC_INTERFACE)
    is_enum = bool(jc["access"] & ACC_ENUM)
    is_abstract = bool(jc["access"] & ACC_ABSTRACT)
    ifaces = ["L" + i + ";" for i in jc.get("interfaces", [])]
    ifaces_set = set(ifaces)

    def ref_ok(d):
        if d in KT_KIND and KT_KIND[d] == "class" and d in ifaces_set:
            return False
        if d in all_known or d in boot or d in gen:
            return True
        return d.startswith(("Ljava/", "Ljavax/", "Lkotlin/", "Lorg/xmlpull/"))

    ext = []
    super_name = None
    if is_enum:
        # enum constants only
        pass
    elif is_iface:
        for i in ifaces:
            if ref_ok(i) and i not in ("Ljava/lang/Object;", "Ljava/lang/annotation/Annotation;", "Ljava/lang/Comparable;", "Ljava/io/Serializable;"):
                if i in all_known and KT_KIND.get(i) == "class":
                    continue
                ext.append(super_ref(i))
    else:
        sup = kt_super_class_for(desc, jar, all_known, gen, boot)
        if sup:
            super_name = "java.lang." + sup.split("/")[-1].replace("$", ".")
            if sup == "java/lang/Exception":
                super_name = "Exception"
            elif sup == "java/lang/RuntimeException":
                super_name = "RuntimeException"
            elif sup == "java/lang/Error":
                super_name = "Error"
            elif sup == "java/lang/IllegalArgumentException":
                super_name = "IllegalArgumentException"
            elif sup == "java/lang/IllegalStateException":
                super_name = "IllegalStateException"
            elif sup == "java/io/IOException":
                super_name = "java.io.IOException"
            elif sup == "java/lang/SecurityException":
                super_name = "SecurityException"
        for i in ifaces:
            if not ref_ok(i):
                continue
            if i in all_known and KT_KIND.get(i) == "class":
                continue
            if i in ("Ljava/lang/Comparable;", "Ljava/io/Serializable;"):
                continue
            if i in ("Ljava/lang/Runnable;", "Ljava/lang/CharSequence;", "Ljava/lang/Cloneable;", "Ljava/lang/AutoCloseable;") or i == "Landroid/os/Parcelable;":
                ext.append(super_ref(i))
                continue
            # Kotlin-source and generated interfaces may declare abstract members
            # we skip/simplify: skip them unless listed in the Java builtin set.
            if i in all_known and KT_KIND.get(i) == "interface":
                continue
            if i[1:-1] in jar and (jar[i[1:-1]]["access"] & ACC_INTERFACE) and not i.startswith("Ljava/"):
                continue
            ext.append(super_ref(i))
    if super_name:
        ext = [super_name] + ext
    seen_ext = []
    for e in ext:
        if e not in seen_ext and e not in ("Any", "kotlin.Any", "java.lang.Object"):
            seen_ext.append(e)
    ext = seen_ext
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
        body.extend(render_enum_members(desc, jc, jar, all_known, gen, boot, inner_ind))
        body.append(ind + "}")
        return body

    hdr_kw = "interface" if is_iface else ("open class" if not is_abstract else "abstract class")
    body.append(ind + "%s %s%s {" % (hdr_kw, name, ext_s))

    if not is_iface:
        ctors = public_ctors(jc)
        seen = set()
        ctor_sigs = set()
        if not ctors:
            body.append(ind + "    constructor()" + ((" : super()") if super_name else ""))
        for acc, proto in ctors:
            params, _ = aj.parse_proto(proto)
            if proto in seen:
                continue
            seen.add(proto)
            sigc = tuple(desc_to_kt(x).rstrip("?") for x in params)
            if sigc in ctor_sigs:
                continue
            ctor_sigs.add(sigc)
            plist = render_params(params)
            sigc = (name, tuple(desc_to_kt(x).rstrip("?") for x in params))
            sc = "super()" if super_name else ""
            # exceptions: pass a String message when available
            if super_name:
                if len(params) == 1 and params[0] == "Ljava/lang/String;":
                    sc = "super(%s)" % param_names([desc_to_kt(x) for x in params])[0]
                elif len(params) == 2 and params[0] == "Ljava/lang/String;":
                    sc = "super(%s)" % param_names([desc_to_kt(x) for x in params])[0]
                elif len(params) >= 1:
                    nonstr = [p for p in params if p == "Ljava/lang/String;"]
                    if nonstr:
                        idx = params.index("Ljava/lang/String;")
                        sc = "super(%s)" % param_names([desc_to_kt(x) for x in params])[idx]
                    else:
                        sc = "super()"
            if sc:
                body.append(ind + "    constructor(%s) : %s" % (plist, sc))
            else:
                body.append(ind + "    constructor(%s)" % plist)
    nested = desc.count("$") > 0
    body.extend(render_members(desc, jc, jar, all_known, gen, boot, ind + "    ", is_iface, is_enum,
                              is_parcelable_supertype(desc, jar, all_known), nested))
    body.append(ind + "}")
    return body


def render_enum_members(desc, jc, jar, all_known, gen, boot, ind):
    lines = []
    for acc, name, proto in jar_public_methods(jc, False):
        if name in ("values", "valueOf", "getEntries"):
            continue
        params, ret = aj.parse_proto(proto)
        if not check_method(desc, proto, boot, all_known, jar):
            continue
        if acc & ACC_STATIC:
            continue
        plist = render_params(params)
        nm = ident(name)
        if ret == "V":
            lines.append("%sopen fun %s(%s) { }" % (ind, nm, plist))
        else:
            lines.append("%sopen fun %s(%s): %s = %s" % (ind, nm, plist, desc_to_kt_nn(ret), descriptor_default(ret, 2)))
    return lines


def render_members(desc, jc, jar, all_known, gen, boot, ind, is_iface, is_enum, parcelable=False, nested=False):
    lines = []
    fields = jar_public_fields(jc, is_iface)
    static_fields = []
    inst_fields = []
    for acc, name, typ, cv in fields:
        if is_enum and typ == desc[1:-1] and (acc & ACC_STATIC):
            continue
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
            lines.append("%sval %s: %s get() = %s" % (ind, ns, kt.rstrip("?"), init))
        else:
            lines.append("%s@JvmField %s %s: %s = %s" % (ind, keyword, ns, kt, init))

    # methods already provided by implemented Kotlin interfaces / superclass
    skip = set()
    for sup in KT_SUPERS.get(desc, []):
        for (nm2, n2), meta in KT_METHODS.get(sup, {}).items():
            pass
    if not is_iface:
        seen_sup = set()
        stack = list(KT_SUPERS.get(desc, []))
        while stack:
            c = stack.pop()
            if c in seen_sup:
                continue
            seen_sup.add(c)
            for (nm2, n2) in KT_METHODS.get(c, {}).keys():
                skip.add((nm2, n2))
            stack.extend(KT_SUPERS.get(c, []))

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

    emitted = set()
    rendered_sigs = set()
    for acc, name, proto in inst_methods:
        params, ret = aj.parse_proto(proto)
        if name == "clone" and ret != "Ljava/lang/Object;":
            continue
        nm = ident(name)
        if (name, len(params)) in skip:
            continue
        if is_iface and name in ("toString", "hashCode", "equals"):
            continue
        # Exception already provides getMessage/getLocalizedMessage/toString/getCause/initCause
        if kt_exception_base(jc) and name in ("getMessage", "getLocalizedMessage", "getCause", "initCause", "toString", "getStackTrace", "setStackTrace", "fillInStackTrace", "addSuppressed", "getSuppressed", "printStackTrace"):
            continue
        emitted.add((name, len(params)))
        sig = (name, tuple(desc_to_kt(x).rstrip("?") for x in params))
        if sig in rendered_sigs:
            continue
        rendered_sigs.add(sig)
        if name == "equals" and len(params) == 1:
            plist = "other: Any?"
        else:
            plist = render_params(params)
        if name == "toString" and ret == "Ljava/lang/String;":
            rk = "String"
        else:
            rk = desc_to_kt_nn(ret)
        ov = name in ("toString", "hashCode", "equals") or kt_inherited_gen(desc, name, len(params), jar, all_known, proto)[0]
        if not ov and nested and not is_iface:
            # nested generated classes inside existing owners: any same-name method
            # on a supertype (generated or Kotlin interface) needs override
            for sup2 in KT_SUPERS.get(desc, []):
                if ("L" + sup2[1:-1] + ";") == desc:
                    continue
                if (name, len(params)) in KT_METHODS.get(sup2, {}):
                    ov = True
                    break
                if sup2 in KT_GEN and sup2[1:-1] in jar:
                    j2 = jar[sup2[1:-1]]
                    for a3, n3, p3 in j2["methods"]:
                        if n3 == name and len(aj.parse_proto(p3)[0]) == len(params):
                            ov = True
                            break
                if ov:
                    break
        if not ov:
            for i in KT_IFACES.get(desc, []):
                if i in ("Ljava/lang/Cloneable;",) and name == "clone" and len(params) == 0:
                    ov = True
                    rk = "Any"
                    ret = "Ljava/lang/Object;"
                if i in ("Ljava/lang/Runnable;",) and name == "run" and len(params) == 0:
                    ov = True
                if i == "Ljava/lang/CharSequence;" and name in ("length", "get", "subSequence", "charAt", "chars", "codePoints", "toString") and len(params) <= 2:
                    ov = True
        if is_iface:
            mod = "override " if ov else ""
            if ret == "V":
                lines.append("%s%s fun %s(%s) { }" % (ind, mod, nm, plist))
            else:
                lines.append("%s%s fun %s(%s): %s = %s" % (ind, mod, nm, plist, rk, descriptor_default(ret, 2)))
        else:
            mod = "override " if ov else "open "
            if ret == "V":
                lines.append("%s%s fun %s(%s) { }" % (ind, mod, nm, plist))
            else:
                lines.append("%s%s fun %s(%s): %s = %s" % (ind, mod, nm, plist, rk, descriptor_default(ret, 2)))
    if parcelable and not is_iface:
        mod = "override "
        if ("describeContents", 0) not in emitted:
            emitted.add(("describeContents", 0))
            if not is_enum:
                lines.append("%s%s fun describeContents(): Int = 0" % (ind, mod))
        if ("writeToParcel", 2) not in emitted and not is_enum:
            emitted.add(("writeToParcel", 2))
            lines.append("%s%s fun writeToParcel(parcel: android.os.Parcel, flags: Int) { }" % (ind, mod))

    if static_fields or static_methods:
        lines.append("%scompanion object {" % ind)
        cind = ind + "    "
        for acc, name, typ, cv in static_fields:
            kt = desc_to_kt(typ)
            ns = ident(name)
            init = field_default(desc, typ, cv)
            if cv is not None:
                if typ == "Ljava/lang/String;":
                    init = '"%s"' % str(cv).replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
                else:
                    init = field_default(desc, typ, cv)
            if acc & ACC_FINAL and not typ.startswith("["):
                if cv is not None and typ in ("I", "J", "F", "D", "Z", "B", "S", "C", "Ljava/lang/String;"):
                    lines.append("%sconst val %s: %s = %s" % (cind, ns, kt, init))
                else:
                    lines.append("%s@JvmField val %s: %s = %s" % (cind, ns, kt, init))
            else:
                lines.append("%s@JvmField var %s: %s = %s" % (cind, ns, kt, init))
        seen_static = set()
        for acc, name, proto in static_methods:
            params, ret = aj.parse_proto(proto)
            sp = (name, tuple(desc_to_kt(x).rstrip("?") for x in params))
            if sp in seen_static:
                continue
            seen_static.add(sp)
            plist = render_params(params)
            rk = desc_to_kt_nn(ret)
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


def kt_inherited(desc, name, nparams, classes, proto=None):
    """True when an actual Kotlin supertype declares name with nparams args."""
    want = None
    if proto:
        want = kt_param_types(aj.parse_proto(proto)[0])
    seen = set()
    stack = list(KT_SUPERS.get(desc, []))
    while stack:
        c = stack.pop()
        if c in seen:
            continue
        seen.add(c)
        m = KT_METHODS.get(c, {}).get((name, nparams))
        if m is not None:
            if want is None or m[2] == want:
                return True
        # Kotlin supertype from jar without Kotlin source methods impossible
        # (generated classes got KT_METHODS filled from jar in compute_plan)
        stack.extend(KT_SUPERS.get(c, []))
    return False


def inherited_method(desc, name, nparams, jar, classes):
    if jar_inherited(desc, name, nparams, jar, set()):
        return True
    seen = set()
    stack = []
    jc = jar.get(desc[1:-1])
    if jc:
        if jc.get("super"):
            stack.append("L" + jc["super"] + ";")
        for i in jc.get("interfaces", []):
            stack.append("L" + i + ";")
    kt = classes.get(desc)
    while stack:
        c = stack.pop()
        if c in seen:
            continue
        seen.add(c)
        j2 = jar.get(c[1:-1])
        if j2:
            for a, n2, p2 in j2["methods"]:
                if n2 == name:
                    ps, _ = aj.parse_proto(p2)
                    if len(ps) == nparams:
                        return True
            if j2.get("super"):
                stack.append("L" + j2["super"] + ";")
            for i in j2.get("interfaces", []):
                stack.append("L" + i + ";")
        k2 = classes.get(c)
        if k2 and k2.parent:
            stack.append(k2.parent)
    if kt and kt.parent:
        p = classes.get(kt.parent)
        if p:
            body = p.file.clean[p.body_start:p.body_end]
            if re.search(r'\bfun\s+' + re.escape(name) + r'\s*\(', body):
                return True
    return False


ANY_METHODS = {"toString": 0, "hashCode": 0, "equals": 1, "clone": 0, "finalize": 0}


def is_parcelable_supertype(desc, jar, all_known):
    seen = set()
    stack = [desc]
    while stack:
        c = stack.pop()
        if c in seen:
            continue
        seen.add(c)
        if c == "Landroid/os/Parcelable;":
            return True
        jc = jar.get(c[1:-1])
        if jc:
            if jc.get("super"):
                stack.append("L" + jc["super"] + ";")
            for i in jc.get("interfaces", []):
                stack.append("L" + i + ";")
    return False


def jar_inherited(desc, name, nparams, jar, all_known, proto=None):
    """Name+arity inherited from an actual Kotlin-visible supertype.

    Kotlin source classes without explicit supertypes still extend Any; they
    do NOT inherit JDK classes (InputStream etc.) so those must not be marked
    override.  If a supertype is declared in `jar`, it is a real Android type
    and its methods are inherited.
    """
    if name in ANY_METHODS and ANY_METHODS[name] == nparams:
        return True
    seen = set()
    stack = []
    jc = jar.get(desc[1:-1])
    if jc:
        if jc.get("super"):
            stack.append("L" + jc["super"] + ";")
        for i in jc.get("interfaces", []):
            stack.append("L" + i + ";")
    while stack:
        c = stack.pop()
        if c in seen:
            continue
        seen.add(c)
        j2 = jar.get(c[1:-1])
        if j2:
            for a, n2, p2 in j2["methods"]:
                if n2 == name:
                    ps, _ = aj.parse_proto(p2)
                    if len(ps) == nparams:
                        if proto is None or p2 == proto:
                            return True
            if j2.get("super"):
                stack.append("L" + j2["super"] + ";")
            for i in j2.get("interfaces", []):
                stack.append("L" + i + ";")
    return False


def has_inherited_method(desc, name, nparams, jar, classes, boot, all_known):
    """True if a supertype (java/Android jar or Kotlin source) declares name with nparams."""
    seen = set()
    stack = []
    jc = jar.get(desc[1:-1])
    if jc:
        if jc.get("super"):
            stack.append("L" + jc["super"] + ";")
        for i in jc.get("interfaces", []):
            stack.append("L" + i + ";")
    kt = classes.get(desc)
    if kt and kt.parent:
        stack.append(kt.parent)
    while stack:
        c = stack.pop()
        if c in seen:
            continue
        seen.add(c)
        jc = jar.get(c[1:-1])
        if jc:
            for a, n2, p2 in jc["methods"]:
                if n2 == name:
                    ps, _ = aj.parse_proto(p2)
                    if len(ps) == nparams:
                        return True
            if jc.get("super"):
                stack.append("L" + jc["super"] + ";")
            for i in jc.get("interfaces", []):
                stack.append("L" + i + ";")
        k2 = classes.get(c)
        if k2:
            if k2.parent:
                stack.append(k2.parent)
            # crude scan of Kotlin supertype methods is omitted; parent classes
            # are already handled via class names for nested interfaces.
    return False


def _wrap_bodyless(ktcls, cls_inserts):
    if not cls_inserts:
        return cls_inserts
    text = "".join(t for _, t in cls_inserts)
    return [(ktcls.body_end, " {" + text + "\n}")]


def _strip_parcel_dupes(desc, nlines, jar):
    jc = jar.get(desc[1:-1])
    if jc and "android/os/Parcelable" in jc.get("interfaces", []):
        return nlines
    out = []
    for l in nlines:
        if l.strip().startswith(("override  fun describeContents", "override  fun writeToParcel")):
            continue
        out.append(l)
    return out


def gen_for_existing(desc, ktcls, jar, boot, gen, all_known, miss_m_by, miss_f_by, classes):
    """Return (class_body_insertions, companion_insertions) text lists."""
    jc = jar[desc[1:-1]] if desc[1:-1] in jar else None
    src = ktcls.file.clean
    cls_inserts = []
    comp_inserts = []
    name_in_jar = desc[1:-1]
    legacy_gen = os.path.basename(ktcls.file.path).startswith("gen_") and not os.path.basename(ktcls.file.path).startswith(GEN_PREFIX)

    # Nested classes that are missing: insert inside class body
    for mc in sorted(gen):
        if mc.startswith(desc[:-1] + "$"):
            rest = mc[len(desc):-1]
            if "$" in rest:
                continue  # deeper nested handled when parent generated
            if mc in classes:
                continue
            # if the nested class's outer is this class
            nlines = render_new_class(mc, jar, all_known, gen, boot, "    ")
            nlines = _strip_parcel_dupes(mc, nlines, jar)
            text = "\n" + "\n".join(nlines) + "\n"
            cls_inserts.append(text)

    if jc is None:
        return cls_inserts, comp_inserts
    bodyless = ktcls.body_start == ktcls.body_end

    # Missing methods
    for name, proto in ([] if legacy_gen else miss_m_by.get(desc, [])):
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
        if ktcls.file.path.endswith(".kt") and os.path.basename(ktcls.file.path).startswith("gen_") and not os.path.basename(ktcls.file.path).startswith(GEN_PREFIX):
            # legacy generated stubs: an existing declaration with this name in
            # the class body (any arity) may return an incompatible type; skip if name present.
            body_old = src[ktcls.body_start:ktcls.body_end]
            if re.search(r'\bfun\s+' + re.escape(name) + r'\s*\(', body_old) and name in ("toString", "hashCode", "equals", "clone", "writeToParcel", "describeContents"):
                continue
        # accessor for an existing Kotlin property: skip (JVM signature exists)
        if len(params) == 0 and (name.startswith("get") or name.startswith("is")) and len(name) > 3:
            base = name[3:] if name.startswith("get") else name[2:]
            prop = base[0].lower() + base[1:]
            if class_has_property(src, ktcls.body_start, ktcls.body_end, prop) or class_has_property(src, ktcls.body_start, ktcls.body_end, name):
                continue
        if len(params) == 1 and name.startswith("set") and len(name) > 3:
            base = name[3:]
            prop = base[0].lower() + base[1:]
            if class_has_property(src, ktcls.body_start, ktcls.body_end, prop):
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
            ov = kt_inherited(desc, name, len(params), classes, proto)
            if not ov:
                for iface in KT_SUPERS.get(desc, []):
                    if iface == "Ljava/lang/Runnable;" and name == "run" and len(params) == 0:
                        ov = True
                    if iface == "Ljava/lang/CharSequence;" and name in ("length", "charAt", "subSequence", "toString") and len(params) <= 2:
                        ov = True
            mod = "override " if ov else ("open ")
            if ktcls.kind == "interface":
                mod = "override " if ov else ""
            cls_inserts.append("\n    " + mod + decl)

    # Missing fields
    for fname, ftyp in ([] if legacy_gen else miss_f_by.get(desc, [])):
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
    for name, proto in ([] if legacy_gen else miss_m_by.get(desc, [])):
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
        if re.search(r'\bconstructor\s*\(', body) or re.search(r'\b(?:class|object)\s+[A-Za-z_][A-Za-z0-9_]*(?:\s*<[^>]*>)?\s*\(', src[ktcls.start:ktcls.body_start if ktcls.body_start > ktcls.start else ktcls.start+400]):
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
KT_TYPE_MAP = {
    "Context": "Landroid/content/Context;", "AttributeSet": "Landroid/util/AttributeSet;",
    "String": "Ljava/lang/String;", "CharSequence": "Ljava/lang/CharSequence;",
    "Int": "I", "Long": "J", "Float": "F", "Double": "D", "Boolean": "Z",
    "Byte": "B", "Short": "S", "Char": "C", "Parcel": "Landroid/os/Parcel;",
    "Bundle": "Landroid/os/Bundle;", "View": "Landroid/view/View;",
    "ViewGroup": "Landroid/view/ViewGroup;", "Resources": "Landroid/content/res/Resources;",
    "Uri": "Landroid/net/Uri;", "Intent": "Landroid/content/Intent;",
    "Bitmap": "Landroid/graphics/Bitmap;", "Drawable": "Landroid/graphics/drawable/Drawable;",
}


def _split_top(text):
    out = []
    depth = 0
    cur = ""
    for ch in text:
        if ch in "([<": depth += 1
        elif ch in ")]>": depth -= 1
        if ch == "," and depth == 0:
            out.append(cur); cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur)
    return [x.strip() for x in out if x.strip()]


def _kt_type_desc(t):
    t = t.strip().split("=")[0].strip()
    t = t.replace("?", "")
    if t in KT_TYPE_MAP:
        return KT_TYPE_MAP[t]
    if t.startswith("Array<"):
        return "[" + _kt_type_desc(t[6:-1])
    if t.startswith(("IntArray", "ByteArray", "CharArray", "BooleanArray", "LongArray", "FloatArray", "DoubleArray", "ShortArray")):
        return "[" + {"IntArray": "I", "ByteArray": "B", "CharArray": "C", "BooleanArray": "Z", "LongArray": "J", "FloatArray": "F", "DoubleArray": "D", "ShortArray": "S"}[t.rstrip("?")]
    if t.startswith(("List<", "MutableList<")):
        return "Ljava/util/List;"
    if t.startswith(("Set<", "MutableSet<")):
        return "Ljava/util/Set;"
    if t.startswith(("Map<", "MutableMap<")):
        return "Ljava/util/Map;"
    if t.startswith("("):
        return "Lkotlin/Function;"
    # qualified or simple android type -> use simple tail as rough marker
    return "L" + t.replace(".", "/") + ";"


def parse_kt_ctors(f, info):
    if info.body_start == info.body_end:
        # primary ctor in header: class Name(params)
        hdr = f.clean[info.start:info.body_start if info.body_start > info.start else f.clean.find('\n', info.start)]
        m = re.search(r'\b(?:class|object)\s+[A-Za-z_][A-Za-z0-9_]*(?:\s*<[^>]*>)?\s*\(([^)]*)\)', hdr)
        if m:
            return [[_kt_type_desc(t.split(":")[1]) if ":" in t else "Ljava/lang/Object;" for t in _split_top(m.group(1))]]
        return []
    body = f.clean[info.body_start:info.body_end]
    out = []
    hdr = f.clean[info.start:info.body_start]
    m = re.search(r'\b(?:class|object)\s+[A-Za-z_][A-Za-z0-9_]*(?:\s*<[^>]*>)?\s*\(([^)]*)\)', hdr)
    if m:
        out.append([_kt_type_desc(t.split(":")[1]) if ":" in t else "Ljava/lang/Object;" for t in _split_top(m.group(1))])
    for mm in re.finditer(r'\bconstructor\s*\(', body):
        i = mm.end(); depth = 1; st = i
        while i < len(body) and depth > 0:
            c = body[i]
            if c == '(': depth += 1
            elif c == ')': depth -= 1
            i += 1
        ps = body[st:i - 1]
        out.append([_kt_type_desc(t.split(":")[1]) if ":" in t else "Ljava/lang/Object;" for t in _split_top(ps)])
    return out


def build_kt_hierarchy(files, classes, jar):
    """Record Kotlin source supertype edges and declared (name, arity) methods."""
    KT_SUPERS.clear(); KT_METHODS.clear()
    for f in files:
        for d, info in f.classes.items():
            KT_KIND[d] = info.kind
            KT_CTORS[d] = parse_kt_ctors(f, info)
            KT_SUPERS.setdefault(d, [])
            if info.body_start == info.body_end:
                KT_METHODS.setdefault(d, {})
                continue
            body = f.clean[info.body_start:info.body_end]
            # inheritedFrom: supertypes from header between class name and '{'
            hdr = f.clean[info.start:info.body_start]
            m = re.search(r'\b(?:class|interface|object)\s+[A-Za-z_][A-Za-z0-9_]*(?:\s*<[^>]*>)?\s*(?:\([^)]*\))?\s*:\s*(.*)$', hdr, re.S)
            if m:
                sup_txt = m.group(1)
                # split top-level commas
                parts = []
                depth = 0; cur = ''
                for ch in sup_txt:
                    if ch in '(<': depth += 1
                    elif ch in ')>': depth -= 1
                    if ch == ',' and depth == 0:
                        parts.append(cur); cur = ''
                    else:
                        cur += ch
                if cur: parts.append(cur)
                sups = []
                for part in parts:
                    # strip constructor args
                    nm = part.split('(')[0].strip()
                    if not nm or nm.startswith('andru') or nm.startswith('Stub'):
                        continue
                    sups.append(nm)
                # resolve names relative to package and nested classes
                resolved = []
                for nm in sups:
                    cand = None
                    if '.' in nm and not nm.startswith('android.') and not nm.startswith('java.'):
                        # nested Kotlin type relative (e.g. Window.LayoutParams) -> package + nm
                        cand = 'L' + f.pkg + '/' + nm.replace('.', '$') + ';'
                        if cand not in classes:
                            # Window.LayoutParams where Window is a top-level class in package
                            parts3 = nm.split('.')
                            c2 = 'L' + f.pkg + '/' + parts3[0] + '$' + '$'.join(parts3[1:]) + ';'
                            if c2 in classes: cand = c2
                            else:
                                # nested class of a type in another package (e.g. Window.Callback imported)
                                suffix = '/' + parts3[0] + '$' + '$'.join(parts3[1:]) + ';'
                                hits2 = [k for k in classes if k.endswith(suffix)]
                                if hits2: cand = hits2[0]
                    elif nm.startswith('android.') or nm.startswith('java.'):
                        parts2 = nm.split('.')
                        cand = 'L' + '/'.join(parts2) + ';'
                        if cand not in classes and len(parts2) >= 3:
                            # try nested: package + Outer$Inner...
                            for k in range(len(parts2) - 1, 1, -1):
                                c2 = 'L' + '/'.join(parts2[:k]) + '/' + parts2[k].replace('$', '$')
                                c3 = 'L' + '/'.join(parts2[:k]) + '/' + '$'.join(parts2[k:]) + ';'
                                if c3 in classes:
                                    cand = c3; break
                    else:
                        for prefix in (f.pkg + '/' + nm, (info.parent[1:-1].rsplit('/',1)[0] + '/' + info.parent[1:-1].split('/')[-1] + '$' + nm) if info.parent else None):
                            if prefix and ('L' + prefix + ';') in classes:
                                cand = 'L' + prefix + ';'
                                break
                        if cand is None:
                            cand = 'L' + (f.pkg + '/' if f.pkg else '') + nm + ';'
                    if cand not in resolved:
                        resolved.append(cand)
                KT_SUPERS[d] = resolved
            methods = {}
            for mm in re.finditer(r'\bfun\s+(?:<[^>]*>\s*)?([A-Za-z_][A-Za-z0-9_]*)', body):
                i = mm.end(); j = body.find('(', i)
                if j < 0: continue
                k = j + 1; depth = 1; st = k
                while k < len(body) and depth > 0:
                    c = body[k]
                    if c == '(': depth += 1
                    elif c == ')': depth -= 1
                    k += 1
                ps = body[st:k-1].strip()
                parts = _split_top(ps) if ps else []
                nulls = []
                ptypes = []
                for part in parts:
                    t = part.split(':')[1].strip() if ':' in part else 'Any?'
                    nulls.append(t.endswith('?'))
                    pt = kt_simple_type(t)
                    pt = {"Int": "int", "Long": "long", "Float": "float", "Double": "double", "Boolean": "boolean", "Byte": "byte", "Short": "short", "Char": "char"}.get(pt, pt)
                    ptypes.append(pt)
                eol = body.find('\n', k)
                tail = body[k:eol if eol >= 0 else len(body)].strip()
                if tail.startswith(':'):
                    rt = tail[1:].split('=')[0].strip()
                    rnull = rt.endswith('?')
                else:
                    rnull = False
                methods[(mm.group(1), len(parts))] = (nulls, rnull, ptypes)
            KT_METHODS[d] = methods


def main():
    check_only = "--check" in sys.argv
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    apks = []
    for a in args:
        apks.extend(sorted(glob.glob(a)) if any(ch in a for ch in "*?[") else [a])
    if not apks:
        apks = sorted(glob.glob("/tmp/realapps/*.apk"))
    jar = aj.load_jar()
    JAR_GLOBAL.clear(); JAR_GLOBAL.update(jar)
    s = gs.summarize_static(apks)
    bc, bm, bf = gs.boot_defined()
    files, classes = load_sources()
    build_kt_hierarchy(files, classes, jar)
    gen, all_known, miss_m_by, miss_f_by = compute_plan(jar, s, bc, bm, bf, classes)
    print("generator: missing classes=%d methods=%d fields=%d; new classes (closure)=%d" % (
        len(s["missing_classes"]), len(s["missing_methods"]), len(s["missing_fields"]), len(gen)))
    if check_only:
        return 0

    # --- 1. edits to existing sources ---
    per_file = {}  # path -> list of (offset, text, order)
    order = 0
    for desc, ktcls in classes.items():
        cls_ins, comp_ins = gen_for_existing(desc, ktcls, jar, bc, gen, all_known, miss_m_by, miss_f_by, classes)
        if ktcls.body_start == ktcls.body_end and cls_ins:
            src = ktcls.file.src
            nl = src.find('\n', ktcls.start)
            if nl < 0:
                nl = len(src)
            per_file.setdefault(ktcls.file.path, []).append((nl, " {" + "".join(cls_ins) + "\n}", order)); order += 1
        else:
            for text in cls_ins:
                per_file.setdefault(ktcls.file.path, []).append((ktcls.body_end, text, order)); order += 1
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
            lines = [l[4:] if l.startswith("    ") else l for l in lines]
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
        for text in rendered[pkg]:
            if cur and cur_pkg != pkg:
                out_files.append((cur_pkg, cur)); cur = []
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
