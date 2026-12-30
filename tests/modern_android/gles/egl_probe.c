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
extern unsigned glCreateShader(unsigned ty);
extern void glShaderSource(unsigned shader, int count, const char *const *strings, const int *lengths);
extern void glCompileShader(unsigned shader);
extern void glGetShaderiv(unsigned shader, unsigned pname, int *out);
extern unsigned glCreateProgram(void);
extern void glAttachShader(unsigned prog, unsigned shader);
extern void glBindAttribLocation(unsigned prog, unsigned index, const char *name);
extern void glLinkProgram(unsigned prog);
extern void glGetProgramiv(unsigned prog, unsigned pname, int *out);
extern void glUseProgram(unsigned prog);
extern int glGetUniformLocation(unsigned prog, const char *name);
extern int glGetAttribLocation(unsigned prog, const char *name);
extern void glUniform3f(int loc, float x, float y, float z);
extern void glUniform1f(int loc, float x);
extern void glUniformMatrix4fv(int loc, int count, unsigned char transpose, const float *v);
extern void glTexParameteri(unsigned target, unsigned pname, int param);
extern void glUniform4fv(int loc, int count, const float *v);
extern void glUniform1i(int loc, int x);
extern void glUniform1iv(int loc, int count, const int *v);
extern void glUniform4f(int loc, float x, float y, float z, float w);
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

/* GLSL shader probe: compile a real vertex shader (gl_Position = vec4(a_position, 0.0, 1.0)) and
   fragment shader (gl_FragColor = vec4(u_color, 1.0) * 0.5 + vec4(0.0, 0.25, 0.0, 0.0) - ...),
   link, bind attribute location "a_position" -> 0, set uniforms via glGetUniformLocation, draw a
   quad and verify the shaded colours via glReadPixels. */
int gles_shader_probe(void) {
    EGLDisplay d = eglGetDisplay(0); EGLint maj = 0, min = 0;
    if (!d || !eglInitialize(d, &maj, &min)) return 1;
    EGLConfig cfg = 0; EGLint num = 0;
    if (!eglChooseConfig(d, 0, &cfg, 1, &num) || num != 1) return 2;
    EGLContext ctx = eglCreateContext(d, cfg, 0, 0);
    if (!ctx || !eglMakeCurrent(d, 0, 0, ctx)) return 3;
    glViewport(0, 0, 32, 32);
    glClearColor(0, 0, 0, 1); glClear(0x4000);
    const char *vs_src =
        "#version 100\n"
        "attribute vec2 a_position;\n"
        "uniform float u_scale;\n"
        "void main() {\n"
        "  gl_Position = vec4(a_position * u_scale, 0.0, 1.0);\n"
        "}\n";
    const char *fs_src =
        "#version 100\n"
        "precision mediump float;\n"
        "uniform vec3 u_color;\n"
        "void main() {\n"
        "  gl_FragColor = vec4(u_color * 0.5 + vec3(0.0, 0.25, 0.0), 1.0);\n"
        "}\n";
    unsigned vs = glCreateShader(0x8B31);
    glShaderSource(vs, 1, &vs_src, 0); glCompileShader(vs);
    int ok = 0; glGetShaderiv(vs, 0x8B81, &ok);
    if (!ok) return 10;
    unsigned fs = glCreateShader(0x8B30);
    glShaderSource(fs, 1, &fs_src, 0); glCompileShader(fs);
    glGetShaderiv(fs, 0x8B81, &ok);
    if (!ok) return 11;
    unsigned prog = glCreateProgram();
    glAttachShader(prog, vs); glAttachShader(prog, fs);
    glBindAttribLocation(prog, 0, "a_position");
    glLinkProgram(prog);
    glGetProgramiv(prog, 0x8B82, &ok);
    if (!ok) return 12;
    glUseProgram(prog);
    int locColor = glGetUniformLocation(prog, "u_color");
    int locScale = glGetUniformLocation(prog, "u_scale");
    int locPos = glGetAttribLocation(prog, "a_position");
    if (locColor < 0 || locScale < 0 || locPos != 0) return 13;
    glUniform3f(locColor, 0.6f, 0.4f, 1.0f);   /* -> r=0.3 g=0.45 b=0.5 => (77,115,128) */
    glUniform1f(locScale, 0.5f);               /* quad covers the centre half (px 8..24) */
    const float quad[6] = { -1,-1,  1,-1,  -1,1 }; /* one big triangle through 3 corners */
    const float quad2[6] = { 1,-1,  1,1,  -1,1 };
    glEnableVertexAttribArray(0);
    glVertexAttribPointer(0, 2, 0x1406, 0, 0, quad);
    glDrawArrays(4, 0, 3);
    glVertexAttribPointer(0, 2, 0x1406, 0, 0, quad2);
    glDrawArrays(4, 0, 3);
    unsigned char px[4];
    glReadPixels(16, 16, 1, 1, 0x1908, 0x1401, px);
    if (!(px[0] >= 70 && px[0] <= 84 && px[1] >= 108 && px[1] <= 122 && px[2] >= 121 && px[2] <= 135)) return 20 + (px[0] >> 6) + (px[1] >> 6) * 3 + (px[2] >> 6) * 9;
    /* outside the scaled quad (corner 2,2) must stay black (clear colour) */
    glReadPixels(2, 2, 1, 1, 0x1908, 0x1401, px);
    if (!(px[0] == 0 && px[1] == 0 && px[2] == 0)) return 40 + (px[0] >> 6) + (px[1] >> 6) * 3;
    glUseProgram(0);
    return 0;
}

