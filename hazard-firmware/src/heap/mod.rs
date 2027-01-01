use crate::heap::{MemPageSize::SZ_128, allocator::MemPageSize, utils::{__heap_start, _heap_size}};

pub(self) mod utils;
pub mod allocator;

/// Represents the size of the total available heap
pub(self) const HEAP_SIZE: usize = 0x1800;
/// Represents the size of the system heap zone
pub(self) const SYSTEM_HEAP_SIZE: usize = 0x800;

/// Represents the size of the user heap zone
pub(self) const USER_HEAP_SIZE: usize = HEAP_SIZE - SYSTEM_HEAP_SIZE;

/// Represents the log to base 2 of the smallest available page size
pub(self) const LOG2_SMALLEST_PAGE_SIZE: usize = SZ_128.as_size_in_bytes().trailing_zeros() as usize;

/// Represents the number of page table entries required to address the user heap
pub(self) const USER_PAGE_TABLE_LEN: usize = USER_HEAP_SIZE >> LOG2_SMALLEST_PAGE_SIZE;
/// Represents the number of page table entries required to address the system heap
pub(self) const SYSTEM_PAGE_TABLE_LEN: usize = SYSTEM_HEAP_SIZE >> LOG2_SMALLEST_PAGE_SIZE;

/// Returns true **at runtime** if the machine heap configuration matches with
/// the `heap` module settings
pub fn is_heap_config_correct() -> bool {
    HEAP_SIZE == &raw const _heap_size as usize &&
    __heap_start() % 1024 == 0
}