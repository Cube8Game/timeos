use core::alloc::GlobalAlloc;

use crate::uefi::types::EfiStatus;

use super::boot_services::EfiBootServices;

pub struct EfiAllocator {
    pub boot_services: Option<EfiBootServices>,
}

unsafe impl GlobalAlloc for EfiAllocator {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        let boot_services = match self.boot_services {
            Some(ref bs) => bs,
            None => return core::ptr::null_mut(),
        };
        let mut buffer = core::ptr::null_mut();
        let status = unsafe {
            (boot_services.allocate_pool)(
                super::types::EfiMemoryType::EfiLoaderData,
                layout.size(),
                &mut buffer,
            )
        };
        if status == EfiStatus(0) {
            buffer as *mut u8
        } else {
            core::ptr::null_mut()
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, _layout: core::alloc::Layout) {
        let boot_services = match self.boot_services {
            Some(ref bs) => bs,
            None => return,
        };
        unsafe { (boot_services.free_pool)(ptr as *mut core::ffi::c_void) };
    }
}
