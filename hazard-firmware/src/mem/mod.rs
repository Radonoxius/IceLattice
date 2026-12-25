pub mod heap;
pub mod allocator;

pub const HEAP_SIZE: usize = 0x1000;
pub const SYSTEM_HEAP_SIZE: usize = 0x400;

pub const USER_HEAP_SIZE: usize = HEAP_SIZE - SYSTEM_HEAP_SIZE;

pub(in self) const PAGE_TABLE_LEN: usize = HEAP_SIZE >> 7;