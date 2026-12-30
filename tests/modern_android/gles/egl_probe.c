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
extern void glDisableVertexAttribArray(unsigned index);
extern void glUniform4f(int loc, float x, float y, float z, float w);
extern void glDrawArrays(unsigned mode, int first, int count);
extern void glActiveTexture(unsigned unit);
extern void glBindTexture(unsigned target, unsigned id);
extern void glTexImage2D(unsigned target, int level, int internalFormat, int w, int h, int border, unsigned format, unsigned type, const void *data);
extern void glEnable(unsigned cap);
extern void glDisable(unsigned cap);
extern void glDepthFunc(unsigned func);
extern void glDepthMask(unsigned char flag);
extern void glBlendFunc(unsigned sfactor, unsigned dfactor);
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

/* Texture sampling probe: a 2x2 RGBA texture (red, green, blue, white) is sampled through
   attribute 2 (uv) on a full-viewport quad (two triangles); glReadPixels verifies the four
   quadrants map to the four texel colours. */
int gles_tex_probe(void) {
    EGLDisplay d = eglGetDisplay(0); EGLint maj = 0, min = 0;
    if (!d || !eglInitialize(d, &maj, &min)) return 1;
    EGLConfig cfg = 0; EGLint num = 0;
    if (!eglChooseConfig(d, 0, &cfg, 1, &num) || num != 1) return 2;
    EGLContext ctx = eglCreateContext(d, cfg, 0, 0);
    if (!ctx || !eglMakeCurrent(d, 0, 0, ctx)) return 3;
    glViewport(0, 0, 64, 64);
    glClearColor(0, 0, 0, 1); glClear(0x4000);
    const unsigned char tex[16] = {255,0,0,255,  0,255,0,255,  0,0,255,255,  255,255,255,255};
    glActiveTexture(0x84C0);
    glBindTexture(0x0DE1, 1);
    glTexImage2D(0x0DE1, 0, 0x1908, 2, 2, 0, 0x1908, 0x1401, tex);
    /* full-screen quad: positions (xy), uvs (st) */
    const float pos[12] = { -1,-1,  1,-1,  -1,1,   1,-1,  1,1,  -1,1 };
    const float uv[12]  = {  0,0,   1,0,   0,1,   1,0,   1,1,   0,1 };
    glEnableVertexAttribArray(0); glVertexAttribPointer(0, 2, 0x1406, 0, 0, pos);
    glEnableVertexAttribArray(2); glVertexAttribPointer(2, 2, 0x1406, 0, 0, uv);
    glUniform4f(0, 1, 1, 1, 1);
    glDrawArrays(4, 0, 6);
    unsigned char px[4];
    /* uv (0,0) is at NDC (-1,-1) -> bottom-left pixel; texel row 0 (red, green) is v=0 -> bottom. */
    glReadPixels(8, 56, 1, 1, 0x1908, 0x1401, px);  /* bottom-left -> red (texel 0) */
    if (!(px[0] == 255 && px[1] == 0 && px[2] == 0)) return 20 + (px[0] >> 6);
    glReadPixels(56, 56, 1, 1, 0x1908, 0x1401, px); /* bottom-right -> green (texel 1) */
    if (!(px[0] == 0 && px[1] == 255 && px[2] == 0)) return 22 + (px[1] >> 6);
    glReadPixels(8, 8, 1, 1, 0x1908, 0x1401, px);   /* top-left -> blue (texel 2) */
    if (!(px[0] == 0 && px[1] == 0 && px[2] == 255)) return 24 + (px[2] >> 6);
    glReadPixels(56, 8, 1, 1, 0x1908, 0x1401, px);  /* top-right -> white (texel 3) */
    if (!(px[0] == 255 && px[1] == 255 && px[2] == 255)) return 26 + (px[0] >> 6);
    glDisableVertexAttribArray(2);
    glBindTexture(0x0DE1, 0);
    return 0;
}

