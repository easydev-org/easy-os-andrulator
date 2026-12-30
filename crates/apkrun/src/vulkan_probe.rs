//! P1: minimal Vulkan 1.x backend probe (A6 Vulkan path) via dlopen of `libvulkan.so.1`.
//!
//! Verifies the host GPU can be driven headlessly: create instance -> enumerate physical devices
//! -> create device + queue -> allocate a VkBuffer (host-visible) -> map, fill with a pattern,
//! unmap -> create a 2nd buffer, use `vkCmdCopyBuffer` in a one-shot command buffer submitted to
//! the queue, wait for the fence, then read the destination back through a staging buffer and
//! compare.  This exercises instance/device/queue/command-pool/command-buffer/buffer/memory/fence
//! without needing a window or swapchain.
//!
//! The C ABI structs below are declared by hand (Vulkan headers are not installed on the host);
//! only the fields used by this probe are given, with the standard Vulkan 1.0 layout.

use std::ffi::{c_char, c_void, CStr};

const RTLD_NOW: i32 = 2;
extern "C" {
    fn dlopen(filename: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

macro_rules! sym {
    ($lib:expr, $name:literal, $ty:ty) => {{
        let s = unsafe { dlsym($lib, concat!($name, "\0").as_ptr() as *const c_char) };
        if s.is_null() { return Err(format!("missing symbol {}", $name)); }
        unsafe { std::mem::transmute::<*mut c_void, $ty>(s) }
    }};
}

// --- minimal Vulkan ABI ---------------------------------------------------------------------
#[repr(C)] #[derive(Clone, Copy)] struct VkApplicationInfo { s_type: u32, p_next: *const c_void, p_application_name: *const c_char, application_version: u32, p_engine_name: *const c_char, engine_version: u32, api_version: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct VkInstanceCreateInfo { s_type: u32, p_next: *const c_void, flags: u32, p_application_info: *const VkApplicationInfo, enabled_layer_count: u32, pp_enabled_layer_names: *const *const c_char, enabled_extension_count: u32, pp_enabled_extension_names: *const *const c_char }
#[repr(C)] #[derive(Clone, Copy)] struct VkPhysicalDeviceProperties { api_version: u32, driver_version: u32, vendor_id: u32, device_id: u32, device_type: u32, device_name: [u8; 256], pipeline_cache_uuid: [u8; 16], _pad: [u32; 1024] }
#[repr(C)] #[derive(Clone, Copy)] struct VkQueueFamilyProperties { queue_flags: u32, queue_count: u32, timestamp_valid_bits: u32, min_image_transfer_granularity: [u32; 3] }
#[repr(C)] #[derive(Clone, Copy)] struct VkDeviceQueueCreateInfo { s_type: u32, p_next: *const c_void, flags: u32, queue_family_index: u32, queue_count: u32, p_queue_priorities: *const f32 }
#[repr(C)] #[derive(Clone, Copy)] struct VkDeviceCreateInfo { s_type: u32, p_next: *const c_void, flags: u32, queue_create_info_count: u32, p_queue_create_infos: *const VkDeviceQueueCreateInfo, enabled_layer_count: u32, pp_enabled_layer_names: *const *const c_char, enabled_extension_count: u32, pp_enabled_extension_names: *const *const c_char, p_enabled_features: *const c_void }
#[repr(C)] #[derive(Clone, Copy)] struct VkBufferCreateInfo { s_type: u32, p_next: *const c_void, flags: u32, size: u64, usage: u32, sharing_mode: u32, queue_family_index_count: u32, p_queue_family_indices: *const u32 }
#[repr(C)] #[derive(Clone, Copy)] struct VkMemoryRequirements { size: u64, alignment: u64, memory_type_bits: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct VkMemoryAllocateInfo { s_type: u32, p_next: *const c_void, allocation_size: u64, memory_type_index: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct VkMemoryType { property_flags: u32, heap_index: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct VkMemoryHeap { size: u64, flags: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct VkPhysicalDeviceMemoryProperties { memory_type_count: u32, memory_types: [VkMemoryType; 32], memory_heap_count: u32, memory_heaps: [VkMemoryHeap; 16] }
#[repr(C)] #[derive(Clone, Copy)] struct VkCommandPoolCreateInfo { s_type: u32, p_next: *const c_void, flags: u32, queue_family_index: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct VkCommandBufferAllocateInfo { s_type: u32, p_next: *const c_void, command_pool: *mut c_void, level: u32, command_buffer_count: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct VkCommandBufferBeginInfo { s_type: u32, p_next: *const c_void, flags: u32, p_inheritance_info: *const c_void }
#[repr(C)] #[derive(Clone, Copy)] struct VkBufferCopy { src_offset: u64, dst_offset: u64, size: u64 }
#[repr(C)] #[derive(Clone, Copy)] struct VkSubmitInfo { s_type: u32, p_next: *const c_void, wait_semaphore_count: u32, p_wait_semaphores: *const c_void, p_wait_dst_stage_mask: *const u32, command_buffer_count: u32, p_command_buffers: *const *mut c_void, signal_semaphore_count: u32, p_signal_semaphores: *const c_void }
#[repr(C)] #[derive(Clone, Copy)] struct VkFenceCreateInfo { s_type: u32, p_next: *const c_void, flags: u32 }

const VK_STRUCTURE_TYPE_APPLICATION_INFO: u32 = 0;
const VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO: u32 = 1;
const VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO: u32 = 2;
const VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO: u32 = 3;
const VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO: u32 = 12;
const VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO: u32 = 5;
const VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO: u32 = 39;
const VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO: u32 = 40;
const VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO: u32 = 42;
const VK_STRUCTURE_TYPE_FENCE_CREATE_INFO: u32 = 8;
const VK_STRUCTURE_TYPE_SUBMIT_INFO: u32 = 4;
const BUFFER_USAGE_TRANSFER_SRC: u32 = 0x1;
const BUFFER_USAGE_TRANSFER_DST: u32 = 0x2;
const MEMORY_PROPERTY_HOST_VISIBLE: u32 = 0x2;
const MEMORY_PROPERTY_HOST_COHERENT: u32 = 0x4;
const COMMAND_BUFFER_LEVEL_PRIMARY: u32 = 0;
const QUEUE_FLAG_GRAPHICS: u32 = 0x1;

/// Run the Vulkan probe.  Returns (Ok) with a one-line summary or Err(message).
pub fn run() -> Result<String, String> {
    unsafe {
        let mut lib = std::ptr::null_mut();
        for n in [b"libvulkan.so.1\0".as_slice(), b"libvulkan.so\0".as_slice()] {
            lib = dlopen(n.as_ptr() as *const c_char, RTLD_NOW | 0x100);
            if !lib.is_null() { break; }
        }
        if lib.is_null() { return Err(String::from("libvulkan not loadable")); }
        type CreateInstance = unsafe extern "C" fn(*const VkInstanceCreateInfo, *const c_void, *mut *mut c_void) -> i32;
        type Enumerate = unsafe extern "C" fn(*mut c_void, *mut u32, *mut *mut c_void) -> i32;
        type GetProps = unsafe extern "C" fn(*mut c_void, *mut VkPhysicalDeviceProperties);
        type GetQueueFamilies = unsafe extern "C" fn(*mut c_void, *mut u32, *mut VkQueueFamilyProperties);
        type CreateDevice = unsafe extern "C" fn(*mut c_void, *const VkDeviceCreateInfo, *const c_void, *mut *mut c_void) -> i32;
        type GetDeviceQueue = unsafe extern "C" fn(*mut c_void, u32, u32, *mut *mut c_void);
        type GetMemProps = unsafe extern "C" fn(*mut c_void, *mut VkPhysicalDeviceMemoryProperties);
        type CreateBuffer = unsafe extern "C" fn(*mut c_void, *const VkBufferCreateInfo, *const c_void, *mut *mut c_void) -> i32;
        type GetBufReq = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut VkMemoryRequirements);
        type AllocMem = unsafe extern "C" fn(*mut c_void, *const VkMemoryAllocateInfo, *const c_void, *mut *mut c_void) -> i32;
        type BindBufMem = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, u64) -> i32;
        type MapMem = unsafe extern "C" fn(*mut c_void, *mut c_void, u64, u64, u32, *mut *mut c_void) -> i32;
        type UnmapMem = unsafe extern "C" fn(*mut c_void, *mut c_void);
        type CreatePool = unsafe extern "C" fn(*mut c_void, *const VkCommandPoolCreateInfo, *const c_void, *mut *mut c_void) -> i32;
        type AllocCmd = unsafe extern "C" fn(*mut c_void, *const VkCommandBufferAllocateInfo, *mut *mut c_void) -> i32;
        type BeginCmd = unsafe extern "C" fn(*mut c_void, *const VkCommandBufferBeginInfo) -> i32;
        type EndCmd = unsafe extern "C" fn(*mut c_void) -> i32;
        type CmdCopy = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, u32, *const VkBufferCopy);
        type CreateFence = unsafe extern "C" fn(*mut c_void, *const VkFenceCreateInfo, *const c_void, *mut *mut c_void) -> i32;
        type QueueSubmit = unsafe extern "C" fn(*mut c_void, u32, *const VkSubmitInfo, *mut c_void) -> i32;
        type WaitFences = unsafe extern "C" fn(*mut c_void, u32, *const *mut c_void, u32, u64) -> i32;
        type QueueWaitIdle = unsafe extern "C" fn(*mut c_void) -> i32;

        let create_instance: CreateInstance = sym!(lib, "vkCreateInstance", CreateInstance);
        let enumerate: Enumerate = sym!(lib, "vkEnumeratePhysicalDevices", Enumerate);
        let get_props: GetProps = sym!(lib, "vkGetPhysicalDeviceProperties", GetProps);
        let get_qf: GetQueueFamilies = sym!(lib, "vkGetPhysicalDeviceQueueFamilyProperties", GetQueueFamilies);
        let create_device: CreateDevice = sym!(lib, "vkCreateDevice", CreateDevice);
        let get_queue: GetDeviceQueue = sym!(lib, "vkGetDeviceQueue", GetDeviceQueue);
        let get_mem: GetMemProps = sym!(lib, "vkGetPhysicalDeviceMemoryProperties", GetMemProps);
        let create_buffer: CreateBuffer = sym!(lib, "vkCreateBuffer", CreateBuffer);
        let get_req: GetBufReq = sym!(lib, "vkGetBufferMemoryRequirements", GetBufReq);
        let alloc_mem: AllocMem = sym!(lib, "vkAllocateMemory", AllocMem);
        let bind: BindBufMem = sym!(lib, "vkBindBufferMemory", BindBufMem);
        let map_mem: MapMem = sym!(lib, "vkMapMemory", MapMem);
        let unmap: UnmapMem = sym!(lib, "vkUnmapMemory", UnmapMem);
        let create_pool: CreatePool = sym!(lib, "vkCreateCommandPool", CreatePool);
        let alloc_cmd: AllocCmd = sym!(lib, "vkAllocateCommandBuffers", AllocCmd);
        let begin: BeginCmd = sym!(lib, "vkBeginCommandBuffer", BeginCmd);
        let end: EndCmd = sym!(lib, "vkEndCommandBuffer", EndCmd);
        let cmd_copy: CmdCopy = sym!(lib, "vkCmdCopyBuffer", CmdCopy);
        let create_fence: CreateFence = sym!(lib, "vkCreateFence", CreateFence);
        let queue_submit: QueueSubmit = sym!(lib, "vkQueueSubmit", QueueSubmit);
        let wait_fences: WaitFences = sym!(lib, "vkWaitForFences", WaitFences);
        let queue_wait_idle: QueueWaitIdle = sym!(lib, "vkQueueWaitIdle", QueueWaitIdle);

        let app_name = b"easyos-vk-probe\0".as_ptr() as *const c_char;
        let app = VkApplicationInfo { s_type: VK_STRUCTURE_TYPE_APPLICATION_INFO, p_next: std::ptr::null(), p_application_name: app_name, application_version: 1, p_engine_name: app_name, engine_version: 1, api_version: (1 << 22) | (1 << 12) };
        let ici = VkInstanceCreateInfo { s_type: VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO, p_next: std::ptr::null(), flags: 0, p_application_info: &app, enabled_layer_count: 0, pp_enabled_layer_names: std::ptr::null(), enabled_extension_count: 0, pp_enabled_extension_names: std::ptr::null() };
        let mut inst: *mut c_void = std::ptr::null_mut();
        let r = create_instance(&ici, std::ptr::null(), &mut inst);
        if r != 0 || inst.is_null() { return Err(format!("vkCreateInstance -> {}", r)); }
        let mut n: u32 = 0;
        let r = enumerate(inst, &mut n, std::ptr::null_mut());
        if r != 0 || n == 0 { return Err(format!("vkEnumeratePhysicalDevices -> {} count={}", r, n)); }
        let mut devs = vec![std::ptr::null_mut::<c_void>(); n as usize];
        let r = enumerate(inst, &mut n, devs.as_mut_ptr());
        if r != 0 { return Err(format!("enumerate fill -> {}", r)); }
        let mut props = std::mem::zeroed::<VkPhysicalDeviceProperties>();
        get_props(devs[0], &mut props);
        let name_end = props.device_name.iter().position(|c| *c == 0).unwrap_or(props.device_name.len());
        let dev_name = String::from_utf8_lossy(&props.device_name[..name_end]).into_owned();
        let mut qf_count: u32 = 0;
        get_qf(devs[0], &mut qf_count, std::ptr::null_mut());
        let mut qfs = vec![std::mem::zeroed::<VkQueueFamilyProperties>(); qf_count.max(1) as usize];
        get_qf(devs[0], &mut qf_count, qfs.as_mut_ptr());
        let qf_idx = qfs.iter().position(|q| (q.queue_flags & QUEUE_FLAG_GRAPHICS) != 0).unwrap_or(0) as u32;
        let prio: f32 = 1.0;
        let qci = VkDeviceQueueCreateInfo { s_type: VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO, p_next: std::ptr::null(), flags: 0, queue_family_index: qf_idx, queue_count: 1, p_queue_priorities: &prio };
        let dci = VkDeviceCreateInfo { s_type: VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO, p_next: std::ptr::null(), flags: 0, queue_create_info_count: 1, p_queue_create_infos: &qci, enabled_layer_count: 0, pp_enabled_layer_names: std::ptr::null(), enabled_extension_count: 0, pp_enabled_extension_names: std::ptr::null(), p_enabled_features: std::ptr::null() };
        let mut dev: *mut c_void = std::ptr::null_mut();
        let r = create_device(devs[0], &dci, std::ptr::null(), &mut dev);
        if r != 0 || dev.is_null() { return Err(format!("vkCreateDevice -> {}", r)); }
        let mut queue: *mut c_void = std::ptr::null_mut();
        get_queue(dev, qf_idx, 0, &mut queue);
        let mut mp = std::mem::zeroed::<VkPhysicalDeviceMemoryProperties>();
        get_mem(devs[0], &mut mp);
        let host_idx = mp.memory_types.iter().take(mp.memory_type_count as usize).position(|t| (t.property_flags & MEMORY_PROPERTY_HOST_VISIBLE) != 0 && (t.property_flags & MEMORY_PROPERTY_HOST_COHERENT) != 0).unwrap_or(0) as u32;

        // src buffer (transfer src) + dst buffer (transfer dst, host visible)
        let size: u64 = 16;
        let mk_buf = |usage: u32| -> Result<(*mut c_void, *mut c_void), String> {
            let bci = VkBufferCreateInfo { s_type: VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO, p_next: std::ptr::null(), flags: 0, size, usage, sharing_mode: 0 /* EXCLUSIVE */, queue_family_index_count: 0, p_queue_family_indices: std::ptr::null() };
            let mut buf: *mut c_void = std::ptr::null_mut();
            let r = create_buffer(dev, &bci, std::ptr::null(), &mut buf);
            if r != 0 { return Err(format!("vkCreateBuffer -> {}", r)); }
            let mut req = std::mem::zeroed::<VkMemoryRequirements>();
            get_req(dev, buf, &mut req);
            let mai = VkMemoryAllocateInfo { s_type: VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO, p_next: std::ptr::null(), allocation_size: req.size, memory_type_index: host_idx };
            let mut mem: *mut c_void = std::ptr::null_mut();
            let r = alloc_mem(dev, &mai, std::ptr::null(), &mut mem);
            if r != 0 { return Err(format!("vkAllocateMemory -> {}", r)); }
            let r = bind(dev, buf, mem, 0);
            if r != 0 { return Err(format!("vkBindBufferMemory -> {}", r)); }
            Ok((buf, mem))
        };
        let (src_buf, src_mem) = mk_buf(BUFFER_USAGE_TRANSFER_SRC)?;
        let (dst_buf, dst_mem) = mk_buf(BUFFER_USAGE_TRANSFER_DST)?;
        let mut p: *mut c_void = std::ptr::null_mut();
        let r = map_mem(dev, src_mem, 0, size, 0, &mut p);
        if r != 0 || p.is_null() { return Err(format!("vkMapMemory src -> {}", r)); }
        let pattern: [u8; 16] = [0xDE, 0xAD, 0xBE, 0xEF, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        std::ptr::copy_nonoverlapping(pattern.as_ptr(), p as *mut u8, 16);
        unmap(dev, src_mem);
        // command pool + buffer: copy src -> dst
        let cpi = VkCommandPoolCreateInfo { s_type: VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO, p_next: std::ptr::null(), flags: 0, queue_family_index: qf_idx };
        let mut pool: *mut c_void = std::ptr::null_mut();
        let r = create_pool(dev, &cpi, std::ptr::null(), &mut pool);
        if r != 0 { return Err(format!("vkCreateCommandPool -> {}", r)); }
        let aca = VkCommandBufferAllocateInfo { s_type: VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO, p_next: std::ptr::null(), command_pool: pool, level: COMMAND_BUFFER_LEVEL_PRIMARY, command_buffer_count: 1 };
        let mut cmd: *mut c_void = std::ptr::null_mut();
        let r = alloc_cmd(dev, &aca, &mut cmd);
        if r != 0 { return Err(format!("vkAllocateCommandBuffers -> {}", r)); }
        let bci = VkCommandBufferBeginInfo { s_type: VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO, p_next: std::ptr::null(), flags: 0, p_inheritance_info: std::ptr::null() };
        begin(cmd, &bci);
        let region = VkBufferCopy { src_offset: 0, dst_offset: 0, size };
        cmd_copy(cmd, src_buf, dst_buf, 1, &region);
        end(cmd);
        let fci = VkFenceCreateInfo { s_type: VK_STRUCTURE_TYPE_FENCE_CREATE_INFO, p_next: std::ptr::null(), flags: 0 };
        let mut fence: *mut c_void = std::ptr::null_mut();
        let r = create_fence(dev, &fci, std::ptr::null(), &mut fence);
        if r != 0 { return Err(format!("vkCreateFence -> {}", r)); }
        let si = VkSubmitInfo { s_type: VK_STRUCTURE_TYPE_SUBMIT_INFO, p_next: std::ptr::null(), wait_semaphore_count: 0, p_wait_semaphores: std::ptr::null(), p_wait_dst_stage_mask: std::ptr::null(), command_buffer_count: 1, p_command_buffers: &cmd, signal_semaphore_count: 0, p_signal_semaphores: std::ptr::null() };
        let r = queue_submit(queue, 1, &si, fence);
        if r != 0 { return Err(format!("vkQueueSubmit -> {}", r)); }
        let r = wait_fences(dev, 1, &fence, 1, 5_000_000_000);
        if r != 0 { return Err(format!("vkWaitForFences -> {}", r)); }
        let _ = queue_wait_idle(queue);
        // read dst back
        let mut q: *mut c_void = std::ptr::null_mut();
        let r = map_mem(dev, dst_mem, 0, size, 0, &mut q);
        if r != 0 || q.is_null() { return Err(format!("vkMapMemory dst -> {}", r)); }
        let got = std::slice::from_raw_parts(q as *const u8, 16);
        let ok = got == pattern;
        let hex: String = got.iter().map(|b| format!("{:02x}", b)).collect();
        unmap(dev, dst_mem);
        if !ok { return Err(format!("copy mismatch: got {}", hex)); }
        Ok(format!("gpu={:?} devices={} queue_family={} copy=ok data={}", dev_name, n, qf_idx, hex))
    }
}
