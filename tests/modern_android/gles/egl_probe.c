/* A6 EGL/GLES software layer probe: a .so that imports EGL/GLES entry points and exercises the
   andrebionic gles_impl software layer (EGL 1.4 state + GLES context object ids). */
#include <stdint.h>
typedef void *EGLDisplay; typedef void *EGLContext; typedef void *EGLSurface; typedef void *EGLConfig;
typedef uint32_t EGLint; typedef uint32_t EGLBoolean;
extern EGLDisplay eglGetDisplay(void *native);
extern EGLBoolean eglInitialize(EGLDisplay d, EGLint *maj, EGLint *min);
extern EGLBoolean eglChooseConfig(EGLDisplay d, const EGLint *attribs, EGLConfig *configs, EGLint size, EGLint *num);
extern EGLContext eglCreateContext(EGLDisplay d, EGLConfig c, EGLContext share, const EGLint *attribs);
extern EGLBoolean eglMakeCurrent(EGLDisplay d, EGLSurface draw, EGLSurface read, EGLContext ctx);
extern const char *glGetString(unsigned int name);
extern int glGetError(void);
extern void glClearColor(float r, float g, float b, float a);
extern void glClear(unsigned int mask);
extern unsigned int glCreateShader(unsigned int type);
extern unsigned int glCreateProgram(void);

int gles_probe(void) {
    EGLDisplay d = eglGetDisplay(0);
    if (!d) return 1;
    EGLint maj = 0, min = 0;
    if (!eglInitialize(d, &maj, &min)) return 2;
    if (maj != 1 || min != 4) return 3;
    EGLConfig cfg = 0; EGLint num = 0;
    if (!eglChooseConfig(d, 0, &cfg, 1, &num) || num != 1 || !cfg) return 4;
    EGLContext ctx = eglCreateContext(d, cfg, 0, 0);
    if (!ctx) return 5;
    if (!eglMakeCurrent(d, 0, 0, ctx)) return 6;
    const char *ver = glGetString(0x1F02);
    if (!ver || ver[0] != 'O') return 7;
    glClearColor(0.1f, 0.2f, 0.3f, 1.0f);
    glClear(0x4000);
    unsigned int s = glCreateShader(0x8B31);
    unsigned int p = glCreateProgram();
    if (!s || !p) return 8;
    if (glGetError() != 0) return 9;
    return 0;
}
