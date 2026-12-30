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
extern void glReadPixels(int x, int y, int w, int h, unsigned fmt, unsigned ty, void *data);
extern void glViewport(int x, int y, int w, int h);
extern void glVertexAttribPointer(unsigned index, int size, unsigned ty, unsigned char normalized, int stride, const void *ptr);
extern void glEnableVertexAttribArray(unsigned index);
extern void glUniform4f(int loc, float x, float y, float z, float w);
extern void glDrawArrays(unsigned mode, int first, int count);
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
    glViewport(0, 0, 64, 32);
    glClearColor(1.0f, 0.0f, 0.0f, 1.0f);
    glClear(0x4000);
    unsigned char px[4] = {0, 0, 0, 0};
    glReadPixels(0, 0, 1, 1, 0x1908, 0x1401, px);
    if (px[0] != 255 || px[1] != 0 || px[2] != 0 || px[3] != 255) return 10;
    unsigned int s = glCreateShader(0x8B31);
    unsigned int p = glCreateProgram();
    if (!s || !p) return 8;
    if (glGetError() != 0) return 9;
    return 0;
}

/* Software rasteriser probe: clear to black, draw a red triangle covering the centre of a 64x32
   viewport using glVertexAttribPointer + glUniform4f + glDrawArrays(GL_TRIANGLES), then verify
   with glReadPixels: a centre pixel is red ([255,0,0,255]) and a corner pixel stays black. */
int gles_draw_probe(void) {
    EGLDisplay d = eglGetDisplay(0);
    EGLint maj = 0, min = 0;
    if (!d || !eglInitialize(d, &maj, &min)) return 1;
    EGLConfig cfg = 0; EGLint num = 0;
    if (!eglChooseConfig(d, 0, &cfg, 1, &num) || num != 1) return 2;
    EGLContext ctx = eglCreateContext(d, cfg, 0, 0);
    if (!ctx || !eglMakeCurrent(d, 0, 0, ctx)) return 3;
    glViewport(0, 0, 64, 32);
    glClearColor(0.0f, 0.0f, 0.0f, 1.0f);
    glClear(0x4000);
    /* NDC triangle: apex at top centre, base across the middle-lower area */
    const float verts[6] = { 0.0f, 0.9f,  -0.9f, -0.9f,  0.9f, -0.9f };
    glEnableVertexAttribArray(0);
    glVertexAttribPointer(0, 2, 0x1406 /* GL_FLOAT */, 0, 0, verts);
    glUniform4f(0, 1.0f, 0.0f, 0.0f, 1.0f);
    glDrawArrays(4 /* GL_TRIANGLES */, 0, 3);
    unsigned char centre[4] = {0,0,0,0}, corner[4] = {0,0,0,0};
    glReadPixels(32, 22, 1, 1, 0x1908, 0x1401, centre);
    glReadPixels(0, 0, 1, 1, 0x1908, 0x1401, corner);
    if (centre[0] != 255 || centre[1] != 0 || centre[2] != 0 || centre[3] != 255) return 10 + (centre[0] >> 6);
    if (corner[0] != 0 || corner[1] != 0 || corner[2] != 0) return 12;
    return 0;
}
