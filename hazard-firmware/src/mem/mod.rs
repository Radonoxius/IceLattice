pub mod heap;
pub mod allocator;

pub(in self) const HEAP_SIZE: usize = 0x1000;
pub(in self) const SYSTEM_HEAP_SIZE: usize = 0x400;

pub const USER_HEAP_SIZE: usize = HEAP_SIZE - SYSTEM_HEAP_SIZE;

pub(in self) const PAGE_TABLE_LEN: usize = USER_HEAP_SIZE >> 7;