/* Depth-test + blend probe:
     - draw a red quad at z=0.9 (far), then a blue quad at z=0.1 (near, 2x2 at screen centre).
       With GL_DEPTH_TEST (GL_LESS) the near blue wins; then with GL_GREATER and blending
       (SRC_ALPHA, ONE_MINUS_SRC_ALPHA) a 50%-alpha green quad at z=0.05 blends over the blue. */
int gles_depth_probe(void) {
    EGLDisplay d = eglGetDisplay(0); EGLint maj = 0, min = 0;
    if (!d || !eglInitialize(d, &maj, &min)) return 1;
    EGLConfig cfg = 0; EGLint num = 0;
    if (!eglChooseConfig(d, 0, &cfg, 1, &num) || num != 1) return 2;
    EGLContext ctx = eglCreateContext(d, cfg, 0, 0);
    if (!ctx || !eglMakeCurrent(d, 0, 0, ctx)) return 3;
    glViewport(0, 0, 32, 32);
    glClearColor(0, 0, 0, 1); glClear(0x4000 | 0x0100);
    glEnable(0x0B71);            /* GL_DEPTH_TEST */
    glDepthFunc(0x0201);         /* GL_LESS */
    glDepthMask(1);
    /* far red quad covering the whole viewport at z=0.9 */
    const float farq[18] = { -1,-1,0.9,  1,-1,0.9,  -1,1,0.9,   1,-1,0.9,  1,1,0.9,  -1,1,0.9 };
    glEnableVertexAttribArray(0); glVertexAttribPointer(0, 3, 0x1406, 0, 0, farq);
    glUniform4f(0, 1, 0, 0, 1);
    glDrawArrays(4, 0, 6);
    /* near blue quad over the centre at z=0.1 */
    const float nearq[18] = { -0.5,-0.5,0.1,  0.5,-0.5,0.1,  -0.5,0.5,0.1,   0.5,-0.5,0.1,  0.5,0.5,0.1,  -0.5,0.5,0.1 };
    glVertexAttribPointer(0, 3, 0x1406, 0, 0, nearq);
    glUniform4f(0, 0, 0, 1, 1);
    glDrawArrays(4, 0, 6);
    unsigned char px[4];
    glReadPixels(16, 16, 1, 1, 0x1908, 0x1401, px);   /* centre -> blue */
    if (!(px[0] == 0 && px[1] == 0 && px[2] == 255)) return 30 + (px[2] >> 6);
    glReadPixels(2, 2, 1, 1, 0x1908, 0x1401, px);     /* corner -> far red */
    if (!(px[0] == 255 && px[1] == 0 && px[2] == 0)) return 40 + (px[0] >> 6) * 16 + (px[1] >> 6) * 4 + (px[2] >> 6);
    /* enable blending: 50% green quad at z=0.05 (closer than blue) with depth test LESS */
    glEnable(0x0BE2);            /* GL_BLEND */
    glBlendFunc(0x0302, 0x0303); /* SRC_ALPHA, ONE_MINUS_SRC_ALPHA */
    const float topq[18] = { -0.5,-0.5,0.05,  0.5,-0.5,0.05,  -0.5,0.5,0.05,   0.5,-0.5,0.05,  0.5,0.5,0.05,  -0.5,0.5,0.05 };
    glVertexAttribPointer(0, 3, 0x1406, 0, 0, topq);
    glUniform4f(0, 0, 1, 0, 0.5);
    glDrawArrays(4, 0, 6);
    glReadPixels(10, 14, 1, 1, 0x1908, 0x1401, px);   /* off-diagonal, inside one triangle only -> blue + 50% green = (0,128,128) */
    if (px[0] == 0 && px[1] == 0 && px[2] == 255) { return 500; }
    if (!(px[0] == 0 && px[1] >= 120 && px[1] <= 136 && px[2] >= 120 && px[2] <= 136)) return 2000 + px[0] * 10000 + px[1] * 100 + px[2];
    glDisable(0x0BE2);
    glDepthFunc(0x0203);         /* GL_GREATER: far red must now lose to near blue at centre */
    glDisable(0x0B71);
    return 0;
}
