use crate::heap::{HEAP_SIZE, USER_HEAP_SIZE, SYSTEM_HEAP_SIZE};

/// Returns the starting physical address of the heap zone
pub(super) fn __heap_start() -> usize {
    riscv_rt::heap_start() as usize
}

/// Returns the ending physical address of the heap zone
pub(super) fn __heap_end() -> usize {
    __heap_start() + HEAP_SIZE
}

/// Returns the starting physical address of the system heap zone
pub(super) fn sys_heap_start() -> usize {
    __heap_start()
}

/// Returns the ending physical address of the system heap zone
#[allow(unused)]
pub(super) fn sys_heap_end() -> usize {
    __heap_start() + SYSTEM_HEAP_SIZE
}

/// Returns the starting physical address of the user heap zone
pub(super) fn user_heap_start() -> usize {
    __heap_start() + SYSTEM_HEAP_SIZE
}

/// Returns the ending physical address of the user heap zone
#[allow(unused)]
pub(super) fn user_heap_end() -> usize {
    user_heap_start() + USER_HEAP_SIZE
}

unsafe extern "C" {
    pub(super) static _heap_size: u8;
}