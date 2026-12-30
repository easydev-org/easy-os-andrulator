/* A6 P0 real-GPU probe: runs through andrebionic::gles_real (EGL 1.5 surfaceless + GLES 3.2 on
   the host NVIDIA GPU) and verifies that a clear + shader draw + glReadPixels round-trip works. */
#include <stdint.h>
typedef void *EGLDisplay, *EGLContext, *EGLSurface, *EGLConfig;
typedef uint32_t EGLint, EGLBoolean;
extern EGLDisplay eglGetDisplay(void *native);
extern EGLBoolean eglInitialize(EGLDisplay d, EGLint *maj, EGLint *min);
extern EGLBoolean eglChooseConfig(EGLDisplay d, const EGLint *attribs, EGLConfig *configs, EGLint size, EGLint *num);
extern EGLContext eglCreateContext(EGLDisplay d, EGLConfig c, EGLContext share, const EGLint *attribs);
extern EGLBoolean eglMakeCurrent(EGLDisplay d, EGLSurface draw, EGLSurface read, EGLContext ctx);
extern const char *glGetString(unsigned int name);
extern int glGetError(void);
extern void glClearColor(float r, float g, float b, float a);
extern void glClear(unsigned int mask);
extern void glViewport(int x, int y, int w, int h);
extern void glReadPixels(int x, int y, int w, int h, unsigned fmt, unsigned ty, void *data);
extern unsigned glCreateShader(unsigned ty);
extern void glShaderSource(unsigned sh, int count, const char *const *strings, const int *lengths);
extern void glCompileShader(unsigned sh);
extern void glGetShaderiv(unsigned sh, unsigned pname, int *out);
extern unsigned glCreateProgram(void);
extern void glAttachShader(unsigned p, unsigned sh);
extern void glBindAttribLocation(unsigned p, unsigned idx, const char *name);
extern void glLinkProgram(unsigned p);
extern void glGetProgramiv(unsigned p, unsigned pname, int *out);
extern void glUseProgram(unsigned p);
extern int glGetUniformLocation(unsigned p, const char *name);
extern int glGetAttribLocation(unsigned p, const char *name);
extern void glUniform3f(int loc, float x, float y, float z);
extern void glUniform4f(int loc, float x, float y, float z, float w);
extern void glVertexAttribPointer(unsigned idx, int size, unsigned ty, unsigned char norm, int stride, const void *ptr);
extern void glEnableVertexAttribArray(unsigned idx);
extern void glDisableVertexAttribArray(unsigned idx);
extern void glDrawArrays(unsigned mode, int first, int count);
extern void glEnable(unsigned cap);
extern void glDisable(unsigned cap);
extern void glDepthFunc(unsigned f);
extern void glDepthMask(unsigned char m);
extern void glBlendFunc(unsigned s, unsigned d);
extern void glFinish(void);

