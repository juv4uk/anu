//! Experimental CUDA driver backend for the sm_61 hardware profile.
//!
//! The backend uses only the CUDA driver API loaded at runtime. It does not
//! link the compiler to CUDA, assume that a GPU is installed, or access device
//! registers directly. Any unavailable or failed GPU operation uses the exact
//! scalar CPU implementation instead.

use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_void};
use std::mem::{size_of, transmute_copy};
use std::ptr;

pub const PTX_SM_61_XOR: &str = include_str!("../language/gpu_xor_sm61.ptx");

const BLOCK_SIZE: u32 = 256;
const MINIMUM_COMPUTE_MAJOR: c_int = 6;
const MINIMUM_COMPUTE_MINOR: c_int = 1;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CudaDeviceInfo {
    pub ordinal: c_int,
    pub compute_major: c_int,
    pub compute_minor: c_int,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExecutionPath {
    CudaSm61,
    CpuFallback,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutionReport {
    pub values: Vec<u32>,
    pub path: ExecutionPath,
    pub fallback_reason: Option<String>,
}

/// A GPU kernel interface used by the automatic dispatcher and deterministic tests.
pub trait GpuKernel {
    fn xor_u32(&self, input: &[u32], mask: u32) -> Result<Vec<u32>, String>;
}

/// CUDA implementation for PTX targeting `sm_61` and compatible newer devices.
#[derive(Clone, Copy, Debug, Default)]
pub struct CudaSm61Backend;

impl GpuKernel for CudaSm61Backend {
    fn xor_u32(&self, input: &[u32], mask: u32) -> Result<Vec<u32>, String> {
        execute_cuda_xor_u32(input, mask)
    }
}

/// Return the first CUDA device that can execute the `sm_61` PTX profile.
///
/// Driver absence, initialization failures, and unknown or too-old device
/// capabilities are reported as unavailable; callers must not infer support.
pub fn detect_cuda_sm61() -> Result<CudaDeviceInfo, String> {
    let driver = Driver::load()?;
    driver.initialize()?;
    driver.compatible_device().map(|(_, info)| info)
}

/// Apply an element-wise XOR using CUDA when it is available, otherwise on CPU.
///
/// This API is an isolated backend experiment. The ordinary Anu language and
/// its compiler do not automatically offload programs to the GPU.
pub fn xor_u32(input: &[u32], mask: u32) -> ExecutionReport {
    xor_u32_with_backend(input, mask, &CudaSm61Backend)
}

/// Run a backend and fail closed to the scalar implementation on every error.
pub fn xor_u32_with_backend(input: &[u32], mask: u32, backend: &dyn GpuKernel) -> ExecutionReport {
    if input.is_empty() {
        return ExecutionReport {
            values: Vec::new(),
            path: ExecutionPath::CpuFallback,
            fallback_reason: Some("empty input does not require GPU execution".to_owned()),
        };
    }

    match backend.xor_u32(input, mask) {
        Ok(values) if values.len() == input.len() => ExecutionReport {
            values,
            path: ExecutionPath::CudaSm61,
            fallback_reason: None,
        },
        Ok(values) => ExecutionReport {
            values: scalar_xor_u32(input, mask),
            path: ExecutionPath::CpuFallback,
            fallback_reason: Some(format!(
                "GPU returned {} values for {} inputs",
                values.len(),
                input.len()
            )),
        },
        Err(reason) => ExecutionReport {
            values: scalar_xor_u32(input, mask),
            path: ExecutionPath::CpuFallback,
            fallback_reason: Some(reason),
        },
    }
}

pub fn scalar_xor_u32(input: &[u32], mask: u32) -> Vec<u32> {
    input.iter().map(|value| value ^ mask).collect()
}

fn execute_cuda_xor_u32(input: &[u32], mask: u32) -> Result<Vec<u32>, String> {
    let length = u32::try_from(input.len())
        .map_err(|_| "input length exceeds the PTX u32 index range".to_owned())?;
    let byte_length = input
        .len()
        .checked_mul(size_of::<u32>())
        .ok_or_else(|| "input byte length overflow".to_owned())?;

    let driver = Driver::load()?;
    driver.initialize()?;
    let (device, _) = driver.compatible_device()?;
    let context = driver.create_context(device)?;
    let input_buffer = driver.allocate(byte_length)?;
    let output_buffer = driver.allocate(byte_length)?;
    let module = driver.load_ptx(PTX_SM_61_XOR)?;
    let function = driver.get_function(&module, c"anu_xor_u32")?;

    driver.copy_host_to_device(input_buffer.pointer, input.as_ptr().cast(), byte_length)?;

    let grid_x = length.div_ceil(BLOCK_SIZE);
    let mut input_pointer = input_buffer.pointer;
    let mut output_pointer = output_buffer.pointer;
    let mut length_argument = length;
    let mut mask_argument = mask;
    let mut parameters = [
        (&mut input_pointer as *mut CuDevicePtr).cast::<c_void>(),
        (&mut output_pointer as *mut CuDevicePtr).cast::<c_void>(),
        (&mut length_argument as *mut u32).cast::<c_void>(),
        (&mut mask_argument as *mut u32).cast::<c_void>(),
    ];
    driver.launch(function, grid_x, parameters.as_mut_ptr())?;
    driver.synchronize()?;

    let mut output = vec![0u32; input.len()];
    driver.copy_device_to_host(
        output.as_mut_ptr().cast(),
        output_buffer.pointer,
        byte_length,
    )?;

    drop(module);
    drop(output_buffer);
    drop(input_buffer);
    drop(context);
    Ok(output)
}

type CuDevice = c_int;
type CuDevicePtr = u64;
type CuContext = *mut c_void;
type CuModule = *mut c_void;
type CuFunction = *mut c_void;
type CuInit = unsafe extern "system" fn(c_uint) -> c_int;
type CuDeviceGetCount = unsafe extern "system" fn(*mut c_int) -> c_int;
type CuDeviceGet = unsafe extern "system" fn(*mut CuDevice, c_int) -> c_int;
type CuDeviceComputeCapability =
    unsafe extern "system" fn(*mut c_int, *mut c_int, CuDevice) -> c_int;
type CuContextCreate = unsafe extern "system" fn(*mut CuContext, c_uint, CuDevice) -> c_int;
type CuContextDestroy = unsafe extern "system" fn(CuContext) -> c_int;
type CuContextSynchronize = unsafe extern "system" fn() -> c_int;
type CuMemoryAllocate = unsafe extern "system" fn(*mut CuDevicePtr, usize) -> c_int;
type CuMemoryFree = unsafe extern "system" fn(CuDevicePtr) -> c_int;
type CuCopyHostToDevice = unsafe extern "system" fn(CuDevicePtr, *const c_void, usize) -> c_int;
type CuCopyDeviceToHost = unsafe extern "system" fn(*mut c_void, CuDevicePtr, usize) -> c_int;
type CuModuleLoadData = unsafe extern "system" fn(*mut CuModule, *const c_void) -> c_int;
type CuModuleUnload = unsafe extern "system" fn(CuModule) -> c_int;
type CuModuleGetFunction =
    unsafe extern "system" fn(*mut CuFunction, CuModule, *const c_char) -> c_int;
type CuLaunchKernel = unsafe extern "system" fn(
    CuFunction,
    c_uint,
    c_uint,
    c_uint,
    c_uint,
    c_uint,
    c_uint,
    c_uint,
    *mut c_void,
    *mut *mut c_void,
    *mut *mut c_void,
) -> c_int;

struct DriverFunctions {
    init: CuInit,
    device_get_count: CuDeviceGetCount,
    device_get: CuDeviceGet,
    device_compute_capability: CuDeviceComputeCapability,
    context_create: CuContextCreate,
    context_destroy: CuContextDestroy,
    context_synchronize: CuContextSynchronize,
    memory_allocate: CuMemoryAllocate,
    memory_free: CuMemoryFree,
    copy_host_to_device: CuCopyHostToDevice,
    copy_device_to_host: CuCopyDeviceToHost,
    module_load_data: CuModuleLoadData,
    module_unload: CuModuleUnload,
    module_get_function: CuModuleGetFunction,
    launch_kernel: CuLaunchKernel,
}

struct Driver {
    _library: DynamicLibrary,
    functions: DriverFunctions,
}

impl Driver {
    fn load() -> Result<Self, String> {
        let library = DynamicLibrary::open()?;
        // The driver API uses stable C function signatures; each symbol is checked
        // for presence before it is converted to the corresponding function type.
        let functions = unsafe {
            DriverFunctions {
                init: load_function(&library, c"cuInit")?,
                device_get_count: load_function(&library, c"cuDeviceGetCount")?,
                device_get: load_function(&library, c"cuDeviceGet")?,
                device_compute_capability: load_function(&library, c"cuDeviceComputeCapability")?,
                context_create: load_function(&library, c"cuCtxCreate_v2")?,
                context_destroy: load_function(&library, c"cuCtxDestroy_v2")?,
                context_synchronize: load_function(&library, c"cuCtxSynchronize")?,
                memory_allocate: load_function(&library, c"cuMemAlloc_v2")?,
                memory_free: load_function(&library, c"cuMemFree_v2")?,
                copy_host_to_device: load_function(&library, c"cuMemcpyHtoD_v2")?,
                copy_device_to_host: load_function(&library, c"cuMemcpyDtoH_v2")?,
                module_load_data: load_function(&library, c"cuModuleLoadData")?,
                module_unload: load_function(&library, c"cuModuleUnload")?,
                module_get_function: load_function(&library, c"cuModuleGetFunction")?,
                launch_kernel: load_function(&library, c"cuLaunchKernel")?,
            }
        };
        Ok(Self {
            _library: library,
            functions,
        })
    }

    fn initialize(&self) -> Result<(), String> {
        // SAFETY: cuInit has no pointer arguments and the function was loaded by name.
        check_cuda("cuInit", unsafe { (self.functions.init)(0) })
    }

    fn compatible_device(&self) -> Result<(CuDevice, CudaDeviceInfo), String> {
        let mut count = 0;
        // SAFETY: count points to writable storage for the returned device count.
        check_cuda("cuDeviceGetCount", unsafe {
            (self.functions.device_get_count)(&mut count)
        })?;
        for ordinal in 0..count {
            let mut device = 0;
            // SAFETY: device points to writable storage and ordinal is in the enumerated range.
            check_cuda("cuDeviceGet", unsafe {
                (self.functions.device_get)(&mut device, ordinal)
            })?;
            let mut major = 0;
            let mut minor = 0;
            // SAFETY: both capability outputs point to writable c_int storage.
            check_cuda("cuDeviceComputeCapability", unsafe {
                (self.functions.device_compute_capability)(&mut major, &mut minor, device)
            })?;
            if major > MINIMUM_COMPUTE_MAJOR
                || (major == MINIMUM_COMPUTE_MAJOR && minor >= MINIMUM_COMPUTE_MINOR)
            {
                return Ok((
                    device,
                    CudaDeviceInfo {
                        ordinal,
                        compute_major: major,
                        compute_minor: minor,
                    },
                ));
            }
        }
        Err("no CUDA device with compute capability 6.1 or newer is available".to_owned())
    }

    fn create_context(&self, device: CuDevice) -> Result<CudaContext, String> {
        let mut context = ptr::null_mut();
        // SAFETY: context points to writable storage; driver and device are initialized.
        check_cuda("cuCtxCreate_v2", unsafe {
            (self.functions.context_create)(&mut context, 0, device)
        })?;
        Ok(CudaContext {
            raw: context,
            destroy: self.functions.context_destroy,
        })
    }

    fn allocate(&self, bytes: usize) -> Result<CudaBuffer, String> {
        let mut pointer = 0;
        // SAFETY: pointer points to writable CUdeviceptr storage; bytes is nonzero.
        check_cuda("cuMemAlloc_v2", unsafe {
            (self.functions.memory_allocate)(&mut pointer, bytes)
        })?;
        Ok(CudaBuffer {
            pointer,
            free: self.functions.memory_free,
        })
    }

    fn copy_host_to_device(
        &self,
        destination: CuDevicePtr,
        source: *const c_void,
        bytes: usize,
    ) -> Result<(), String> {
        // SAFETY: source references bytes bytes of initialized host input; destination was allocated.
        check_cuda("cuMemcpyHtoD_v2", unsafe {
            (self.functions.copy_host_to_device)(destination, source, bytes)
        })
    }

    fn copy_device_to_host(
        &self,
        destination: *mut c_void,
        source: CuDevicePtr,
        bytes: usize,
    ) -> Result<(), String> {
        // SAFETY: destination references writable output storage; source was allocated on this device.
        check_cuda("cuMemcpyDtoH_v2", unsafe {
            (self.functions.copy_device_to_host)(destination, source, bytes)
        })
    }

    fn load_ptx(&self, ptx: &str) -> Result<CudaModule, String> {
        let ptx = CString::new(ptx).map_err(|_| "PTX contains an interior NUL byte".to_owned())?;
        let mut module = ptr::null_mut();
        // SAFETY: ptx is NUL-terminated and remains alive for the synchronous load call.
        check_cuda("cuModuleLoadData", unsafe {
            (self.functions.module_load_data)(&mut module, ptx.as_ptr().cast::<c_void>())
        })?;
        Ok(CudaModule {
            raw: module,
            unload: self.functions.module_unload,
        })
    }

    fn get_function(&self, module: &CudaModule, name: &CStr) -> Result<CuFunction, String> {
        let mut function = ptr::null_mut();
        // SAFETY: module is loaded and name is a valid NUL-terminated kernel name.
        check_cuda("cuModuleGetFunction", unsafe {
            (self.functions.module_get_function)(&mut function, module.raw, name.as_ptr())
        })?;
        Ok(function)
    }

    fn launch(
        &self,
        function: CuFunction,
        grid_x: u32,
        parameters: *mut *mut c_void,
    ) -> Result<(), String> {
        // SAFETY: kernel parameters point to live arguments matching the PTX signature.
        check_cuda("cuLaunchKernel", unsafe {
            (self.functions.launch_kernel)(
                function,
                grid_x,
                1,
                1,
                BLOCK_SIZE,
                1,
                1,
                0,
                ptr::null_mut(),
                parameters,
                ptr::null_mut(),
            )
        })
    }

    fn synchronize(&self) -> Result<(), String> {
        // SAFETY: cuCtxSynchronize uses the current context created by this backend.
        check_cuda("cuCtxSynchronize", unsafe {
            (self.functions.context_synchronize)()
        })
    }
}

struct CudaContext {
    raw: CuContext,
    destroy: CuContextDestroy,
}

impl Drop for CudaContext {
    fn drop(&mut self) {
        // SAFETY: this handle was returned by cuCtxCreate_v2 and is destroyed once.
        let _ = unsafe { (self.destroy)(self.raw) };
    }
}

struct CudaBuffer {
    pointer: CuDevicePtr,
    free: CuMemoryFree,
}

impl Drop for CudaBuffer {
    fn drop(&mut self) {
        // SAFETY: this device pointer was returned by cuMemAlloc_v2 and is freed once.
        let _ = unsafe { (self.free)(self.pointer) };
    }
}

struct CudaModule {
    raw: CuModule,
    unload: CuModuleUnload,
}

impl Drop for CudaModule {
    fn drop(&mut self) {
        // SAFETY: this module was returned by cuModuleLoadData and is unloaded once.
        let _ = unsafe { (self.unload)(self.raw) };
    }
}

fn check_cuda(operation: &str, status: c_int) -> Result<(), String> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!(
            "CUDA driver {operation} failed with status {status}"
        ))
    }
}