/* GLSL functions / loops / mat4 probe: a vertex shader with a helper function, a for loop and a
   mat4 uniform; a fragment shader with a loop accumulating into a colour. */
int gles_func_probe(void) {
    EGLDisplay d = eglGetDisplay(0); EGLint maj = 0, min = 0;
    if (!d || !eglInitialize(d, &maj, &min)) return 1;
    EGLConfig cfg = 0; EGLint num = 0;
    if (!eglChooseConfig(d, 0, &cfg, 1, &num) || num != 1) return 2;
    EGLContext ctx = eglCreateContext(d, cfg, 0, 0);
    if (!ctx || !eglMakeCurrent(d, 0, 0, ctx)) return 3;
    glViewport(0, 0, 32, 32);
    glClearColor(0, 0, 0, 1); glClear(0x4000);
    const char *vs_src =
        "#version 100\n"
        "attribute vec2 a_position;\n"
        "uniform mat4 u_mvp;\n"
        "vec4 toHom(vec2 p) {\n"
        "  vec4 v = vec4(p, 0.0, 1.0);\n"
        "  v.x = v.x * 0.5 + 0.0;\n"
        "  return v;\n"
        "}\n"
        "void main() {\n"
        "  vec4 acc = vec4(0.0, 0.0, 0.0, 0.0);\n"
        "  for (int i = 0; i < 4; i++) { acc = acc + vec4(0.25, 0.0, 0.0, 0.0); }\n"
        "  vec4 p = toHom(a_position);\n"
        "  p.x = p.x * acc.x;\n"
        "  gl_Position = u_mvp * p;\n"
        "}\n";
    const char *fs_src =
        "#version 100\n"
        "precision mediump float;\n"
        "uniform vec3 u_color;\n"
        "void main() {\n"
        "  vec3 c = vec3(0.0, 0.0, 0.0);\n"
        "  for (int i = 0; i < 4; i++) { c = c + u_color * 0.25; }\n"
        "  gl_FragColor = vec4(c, 1.0);\n"
        "}\n";
    unsigned vs = glCreateShader(0x8B31);
    glShaderSource(vs, 1, &vs_src, 0); glCompileShader(vs);
    unsigned fs = glCreateShader(0x8B30);
    glShaderSource(fs, 1, &fs_src, 0); glCompileShader(fs);
    unsigned prog = glCreateProgram();
    glAttachShader(prog, vs); glAttachShader(prog, fs);
    glBindAttribLocation(prog, 0, "a_position");
    glLinkProgram(prog);
    int ok = 0; glGetProgramiv(prog, 0x8B82, &ok);
    if (!ok) return 10;
    glUseProgram(prog);
    int locColor = glGetUniformLocation(prog, "u_color");
    int locMvp = glGetUniformLocation(prog, "u_mvp");
    if (locColor < 0 || locMvp < 0) return 11;
    glUniform3f(locColor, 0.8f, 0.4f, 1.0f);      /* loop -> c = (0.8,0.4,1.0) -> (204,102,255) */
    /* mat4 scale 0.5 -> quad of NDC [-1,1] scaled to [-0.5,0.5], and vs helper keeps p.x*0.25? */
    const float mvp[16] = {0.5f,0,0,0, 0,0.5f,0,0, 0,0,1,0, 0,0,0,1};
    glUniformMatrix4fv(locMvp, 1, 0, mvp);
    const float quad[12] = { -1,-1,  1,-1,  -1,1,   1,-1,  1,1,  -1,1 };
    glEnableVertexAttribArray(0);
    glVertexAttribPointer(0, 2, 0x1406, 0, 0, quad);
    glDrawArrays(4, 0, 6);
    unsigned char px[4];
    glReadPixels(16, 16, 1, 1, 0x1908, 0x1401, px);
    if (!(px[0] >= 198 && px[0] <= 210 && px[1] >= 96 && px[1] <= 108 && px[2] >= 249 && px[2] <= 255)) return 20 + (px[0] >> 6) + (px[1] >> 6) * 3 + (px[2] >> 6) * 9;
    glReadPixels(2, 2, 1, 1, 0x1908, 0x1401, px);
    if (!(px[0] == 0 && px[1] == 0 && px[2] == 0)) return 40 + (px[0] >> 6);
    glUseProgram(0);
    return 0;
}

