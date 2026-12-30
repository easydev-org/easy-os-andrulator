/* A2 JNI probe native library: built as a host .so and packed into the APK as
 * lib/x86_64/libjniprobe.so.  Uses raw JNINativeInterface slot indices (jni.h layout) rather
 * than redeclaring the struct. */
#include <stdint.h>
#include <stddef.h>

#ifndef JNIEXPORT
#define JNIEXPORT __attribute__((visibility("default")))
#define JNICALL
#endif

typedef void *jobject;
typedef void *jclass;
typedef void *jmethodID;
typedef void *jfieldID;
typedef int32_t jint;
typedef jint jsize;
typedef uint8_t jboolean;
typedef const struct JNINativeInterface_ **JNIEnv;
typedef struct JavaVM JavaVM;

/* slot indices from jni.h JNINativeInterface_ */
#define S_FINDCLASS 6
#define S_GETOBJECTCLASS 31
#define S_GETMETHODID 33
#define S_CALLINTMETHOD 49
#define S_CALLVOIDMETHOD 61
#define S_THROWNEW 14
#define S_NEWSTRINGUTF 167
#define S_GETSTRINGUTFCHARS 169
#define S_RELEASESTRINGUTFCHARS 170
#define S_GETARRAYLENGTH 171
#define S_NEWBYTEARRAY 176
#define S_GETBYTEARRAYELEMENTS 184
#define S_RELEASEBYTEARRAYELEMENTS 192
#define S_SETBYTEARRAYREGION 208
#define S_REGISTERNATIVES 215

static void *fn(JNIEnv *env, int slot) { return ((void **)(*env))[slot]; }

static jclass g_cls = 0;

JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM *vm, void *reserved) {
    (void)reserved;
    void **v = *(void ***)vm;
    typedef jint (*get_env_fn)(JavaVM *, JNIEnv **, jint);
    get_env_fn get_env = (get_env_fn)v[6];
    JNIEnv *env = 0;
    if (get_env(vm, &env, 0x00010006) == 0 && env) {
        g_cls = (jclass)((void *(*)(JNIEnv *, const char *))fn(env, S_FINDCLASS))(env, "app/jni/MainActivity");
    }
    return 0x00010006;
}

JNIEXPORT jint JNICALL JNI_OnUnload(JavaVM *vm, void *reserved) { (void)vm; (void)reserved; return 0; }

static int g_registered = 0;
static jint reg_add(JNIEnv *env, jobject thiz, jint a, jint b) { (void)env; (void)thiz; return a + b; }
JNIEXPORT jint JNICALL Java_app_jni_MainActivity_nativeAdd(JNIEnv *env, jobject self, jint a, jint b) {
    /* instance native: second arg is `this`; RegisterNatives wants the jclass */
    if (!g_registered && self) {
        g_registered = 1;
        jclass cls = (jclass)((void *(*)(JNIEnv *, jobject))fn(env, S_GETOBJECTCLASS))(env, self);
        struct { const char *name; const char *sig; void *fn; } methods[1];
        methods[0].name = "registeredAdd"; methods[0].sig = "(II)I"; methods[0].fn = (void *)reg_add;
        ((jint (*)(JNIEnv *, jclass, const void *, jint))fn(env, S_REGISTERNATIVES))(env, cls, methods, 1);
    }
    return a + b;
}

JNIEXPORT jobject JNICALL Java_app_jni_MainActivity_nativeGreet(JNIEnv *env, jclass cls, jobject s) {
    (void)cls;
    const char *u = ((const char *(*)(JNIEnv *, jobject, jboolean *))fn(env, S_GETSTRINGUTFCHARS))(env, s, 0);
    char buf[128];
    int n = 0;
    const char *p = "hello ";
    while (p[n]) { buf[n] = p[n]; n++; }
    for (int i = 0; u && u[i] && n < 120; i++) buf[n++] = u[i];
    buf[n] = 0;
    ((void (*)(JNIEnv *, jobject, const char *))fn(env, S_RELEASESTRINGUTFCHARS))(env, s, u);
    return ((jobject (*)(JNIEnv *, const char *))fn(env, S_NEWSTRINGUTF))(env, buf);
}

JNIEXPORT jint JNICALL Java_app_jni_MainActivity_callbackImpl(JNIEnv *env, jclass cls, jobject self) {
    (void)cls;
    jclass c = (jclass)((void *(*)(JNIEnv *, jobject))fn(env, S_GETOBJECTCLASS))(env, self);
    jmethodID setter = ((void *(*)(JNIEnv *, jclass, const char *, const char *))fn(env, S_GETMETHODID))(env, c, "setCbValue", "(I)V");
    ((void (*)(JNIEnv *, jobject, jmethodID, ...))fn(env, S_CALLVOIDMETHOD))(env, self, setter, (jint)55);
    jmethodID getter = ((void *(*)(JNIEnv *, jclass, const char *, const char *))fn(env, S_GETMETHODID))(env, c, "getCbValue", "()I");
    return ((jint (*)(JNIEnv *, jobject, jmethodID, ...))fn(env, S_CALLINTMETHOD))(env, self, getter);
}

JNIEXPORT void JNICALL Java_app_jni_MainActivity_notifyImpl(JNIEnv *env, jclass cls, jobject self, jobject s) {
    (void)cls;
    jclass c = (jclass)((void *(*)(JNIEnv *, jobject))fn(env, S_GETOBJECTCLASS))(env, self);
    jmethodID mid = ((void *(*)(JNIEnv *, jclass, const char *, const char *))fn(env, S_GETMETHODID))(env, c, "onNotify", "(Ljava/lang/String;)V");
    ((void (*)(JNIEnv *, jobject, jmethodID, ...))fn(env, S_CALLVOIDMETHOD))(env, self, mid, s);
}

JNIEXPORT jobject JNICALL Java_app_jni_MainActivity_throwFromNative(JNIEnv *env, jclass cls) {
    (void)cls;
    jclass ex = (jclass)((void *(*)(JNIEnv *, const char *))fn(env, S_FINDCLASS))(env, "java/lang/IllegalArgumentException");
    ((jint (*)(JNIEnv *, jclass, const char *))fn(env, S_THROWNEW))(env, ex, "boom");
    return 0;
}

JNIEXPORT jobject JNICALL Java_app_jni_MainActivity_doubleBytes(JNIEnv *env, jclass cls, jobject arr) {
    (void)cls;
    jsize n = ((jsize (*)(JNIEnv *, void *))fn(env, S_GETARRAYLENGTH))(env, arr);
    signed char *elems = ((signed char *(*)(JNIEnv *, void *, jboolean *))fn(env, S_GETBYTEARRAYELEMENTS))(env, arr, 0);
    jobject out = ((jobject (*)(JNIEnv *, jsize))fn(env, S_NEWBYTEARRAY))(env, n);
    for (int i = 0; i < n; i++) elems[i] = (signed char)(elems[i] * 2);
    ((void (*)(JNIEnv *, void *, jsize, jsize, const void *))fn(env, S_SETBYTEARRAYREGION))(env, out, 0, n, elems);
    ((void (*)(JNIEnv *, void *, jint *, jint))fn(env, S_RELEASEBYTEARRAYELEMENTS))(env, arr, (jint *)elems, 0);
    return out;
}