int real_probe(void) {
    /* 1) EGL + GL strings through the real GPU */
    EGLDisplay d = eglGetDisplay(0);
    if (!d) return 1;
    EGLint maj = 0, min = 0;
    if (!eglInitialize(d, &maj, &min)) return 2;
    if (maj < 1 || min < 4) return 3;
    const char *ver = glGetString(0x1F02);
    if (!ver) return 4;                            /* "OpenGL ES 3.x ..." */
    if (ver[0] != 'O' || ver[1] != 'p') return 40 + (ver[0] >> 6);
    const char *ren = glGetString(0x1F01);
    if (!ren || ren[0] == 0) return 5;
    /* 2) clear to red at the pbuffer size (64x64 default; ANDR_GL_W/H override) */
    glViewport(0, 0, 64, 64);
    glClearColor(1.0f, 0.0f, 0.0f, 1.0f);
    glClear(0x4000);
    glFinish();
    unsigned char px[4] = {0, 0, 0, 0};
    glReadPixels(8, 8, 1, 1, 0x1908, 0x1401, px);
    if (px[0] != 255 || px[1] != 0 || px[2] != 0 || px[3] != 255) return 10 + (px[0] >> 6);
    /* 3) real GLSL shader: full-viewport triangle, fragment colour = u_color * 0.5 */
    const char *vs =
        "#version 100\n"
        "attribute vec2 a_position;\n"
        "void main() { gl_Position = vec4(a_position, 0.0, 1.0); }\n";
    const char *fs =
        "#version 100\n"
        "precision mediump float;\n"
        "uniform vec3 u_color;\n"
        "void main() { gl_FragColor = vec4(u_color * 0.5, 1.0); }\n";
    unsigned v = glCreateShader(0x8B31); glShaderSource(v, 1, &vs, 0); glCompileShader(v);
    int ok = 0; glGetShaderiv(v, 0x8B81, &ok); if (!ok) return 20;
    unsigned f = glCreateShader(0x8B30); glShaderSource(f, 1, &fs, 0); glCompileShader(f);
    glGetShaderiv(f, 0x8B81, &ok); if (!ok) return 21;
    unsigned prog = glCreateProgram(); glAttachShader(prog, v); glAttachShader(prog, f);
    glBindAttribLocation(prog, 0, "a_position"); glLinkProgram(prog);
    glGetProgramiv(prog, 0x8B82, &ok); if (!ok) return 22;
    glUseProgram(prog);
    int lc = glGetUniformLocation(prog, "u_color"); int la = glGetAttribLocation(prog, "a_position");
    if (lc < 0 || la != 0) return 23;
    glUniform3f(lc, 0.6f, 0.4f, 1.0f);              /* -> (0.3,0.2,0.5) = (77,51,128) */
    glClearColor(0, 0, 0, 1); glClear(0x4000);
    const float tri[6] = { -1,-1,  3,-1,  -1,3 };
    glEnableVertexAttribArray(0);
    glVertexAttribPointer(0, 2, 0x1406, 0, 0, tri);
    glDrawArrays(4, 0, 3);
    glFinish();
    glReadPixels(32, 32, 1, 1, 0x1908, 0x1401, px);
    if (!(px[0] >= 72 && px[0] <= 82 && px[1] >= 46 && px[1] <= 56 && px[2] >= 123 && px[2] <= 133)) return 30 + (px[0] >> 6) + (px[1] >> 6) * 4 + (px[2] >> 6) * 16;
    /* 4) depth test: far red at z=0.9, near blue at z=0.1 -> centre blue */
    glDisableVertexAttribArray(0);
    glUseProgram(0);
    glEnable(0x0B71); glDepthFunc(0x0201); glDepthMask(1);
    glClearColor(0, 0, 0, 1); glClear(0x4000 | 0x0100);
    const char *vs2 =
        "#version 100\n"
        "attribute vec3 a_pos;\n"
        "uniform vec4 u_col;\n"
        "void main() { gl_Position = vec4(a_pos, 1.0); }\n";
    const char *fs2 =
        "#version 100\n"
        "precision mediump float;\n"
        "uniform vec4 u_col;\n"
        "void main() { gl_FragColor = u_col; }\n";
    unsigned v2 = glCreateShader(0x8B31); glShaderSource(v2, 1, &vs2, 0); glCompileShader(v2);
    unsigned f2 = glCreateShader(0x8B30); glShaderSource(f2, 1, &fs2, 0); glCompileShader(f2);
    unsigned p2 = glCreateProgram(); glAttachShader(p2, v2); glAttachShader(p2, f2);
    glBindAttribLocation(p2, 0, "a_pos"); glLinkProgram(p2);
    glGetProgramiv(p2, 0x8B82, &ok); if (!ok) return 40;
    glUseProgram(p2);
    int ucol = glGetUniformLocation(p2, "u_col");
    const float farq[18] = { -1,-1,0.9,  1,-1,0.9,  -1,1,0.9,   1,-1,0.9,  1,1,0.9,  -1,1,0.9 };
    glEnableVertexAttribArray(0); glVertexAttribPointer(0, 3, 0x1406, 0, 0, farq);
    glUniform4f(ucol, 1, 0, 0, 1);
    glDrawArrays(4, 0, 6);
    const float nearq[18] = { -0.5,-0.5,0.1,  0.5,-0.5,0.1,  -0.5,0.5,0.1,   0.5,-0.5,0.1,  0.5,0.5,0.1,  -0.5,0.5,0.1 };
    glVertexAttribPointer(0, 3, 0x1406, 0, 0, nearq);
    glUniform4f(ucol, 0, 0, 1, 1);
    glDrawArrays(4, 0, 6);
    glFinish();
    glReadPixels(32, 32, 1, 1, 0x1908, 0x1401, px);
    if (!(px[2] == 255 && px[0] == 0)) return 41 + (px[0] >> 6);
    glDisable(0x0B71);
    return 0;
}
