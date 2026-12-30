/* A0 ELF probe: a tiny shared object with a constructor, exported function, host-library call
   (puts from our resolver table) and an initializer in .init_array. */
#include <stdio.h>
static int g_ctor_count = 0;
__attribute__((constructor)) static void hello_ctor(void) { g_ctor_count++; puts("HELLO_SO_CTOR"); }
__attribute__((constructor(200))) static void hello_init2(void) { puts("HELLO_SO_INIT2"); }

int hello_add(int a, int b) { return a + b + g_ctor_count; }
const char *hello_greet(void) { puts("HELLO_SO_GREET"); return "hello from android so"; }
