/* A6 P2 probe: an Android-style .so that imports Vulkan symbols (resolved through andrebionic's
   vulkan_min forwarder table) and drives the real libvulkan on the host: create instance,
   enumerate physical devices, print the first device name. */
#include <stdint.h>
#include <stddef.h>
typedef struct { int sType; const void *pNext; const char *pApp; unsigned appVer; const char *pEng; unsigned engVer; unsigned api; } VkApp;
typedef struct { int sType; const void *pNext; unsigned flags; const void *pApp; unsigned cnt; const char *const *names; unsigned ecnt; const char *const *enames; } VkICI;
typedef struct { unsigned api; unsigned drv; unsigned vendor; unsigned dev; unsigned type; char name[256]; unsigned char rest[1600]; } VkProps;
extern int vkCreateInstance(const VkICI *ci, const void *alloc, void **inst);
extern int vkEnumeratePhysicalDevices(void *inst, unsigned *count, void **devs);
extern void vkGetPhysicalDeviceProperties(void *dev, VkProps *out);
extern void *vkGetInstanceProcAddr(void *inst, const char *name);
int vk_so_probe(void) {
    static const char name[] = "probe";
    VkApp app = {0, 0, name, 1, name, 1, (1u << 22)};
    VkICI ci = {1, 0, 0, &app, 0, 0, 0, 0};
    void *inst = 0;
    if (vkCreateInstance(&ci, 0, &inst) != 0 || !inst) return 1;
    unsigned n = 0;
    if (vkEnumeratePhysicalDevices(inst, &n, 0) != 0 || n == 0) return 2;
    void *devs[8];
    if (n > 8) n = 8;
    if (vkEnumeratePhysicalDevices(inst, &n, devs) != 0) return 3;
    VkProps p;
    vkGetPhysicalDeviceProperties(devs[0], &p);
    if (p.vendor == 0x10de) return 0;          /* NVIDIA */
    return 4 + (p.vendor & 0xf);
}