unsafe fn load_function<T: Copy>(
    library: &DynamicLibrary,
    name: &'static CStr,
) -> Result<T, String> {
    let address = library.symbol(name)?;
    if size_of::<T>() != size_of::<*mut c_void>() {
        return Err(format!("CUDA function pointer size mismatch for {name:?}"));
    }
    // SAFETY: the CUDA symbol name selects the exact function type T declared above.
    Ok(unsafe { transmute_copy(&address) })
}

struct DynamicLibrary(*mut c_void);

impl DynamicLibrary {
    fn open() -> Result<Self, String> {
        #[cfg(windows)]
        {
            const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0000_0800;
            let name = [
                b'n' as u16,
                b'v' as u16,
                b'c' as u16,
                b'u' as u16,
                b'd' as u16,
                b'a' as u16,
                b'.' as u16,
                b'd' as u16,
                b'l' as u16,
                b'l' as u16,
                0,
            ];
            // SAFETY: name is a NUL-terminated wide string; the system32-only flag prevents arbitrary DLL search.
            let handle = unsafe {
                windows_loader::load_library(name.as_ptr(), LOAD_LIBRARY_SEARCH_SYSTEM32)
            };
            if handle.is_null() {
                return Err("CUDA driver library nvcuda.dll is unavailable".to_owned());
            }
            return Ok(Self(handle));
        }

        #[cfg(target_os = "linux")]
        {
            let name = c"libcuda.so.1";
            // SAFETY: name is NUL-terminated and RTLD_NOW requests eager symbol resolution.
            let handle = unsafe { linux_loader::open(name.as_ptr(), 2) };
            if handle.is_null() {
                return Err("CUDA driver library libcuda.so.1 is unavailable".to_owned());
            }
            return Ok(Self(handle));
        }

        #[allow(unreachable_code)]
        Err("CUDA driver loading is unsupported on this operating system".to_owned())
    }