/* GLSL arrays / struct / sampler2D probe:
     - uniform vec4 u_colors[3] (set with glUniform4fv(loc,3,...)), indexed by a loop variable;
     - struct Color { vec4 c; vec4 d; }; local struct variable c with field assignment;
     - uniform sampler2D s_tex bound to texture unit 1 (glActiveTexture(TEXTURE1), glUniform1i(loc,1)),
       sampled via texture2D(s_tex, v_uv). */
int gles_array_probe(void) {
    EGLDisplay d = eglGetDisplay(0); EGLint maj = 0, min = 0;
    if (!d || !eglInitialize(d, &maj, &min)) return 1;
    EGLConfig cfg = 0; EGLint num = 0;
    if (!eglChooseConfig(d, 0, &cfg, 1, &num) || num != 1) return 2;
    EGLContext ctx = eglCreateContext(d, cfg, 0, 0);
    if (!ctx || !eglMakeCurrent(d, 0, 0, ctx)) return 3;
    glViewport(0, 0, 32, 32);
    glClearColor(0, 0, 0, 1); glClear(0x4000);
    /* texture on unit 1: 2x2 (red, green, blue, white) */
    const unsigned char tex[16] = {255,0,0,255,  0,255,0,255,  0,0,255,255,  255,255,255,255};
    glActiveTexture(0x84C1);
    glBindTexture(0x0DE1, 1);
    glTexImage2D(0x0DE1, 0, 0x1908, 2, 2, 0, 0x1908, 0x1401, tex);
    const char *vs_src =
        "#version 100\n"
        "attribute vec2 a_position;\n"
        "attribute vec2 a_texcoord;\n"
        "varying vec2 v_uv;\n"
        "void main() {\n"
        "  v_uv = a_texcoord;\n"
        "  gl_Position = vec4(a_position, 0.0, 1.0);\n"
        "}\n";
    const char *fs_src =
        "#version 100\n"
        "precision mediump float;\n"
        "varying vec2 v_uv;\n"
        "uniform vec4 u_colors[3];\n"
        "uniform sampler2D s_tex;\n"
        "struct Color { vec4 c; vec4 d; };\n"
        "void main() {\n"
        "  Color col;\n"
        "  col.c = u_colors[0];\n"
        "  col.d = u_colors[1];\n"
        "  vec4 sum = vec4(0.0, 0.0, 0.0, 0.0);\n"
        "  for (int i = 0; i < 3; i++) { sum = sum + u_colors[i]; }\n"
        "  vec4 tx = texture2D(s_tex, v_uv);\n"
        "  gl_FragColor = vec4((sum.xyz / 3.0) * 0.5 + col.c.xyz * 0.5 + tx.xyz * 0.25, 1.0);\n"
        "}\n";
    unsigned vs = glCreateShader(0x8B31); glShaderSource(vs, 1, &vs_src, 0); glCompileShader(vs);
    unsigned fs = glCreateShader(0x8B30); glShaderSource(fs, 1, &fs_src, 0); glCompileShader(fs);
    unsigned prog = glCreateProgram();
    glAttachShader(prog, vs); glAttachShader(prog, fs);
    glBindAttribLocation(prog, 0, "a_position"); glBindAttribLocation(prog, 1, "a_texcoord");
    glLinkProgram(prog);
    int ok = 0; glGetProgramiv(prog, 0x8B82, &ok);
    if (!ok) return 10;
    glUseProgram(prog);
    int locColors = glGetUniformLocation(prog, "u_colors");
    int locTex = glGetUniformLocation(prog, "s_tex");
    if (locColors < 0 || locTex < 0) return 11;
    /* u_colors = [ (0.4,0.0,0.0,1), (0.0,0.4,0.0,1), (0.0,0.0,0.4,1) ] -> avg (0.1333,0.1333,0.1333) */
    const float cols[12] = {0.4f,0.0f,0.0f,1.0f,  0.0f,0.4f,0.0f,1.0f,  0.0f,0.0f,0.4f,1.0f};
    glUniform4fv(locColors, 3, cols);
    glUniform1i(locTex, 1);  /* sampler uses texture unit 1 */
    /* quad with uv */
    const float pos[12] = { -1,-1,  1,-1,  -1,1,   1,-1,  1,1,  -1,1 };
    const float uv[12]  = {  0,0,   1,0,   0,1,   1,0,   1,1,   0,1 };
    glEnableVertexAttribArray(0); glVertexAttribPointer(0, 2, 0x1406, 0, 0, pos);
    glEnableVertexAttribArray(1); glVertexAttribPointer(1, 2, 0x1406, 0, 0, uv);
    glDrawArrays(4, 0, 6);
    unsigned char px[4];
    /* sanity: verify the texture unit 1 sample and the array-derived colour separately by
       reading the bottom-left pixel, which should be dominated by red (texel 0) + red col.c */
    glReadPixels(4, 28, 1, 1, 0x1908, 0x1401, px);
    if (!(px[0] >= 100 && px[0] <= 180 && px[1] >= 5 && px[1] <= 40 && px[2] >= 5 && px[2] <= 40)) return -1 - (px[0] << 16) - (px[1] << 8) - px[2];
    /* bottom-right pixel: texel(1,0)=green -> green channel must exceed red there, and be > blue */
    glReadPixels(28, 28, 1, 1, 0x1908, 0x1401, px);
    if (!(px[1] > px[0] && px[1] > px[2] && px[1] >= 25)) return -2 - (px[0] << 16) - (px[1] << 8) - px[2];
    glUseProgram(0);
    return 0;
}

