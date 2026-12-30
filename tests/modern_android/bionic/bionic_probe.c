/* A1 bionic probe: a shared object that imports bionic/libc/Android NDK names and checks basic
   behaviour: heap, strings, snprintf, __android_log_print, __system_property_get, pthread
   create/join with a mutex-protected counter, pthread_once, TLS via __thread. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <pthread.h>

/* Android NDK declarations (no NDK headers in this environment) */
extern int __android_log_print(int prio, const char *tag, const char *fmt, ...);
extern int __system_property_get(const char *name, char *value);
extern int android_get_device_api_level(void);
#define ANDROID_LOG_INFO 4

static int g_counter = 0;
static pthread_mutex_t g_mu;
static pthread_once_t g_once = PTHREAD_ONCE_INIT;
static int g_once_val = 0;
static __thread int tls_val = 7;

static void once_init(void) { g_once_val = 41; }

static void *worker(void *arg) {
    (void)arg;
    for (int i = 0; i < 1000; i++) {
        pthread_mutex_lock(&g_mu);
        g_counter++;
        pthread_mutex_unlock(&g_mu);
    }
    tls_val += 1;
    return (void *)(long)tls_val;
}

int bionic_probe(void) {
    int ok = 1;
    char *p = malloc(64);
    if (!p) return 1;
    memset(p, 0, 64);
    strcpy(p, "hello");
    strcat(p, "-bionic");
    if (strcmp(p, "hello-bionic") != 0) ok = 0;
    if (strlen(p) != 12) ok = 0;
    char buf[64];
    snprintf(buf, sizeof buf, "%s:%d", p, atoi("42"));
    if (strcmp(buf, "hello-bionic:42") != 0) ok = 0;
    free(p);

    __android_log_print(ANDROID_LOG_INFO, "BIONIC_PROBE", "log_print_ok %d", 1);
    char val[32];
    __system_property_get("ro.build.version.sdk", val);
    if (strcmp(val, "35") != 0) ok = 0;
    if (android_get_device_api_level() != 35) ok = 0;

    pthread_once(&g_once, once_init);
    if (g_once_val != 41) ok = 0;
    pthread_once(&g_once, once_init);
    if (g_once_val != 41) ok = 0;

    pthread_mutex_init(&g_mu, NULL);
    pthread_t th[4];
    for (int i = 0; i < 4; i++) pthread_create(&th[i], NULL, worker, NULL);
    for (int i = 0; i < 4; i++) pthread_join(th[i], NULL);
    if (g_counter != 4000) ok = 0;
    if (tls_val != 7) ok = 0;
    return ok ? 0 : 2;
}