    fn symbol(&self, name: &'static CStr) -> Result<*mut c_void, String> {
        #[cfg(windows)]
        {
            // SAFETY: the library handle is live and name is a NUL-terminated export name.
            let symbol = unsafe { windows_loader::get_proc(self.0, name.as_ptr()) };
            if symbol.is_null() {
                return Err(format!("CUDA driver export {name:?} is unavailable"));
            }
            return Ok(symbol);
        }

        #[cfg(target_os = "linux")]
        {
            // SAFETY: the library handle is live and name is a NUL-terminated export name.
            let symbol = unsafe { linux_loader::symbol(self.0, name.as_ptr()) };
            if symbol.is_null() {
                return Err(format!("CUDA driver export {name:?} is unavailable"));
            }
            return Ok(symbol);
        }

        #[allow(unreachable_code)]
        Err("CUDA driver symbol lookup is unsupported on this operating system".to_owned())
    }
}

impl Drop for DynamicLibrary {
    fn drop(&mut self) {
        #[cfg(windows)]
        // SAFETY: the handle was returned by LoadLibraryExW and is closed once.
        unsafe {
            let _ = windows_loader::free_library(self.0);
        }
        #[cfg(target_os = "linux")]
        // SAFETY: the handle was returned by dlopen and is closed once.
        unsafe {
            let _ = linux_loader::close(self.0);
        }
    }
}

