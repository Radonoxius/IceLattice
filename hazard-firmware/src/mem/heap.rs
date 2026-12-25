use crate::mem::{HEAP_SIZE, USER_HEAP_SIZE, SYSTEM_HEAP_SIZE, allocator::TinyPageAllocator};

pub(in super) fn __heap_start() -> usize {
    riscv_rt::heap_start() as usize
}

pub(in super) fn __heap_end() -> usize {
    __heap_start() + HEAP_SIZE
}

pub(crate) fn sys_heap_start() -> usize {
    __heap_start() + size_of::<TinyPageAllocator>()
}

pub(crate) fn sys_heap_end() -> usize {
    __heap_start() + SYSTEM_HEAP_SIZE
}

pub fn user_heap_start() -> usize {
    __heap_start() + SYSTEM_HEAP_SIZE
}

pub fn user_heap_end() -> usize {
    user_heap_start() + USER_HEAP_SIZE
}

unsafe extern "C" {
    static _heap_size: u8;
}

pub fn heap_config_check() -> bool {
    HEAP_SIZE == &raw const _heap_size as usize
}