/* Bilinear (GL_LINEAR) probe: 2x2 texture (red, green / blue, white) sampled with texture2D at
   the viewport centre.  GL_LINEAR at uv ~ (0.5,0.5) averages the four texels -> (128,128,128).
   Tested on an off-diagonal pixel (12,12) of a 32x32 viewport: uv=(0.39,0.39), bilinear texel =
   (0.595,0.281,0.281) -> (152,72,72).  The same shader with GL_NEAREST (before glTexParameteri)
   returns a pure texel colour instead. */
int gles_bilinear_probe(void) {
    EGLDisplay d = eglGetDisplay(0); EGLint maj = 0, min = 0;
    if (!d || !eglInitialize(d, &maj, &min)) return 1;
    EGLConfig cfg = 0; EGLint num = 0;
    if (!eglChooseConfig(d, 0, &cfg, 1, &num) || num != 1) return 2;
    EGLContext ctx = eglCreateContext(d, cfg, 0, 0);
    if (!ctx || !eglMakeCurrent(d, 0, 0, ctx)) return 3;
    glViewport(0, 0, 32, 32);
    glClearColor(0, 0, 0, 1); glClear(0x4000);
    const unsigned char tex[16] = {255,0,0,255,  0,255,0,255,  0,0,255,255,  255,255,255,255};
    glActiveTexture(0x84C0);
    glBindTexture(0x0DE1, 1);
    glTexImage2D(0x0DE1, 0, 0x1908, 2, 2, 0, 0x1908, 0x1401, tex);
    glTexParameteri(0x0DE1, 0x2800, 0x2600);  /* MAG = NEAREST */
    glTexParameteri(0x0DE1, 0x2801, 0x2600);  /* MIN = NEAREST */
    const char *vs_src =
        "#version 100\n"
        "attribute vec2 a_position;\n"
        "attribute vec2 a_texcoord;\n"
        "varying vec2 v_uv;\n"
        "void main() { v_uv = a_texcoord; gl_Position = vec4(a_position, 0.0, 1.0); }\n";
    const char *fs_src =
        "#version 100\n"
        "precision mediump float;\n"
        "varying vec2 v_uv;\n"
        "uniform sampler2D s_tex;\n"
        "void main() { gl_FragColor = texture2D(s_tex, v_uv); }\n";
    unsigned vs = glCreateShader(0x8B31); glShaderSource(vs, 1, &vs_src, 0); glCompileShader(vs);
    unsigned fs = glCreateShader(0x8B30); glShaderSource(fs, 1, &fs_src, 0); glCompileShader(fs);
    unsigned prog = glCreateProgram();
    glAttachShader(prog, vs); glAttachShader(prog, fs);
    glBindAttribLocation(prog, 0, "a_position"); glBindAttribLocation(prog, 1, "a_texcoord");
    glLinkProgram(prog);
    int ok = 0; glGetProgramiv(prog, 0x8B82, &ok);
    if (!ok) return 10;
    glUseProgram(prog);
    int locTex = glGetUniformLocation(prog, "s_tex");
    if (locTex < 0) return 11;
    glUniform1i(locTex, 0);   /* sampler uses texture unit 0 */
    const float pos[12] = { -1,-1,  1,-1,  -1,1,   1,-1,  1,1,  -1,1 };
    const float uv[12]  = {  0,0,   1,0,   0,1,   1,0,   1,1,   0,1 };
    glEnableVertexAttribArray(0); glVertexAttribPointer(0, 2, 0x1406, 0, 0, pos);
    glEnableVertexAttribArray(1); glVertexAttribPointer(1, 2, 0x1406, 0, 0, uv);
    glDrawArrays(4, 0, 6);
    unsigned char px[4];
    /* NEAREST: pixel (15,16) -> uv (0.484,0.484) -> texel (0,0) = red */
    glReadPixels(15, 16, 1, 1, 0x1908, 0x1401, px);
    if (!(px[0] >= 248 && px[1] <= 8 && px[2] <= 8)) return 900000 + px[0] * 10000 + px[1] * 100 + px[2];
    /* GL_LINEAR: same pixel -> bilinear blend (0.502,0.469,0.469) -> (128,120,120) */
    glTexParameteri(0x0DE1, 0x2800, 0x2601);
    glTexParameteri(0x0DE1, 0x2801, 0x2601);
    glDrawArrays(4, 0, 6);
    glReadPixels(15, 16, 1, 1, 0x1908, 0x1401, px);
    if (!(px[0] >= 120 && px[0] <= 136 && px[1] >= 112 && px[1] <= 128 && px[2] >= 112 && px[2] <= 128)) return 900000 + px[0] * 10000 + px[1] * 100 + px[2];
    glUseProgram(0);
    return 0;
}