#[cfg(windows)]
mod windows_loader {
    use super::{c_char, c_void};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
        fn FreeLibrary(module: *mut c_void) -> i32;
    }

    pub(super) unsafe fn load_library(name: *const u16, flags: u32) -> *mut c_void {
        // SAFETY: caller provides a NUL-terminated system DLL name.
        unsafe { LoadLibraryExW(name, std::ptr::null_mut(), flags) }
    }

    pub(super) unsafe fn get_proc(module: *mut c_void, name: *const c_char) -> *mut c_void {
        // SAFETY: caller provides a live module handle and a NUL-terminated export name.
        unsafe { GetProcAddress(module, name) }
    }

    pub(super) unsafe fn free_library(module: *mut c_void) -> i32 {
        // SAFETY: caller provides a live LoadLibraryExW handle.
        unsafe { FreeLibrary(module) }
    }
}

#[cfg(target_os = "linux")]
mod linux_loader {
    use super::{c_char, c_void};

    #[link(name = "dl")]
    unsafe extern "C" {
        fn dlopen(name: *const c_char, flags: i32) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> i32;
    }

    pub(super) unsafe fn open(name: *const c_char, flags: i32) -> *mut c_void {
        // SAFETY: caller provides a NUL-terminated shared-library name.
        unsafe { dlopen(name, flags) }
    }

    pub(super) unsafe fn symbol(handle: *mut c_void, name: *const c_char) -> *mut c_void {
        // SAFETY: caller provides a live dlopen handle and a NUL-terminated export name.
        unsafe { dlsym(handle, name) }
    }

    pub(super) unsafe fn close(handle: *mut c_void) -> i32 {
        // SAFETY: caller provides a live dlopen handle.
        unsafe { dlclose(handle) }
    }
}
