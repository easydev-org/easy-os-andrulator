//! Minimal Vulkan entry points for real APKs (A6 P2): dlopen the host's `libvulkan.so.1` and
//! expose the core Vulkan 1.0 functions through the andrelf resolver so a JNI `.so` that imports
//! `vkCreateInstance`/`vkGetInstanceProcAddr`/... resolves (`unresolved=[]`) and talks to the real
//! GPU driver.  Vulkan's C ABI passes pointers/integers in the first 6 argument registers and
//! returns pointers or 32-bit results in rax, so generic 6-argument forwarders are sufficient for
//! the instance/device/queue/memory/buffer/command functions used headless.
#![allow(non_snake_case, dead_code)]
use core::ffi::{c_char, c_void};
use std::sync::OnceLock;

const RTLD_NOW: i32 = 2;
const RTLD_GLOBAL: i32 = 0x100;
extern "C" {
    fn dlopen(filename: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

fn lib() -> *mut c_void {
    static L: OnceLock<usize> = OnceLock::new();
    *L.get_or_init(|| unsafe {
        let mut h = dlopen(b"libvulkan.so.1\0".as_ptr() as *const c_char, RTLD_NOW | RTLD_GLOBAL);
        if h.is_null() { h = dlopen(b"libvulkan.so\0".as_ptr() as *const c_char, RTLD_NOW | RTLD_GLOBAL); }
        h as usize
    }) as *mut c_void
}
pub fn available() -> bool { !lib().is_null() && unsafe { dlsym(lib(), b"vkCreateInstance\0".as_ptr() as *const c_char) } != core::ptr::null_mut() }

type Fwd = unsafe extern "C" fn(u64, u64, u64, u64, u64, u64) -> u64;
fn sym(name: &str) -> *mut c_void {
    if lib().is_null() { return core::ptr::null_mut(); }
    let c = std::ffi::CString::new(name).unwrap();
    unsafe { dlsym(lib(), c.as_ptr()) }
}

macro_rules! vk_fwd {
    ($($name:ident),* $(,)?) => {
        $(
            #[allow(non_snake_case)]
            pub unsafe extern "C" fn $name(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u64 {
                let p = sym(stringify!($name));
                if p.is_null() { return 0; }
                let f: Fwd = core::mem::transmute(p);
                f(a0, a1, a2, a3, a4, a5)
            }
        )*
    };
}

vk_fwd!(
    vkCreateInstance, vkDestroyInstance, vkEnumeratePhysicalDevices,
    vkGetPhysicalDeviceProperties, vkGetPhysicalDeviceFeatures, vkGetPhysicalDeviceQueueFamilyProperties,
    vkGetPhysicalDeviceMemoryProperties, vkGetPhysicalDeviceFormatProperties,
    vkEnumerateDeviceExtensionProperties, vkEnumerateInstanceExtensionProperties, vkEnumerateInstanceLayerProperties,
    vkCreateDevice, vkDestroyDevice, vkGetDeviceQueue, vkDeviceWaitIdle, vkQueueWaitIdle, vkQueueSubmit,
    vkCreateCommandPool, vkDestroyCommandPool, vkAllocateCommandBuffers, vkFreeCommandBuffers,
    vkBeginCommandBuffer, vkEndCommandBuffer, vkResetCommandBuffer,
    vkCreateBuffer, vkDestroyBuffer, vkGetBufferMemoryRequirements, vkBindBufferMemory,
    vkCreateImage, vkDestroyImage, vkGetImageMemoryRequirements, vkBindImageMemory,
    vkAllocateMemory, vkFreeMemory, vkMapMemory, vkUnmapMemory,
    vkCreateFence, vkDestroyFence, vkWaitForFences, vkResetFences,
    vkCreateSemaphore, vkDestroySemaphore, vkCreateEvent, vkDestroyEvent,
    vkCreateShaderModule, vkDestroyShaderModule, vkCreatePipelineLayout, vkDestroyPipelineLayout,
    vkCreateRenderPass, vkDestroyRenderPass, vkCreateFramebuffer, vkDestroyFramebuffer,
    vkCreateImageView, vkDestroyImageView, vkCreateSampler, vkDestroySampler,
    vkCreateGraphicsPipelines, vkDestroyPipeline, vkCreateDescriptorSetLayout, vkDestroyDescriptorSetLayout,
    vkCreateDescriptorPool, vkDestroyDescriptorPool, vkAllocateDescriptorSets, vkUpdateDescriptorSets,
    vkCreatePipelineCache, vkDestroyPipelineCache, vkCreateBufferView, vkDestroyBufferView,
    vkCmdPipelineBarrier, vkCmdCopyBuffer, vkCmdCopyBufferToImage, vkCmdCopyImageToBuffer,
    vkCmdBeginRenderPass, vkCmdEndRenderPass, vkCmdBindPipeline, vkCmdDraw, vkCmdDrawIndexed,
    vkCmdSetViewport, vkCmdSetScissor, vkCmdBindVertexBuffers, vkCmdBindIndexBuffer, vkCmdBindDescriptorSets,
    vkCmdPushConstants, vkCmdClearColorImage,
);

/// `vkGetInstanceProcAddr(instance, name)`: return our forwarder for every symbol we export, else
/// forward to the real loader.
pub unsafe extern "C" fn vkGetInstanceProcAddr(_instance: u64, p_name: *const c_char) -> *mut c_void {
    if p_name.is_null() { return core::ptr::null_mut(); }
    let n = std::ffi::CStr::from_ptr(p_name).to_string_lossy().into_owned();
    let table: &[(&str, usize)] = &[
        ("vkCreateInstance", vkCreateInstance as usize), ("vkDestroyInstance", vkDestroyInstance as usize),
        ("vkEnumeratePhysicalDevices", vkEnumeratePhysicalDevices as usize),
        ("vkGetPhysicalDeviceProperties", vkGetPhysicalDeviceProperties as usize),
        ("vkGetPhysicalDeviceFeatures", vkGetPhysicalDeviceFeatures as usize),
        ("vkGetPhysicalDeviceQueueFamilyProperties", vkGetPhysicalDeviceQueueFamilyProperties as usize),
        ("vkGetPhysicalDeviceMemoryProperties", vkGetPhysicalDeviceMemoryProperties as usize),
        ("vkGetPhysicalDeviceFormatProperties", vkGetPhysicalDeviceFormatProperties as usize),
        ("vkEnumerateDeviceExtensionProperties", vkEnumerateDeviceExtensionProperties as usize),
        ("vkCreateDevice", vkCreateDevice as usize), ("vkDestroyDevice", vkDestroyDevice as usize),
        ("vkGetDeviceQueue", vkGetDeviceQueue as usize), ("vkDeviceWaitIdle", vkDeviceWaitIdle as usize),
        ("vkQueueWaitIdle", vkQueueWaitIdle as usize), ("vkQueueSubmit", vkQueueSubmit as usize),
        ("vkCreateCommandPool", vkCreateCommandPool as usize), ("vkDestroyCommandPool", vkDestroyCommandPool as usize),
        ("vkAllocateCommandBuffers", vkAllocateCommandBuffers as usize), ("vkFreeCommandBuffers", vkFreeCommandBuffers as usize),
        ("vkBeginCommandBuffer", vkBeginCommandBuffer as usize), ("vkEndCommandBuffer", vkEndCommandBuffer as usize),
        ("vkCreateBuffer", vkCreateBuffer as usize), ("vkDestroyBuffer", vkDestroyBuffer as usize),
        ("vkGetBufferMemoryRequirements", vkGetBufferMemoryRequirements as usize), ("vkBindBufferMemory", vkBindBufferMemory as usize),
        ("vkCreateImage", vkCreateImage as usize), ("vkDestroyImage", vkDestroyImage as usize),
        ("vkGetImageMemoryRequirements", vkGetImageMemoryRequirements as usize), ("vkBindImageMemory", vkBindImageMemory as usize),
        ("vkAllocateMemory", vkAllocateMemory as usize), ("vkFreeMemory", vkFreeMemory as usize),
        ("vkMapMemory", vkMapMemory as usize), ("vkUnmapMemory", vkUnmapMemory as usize),
        ("vkCreateFence", vkCreateFence as usize), ("vkDestroyFence", vkDestroyFence as usize),
        ("vkWaitForFences", vkWaitForFences as usize), ("vkResetFences", vkResetFences as usize),
        ("vkCreateSemaphore", vkCreateSemaphore as usize), ("vkDestroySemaphore", vkDestroySemaphore as usize),
        ("vkCreateShaderModule", vkCreateShaderModule as usize), ("vkDestroyShaderModule", vkDestroyShaderModule as usize),
        ("vkCreateRenderPass", vkCreateRenderPass as usize), ("vkDestroyRenderPass", vkDestroyRenderPass as usize),
        ("vkCreateFramebuffer", vkCreateFramebuffer as usize), ("vkDestroyFramebuffer", vkDestroyFramebuffer as usize),
        ("vkCreateImageView", vkCreateImageView as usize), ("vkDestroyImageView", vkDestroyImageView as usize),
        ("vkCreateSampler", vkCreateSampler as usize), ("vkDestroySampler", vkDestroySampler as usize),
        ("vkCreateGraphicsPipelines", vkCreateGraphicsPipelines as usize), ("vkDestroyPipeline", vkDestroyPipeline as usize),
        ("vkCmdPipelineBarrier", vkCmdPipelineBarrier as usize), ("vkCmdCopyBuffer", vkCmdCopyBuffer as usize),
        ("vkCmdCopyBufferToImage", vkCmdCopyBufferToImage as usize), ("vkCmdCopyImageToBuffer", vkCmdCopyImageToBuffer as usize),
        ("vkCmdBeginRenderPass", vkCmdBeginRenderPass as usize), ("vkCmdEndRenderPass", vkCmdEndRenderPass as usize),
        ("vkCmdBindPipeline", vkCmdBindPipeline as usize), ("vkCmdDraw", vkCmdDraw as usize), ("vkCmdDrawIndexed", vkCmdDrawIndexed as usize),
        ("vkCmdSetViewport", vkCmdSetViewport as usize), ("vkCmdSetScissor", vkCmdSetScissor as usize),
        ("vkGetInstanceProcAddr", vkGetInstanceProcAddr as usize), ("vkGetDeviceProcAddr", vkGetDeviceProcAddr as usize),
    ];
    for (nm, addr) in table { if *nm == n { return *addr as *mut c_void; } }
    let p = sym("vkGetInstanceProcAddr");
    if p.is_null() { return core::ptr::null_mut(); }
    let f: unsafe extern "C" fn(u64, *const c_char) -> *mut c_void = core::mem::transmute(p);
    f(_instance, p_name)
}
pub unsafe extern "C" fn vkGetDeviceProcAddr(_device: u64, p_name: *const c_char) -> *mut c_void {
    vkGetInstanceProcAddr(0, p_name)
}