/* mat4*mat4 probe: two mat4 uniforms combined with `mat4 m = u_a * u_b;` and then applied to a
   vec4 (`m * vec4(1.0, 0.0, 0.0, 1.0)`) — verifies the product is stored as a usable matrix. */
int gles_matmul_probe(void) {
    EGLDisplay d = eglGetDisplay(0); EGLint maj = 0, min = 0;
    if (!d || !eglInitialize(d, &maj, &min)) return 1;
    EGLConfig cfg = 0; EGLint num = 0;
    if (!eglChooseConfig(d, 0, &cfg, 1, &num) || num != 1) return 2;
    EGLContext ctx = eglCreateContext(d, cfg, 0, 0);
    if (!ctx || !eglMakeCurrent(d, 0, 0, ctx)) return 3;
    glViewport(0, 0, 32, 32);
    glClearColor(0, 0, 0, 1); glClear(0x4000);
    const char *vs_src =
        "#version 100\n"
        "attribute vec2 a_position;\n"
        "uniform mat4 u_a;\n"
        "uniform mat4 u_b;\n"
        "uniform vec4 u_color;\n"
        "void main() {\n"
        "  vec4 p = vec4(a_position, 0.0, 1.0);\n"
        "  gl_Position = p;\n"
        "}\n";
    const char *fs_src =
        "#version 100\n"
        "precision mediump float;\n"
        "uniform mat4 u_a;\n"
        "uniform mat4 u_b;\n"
        "uniform vec4 u_color;\n"
        "void main() {\n"
        "  mat4 m = u_a * u_b;\n"
        "  vec4 v = m * vec4(1.0, 0.0, 0.0, 1.0);\n"
        "  gl_FragColor = vec4(u_color.xyz * v.x + vec3(0.0, v.y, v.z), 1.0);\n"
        "}\n";
    unsigned vs = glCreateShader(0x8B31); glShaderSource(vs, 1, &vs_src, 0); glCompileShader(vs);
    unsigned fs = glCreateShader(0x8B30); glShaderSource(fs, 1, &fs_src, 0); glCompileShader(fs);
    unsigned prog = glCreateProgram();
    glAttachShader(prog, vs); glAttachShader(prog, fs);
    glBindAttribLocation(prog, 0, "a_position");
    glLinkProgram(prog);
    int ok = 0; glGetProgramiv(prog, 0x8B82, &ok);
    if (!ok) return 10;
    glUseProgram(prog);
    int la = glGetUniformLocation(prog, "u_a");
    int lb = glGetUniformLocation(prog, "u_b");
    int lc = glGetUniformLocation(prog, "u_color");
    if (la < 0 || lb < 0 || lc < 0) return 11;
    /* u_a: scale x by 0.5, y by 2, z by 1; u_b: translate x +0.25 (column-major 4x4) */
    const float ma[16] = {0.5f,0,0,0,  0,2.0f,0,0,  0,0,1,0,  0,0,0,1};
    const float mb[16] = {1,0,0,0,  0,1,0,0,  0,0,1,0,  0.25f,0,0,1};
    glUniformMatrix4fv(la, 1, 0, ma);
    glUniformMatrix4fv(lb, 1, 0, mb);
    glUniform4f(lc, 1.0f, 0.0f, 0.0f, 1.0f);
    const float pos[12] = { -1,-1,  1,-1,  -1,1,   1,-1,  1,1,  -1,1 };
    glEnableVertexAttribArray(0); glVertexAttribPointer(0, 2, 0x1406, 0, 0, pos);
    glDrawArrays(4, 0, 6);
    unsigned char px[4];
    glReadPixels(16, 16, 1, 1, 0x1908, 0x1401, px);
    /* m = u_a * u_b: column0 = u_a * (1,0,0,0) = (0.5,0,0,0); column3 = u_a * (0.25,0,0,1) = (0.125,0,0,1)
       v = m * (1,0,0,1) = (0.625, 0, 0, 1) -> colour = u_color * 0.625 = (0.625,0,0) = (159,0,0) */
    if (!(px[0] >= 153 && px[0] <= 165 && px[1] <= 8 && px[2] <= 8)) return 20 + (px[0] >> 6);
    glUseProgram(0);
    return 0;
}

/* Sampler-array probe: uniform sampler2D s_tex[2]; bound to units 0 and 1 with glUniform1iv,
   then both samplers sampled in one fragment shader. */
int gles_sampler_array_probe(void) {
    EGLDisplay d = eglGetDisplay(0); EGLint maj = 0, min = 0;
    if (!d || !eglInitialize(d, &maj, &min)) return 1;
    EGLConfig cfg = 0; EGLint num = 0;
    if (!eglChooseConfig(d, 0, &cfg, 1, &num) || num != 1) return 2;
    EGLContext ctx = eglCreateContext(d, cfg, 0, 0);
    if (!ctx || !eglMakeCurrent(d, 0, 0, ctx)) return 3;
    glViewport(0, 0, 32, 32);
    glClearColor(0, 0, 0, 1); glClear(0x4000);
    const unsigned char red[4]  = {255, 0, 0, 255};
    const unsigned char blue[4] = {0, 0, 255, 255};
    glActiveTexture(0x84C0); glBindTexture(0x0DE1, 1); glTexImage2D(0x0DE1, 0, 0x1908, 1, 1, 0, 0x1908, 0x1401, red);
    glActiveTexture(0x84C1); glBindTexture(0x0DE1, 2); glTexImage2D(0x0DE1, 0, 0x1908, 1, 1, 0, 0x1908, 0x1401, blue);
    const char *vs_src =
        "#version 100\n"
        "attribute vec2 a_position;\n"
        "attribute vec2 a_texcoord;\n"
        "varying vec2 v_uv;\n"
        "void main() { v_uv = a_texcoord; gl_Position = vec4(a_position, 0.0, 1.0); }\n";
    const char *fs_src =
        "#version 100\n"
        "precision mediump float;\n"
        "varying vec2 v_uv;\n"
        "uniform sampler2D s_tex[2];\n"
        "void main() {\n"
        "  vec4 a = texture2D(s_tex[0], v_uv);\n"
        "  vec4 b = texture2D(s_tex[1], v_uv);\n"
        "  gl_FragColor = vec4(a.x, b.z, a.x * b.z, 1.0);\n"
        "}\n";
    unsigned vs = glCreateShader(0x8B31); glShaderSource(vs, 1, &vs_src, 0); glCompileShader(vs);
    unsigned fs = glCreateShader(0x8B30); glShaderSource(fs, 1, &fs_src, 0); glCompileShader(fs);
    unsigned prog = glCreateProgram();
    glAttachShader(prog, vs); glAttachShader(prog, fs);
    glBindAttribLocation(prog, 0, "a_position"); glBindAttribLocation(prog, 1, "a_texcoord");
    glLinkProgram(prog);
    int ok = 0; glGetProgramiv(prog, 0x8B82, &ok);
    if (!ok) return 10;
    glUseProgram(prog);
    int ls = glGetUniformLocation(prog, "s_tex");
    if (ls < 0) return 11;
    int units[2] = {0, 1};
    glUniform1iv(ls, 2, units);
    const float pos[12] = { -1,-1,  1,-1,  -1,1,   1,-1,  1,1,  -1,1 };
    const float uv[12]  = {  0,0,   1,0,   0,1,   1,0,   1,1,   0,1 };
    glEnableVertexAttribArray(0); glVertexAttribPointer(0, 2, 0x1406, 0, 0, pos);
    glEnableVertexAttribArray(1); glVertexAttribPointer(1, 2, 0x1406, 0, 0, uv);
    glDrawArrays(4, 0, 6);
    unsigned char px[4];
    glReadPixels(16, 16, 1, 1, 0x1908, 0x1401, px);
    /* a = red(1,0,0), b = blue(0,0,1) -> (a.x, b.z, a.x*b.z) = (1,1,1) -> (255,255,255) */
    if (!(px[0] >= 248 && px[1] >= 248 && px[2] >= 248)) return 20 + (px[0] >> 6);
    glUseProgram(0);
    return 0;
}
