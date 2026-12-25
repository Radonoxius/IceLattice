use core::{alloc::GlobalAlloc, marker::PhantomPinned, pin::Pin};

use crate::mem::{PAGE_TABLE_LEN, allocator::MemPageSize::{SZ_128, SZ_256, SZ_512, SZ_1024}, heap::{__heap_start, user_heap_start}};

#[allow(non_camel_case_types)]
#[repr(u8)]
pub enum MemPageSize {
    SZ_128  = 28,
    SZ_256  = 29,
    SZ_512  = 30,
    SZ_1024 = 31
}

impl MemPageSize {
    pub(crate) fn combined_tag_value() -> usize {
        1 << SZ_128 as usize |
        1 << SZ_256 as usize |
        1 << SZ_512 as usize |
        1 << SZ_1024 as usize
    }

    pub(crate) fn as_bytes(self) -> usize {
        match self {
            SZ_128 => 128,
            SZ_256 => 256,
            SZ_512 => 512,
            SZ_1024 => 1024
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct TaggedMemAddress(usize);

impl TaggedMemAddress {
    pub(crate) fn get_tagged_address(&self) -> usize {
        self.0
    }

    pub(crate) unsafe fn get_address(&self) -> usize {
        if self.0 == TaggedMemAddress::reserved().0 {
            return TaggedMemAddress::reserved().0;
        }

        if self.0 == TaggedMemAddress::default().0 {
            return TaggedMemAddress::default().0;
        }

        let tagged_addr = self.get_tagged_address();
        let tag = self.get_tagged_address() & MemPageSize::combined_tag_value();
        
        if tag == 1 << SZ_128 as usize {
            tagged_addr & !(1 << SZ_128 as usize)
        } else if tag == 1 << SZ_256 as usize {
            tagged_addr & !(1 << SZ_256 as usize)
        } else if tag == 1 << SZ_512 as usize {
            tagged_addr & !(1 << SZ_512 as usize)
        } else if tag == 1 << SZ_1024 as usize {
            tagged_addr & !(1 << SZ_1024 as usize)
        } else {
            unreachable!()
        }
    }
}

impl TaggedMemAddress {
    pub(crate) fn reserved() -> Self {
        Self(usize::MAX)
    }
}

impl Default for TaggedMemAddress {
    fn default() -> Self {
        Self(0)
    }
}

pub struct TinyPageAllocator {
    page_table: [TaggedMemAddress; PAGE_TABLE_LEN],

    _pin: PhantomPinned
}

impl<'a> TinyPageAllocator {
    fn init() -> Pin<&'a mut Self> {
        unsafe {
            let allocator_ptr = __heap_start() as *mut Self;

            allocator_ptr.write(Self {
                page_table: [TaggedMemAddress::default(); PAGE_TABLE_LEN],
                _pin: PhantomPinned
            });

            Pin::new_unchecked(&mut *allocator_ptr)
        }
    }

    fn reset(self: Pin<&'a mut Self>) {
        unsafe {
            let allocator_ptr = self.get_unchecked_mut() as *mut Self;

            allocator_ptr.write(Self {
                page_table: [TaggedMemAddress::default(); PAGE_TABLE_LEN],
                _pin: PhantomPinned
            });
        }
    }

    pub(crate) fn round_mem_required(size: usize) -> usize {
        let mut result = 0;

        for i in 1..=PAGE_TABLE_LEN {
            if 128 * i >= size {
                result = i;
                break;
            }
        }

        128 * result
    }

    pub(crate) unsafe fn get_aligned_page_address(
        page_size: MemPageSize,
        page_index: usize
    ) -> usize {
        user_heap_start() + (page_size.as_bytes() * page_index)
    }

    pub(crate) unsafe fn get_page_types_required(size: usize) -> (u8, u8, u8, u8) {
        let mut result = (0, 0, 0, 0);
        let mut rounded_size = Self::round_mem_required(size);

        if rounded_size >= 2048 {
            rounded_size = rounded_size - 2048;
            result = (2, 0, 0, 0);
        }

        if rounded_size & MemPageSize::as_bytes(SZ_1024) == rounded_size {
            result.0 += 1;
        }
        if rounded_size & MemPageSize::as_bytes(SZ_512) == rounded_size {
            result.1 += 1;
        }
        if rounded_size & MemPageSize::as_bytes(SZ_256) == rounded_size {
            result.2 += 1;
        }
        if rounded_size & MemPageSize::as_bytes(SZ_128) == rounded_size {
            result.3 += 1;
        }

        result
    }
}

unsafe impl GlobalAlloc for TinyPageAllocator {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        //let page_size_class = match layout.align() {
        //    1024 => SZ_1024,
        //    512 => SZ_512,
        //    256 => SZ_256,
        //    _ => SZ_128
        //};

        let req_pages = unsafe {
            Self::get_page_types_required(layout.size())
        };

        todo!()
    }

    unsafe fn alloc_zeroed(&self, layout: core::alloc::Layout) -> *mut u8 {
        todo!()
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: core::alloc::Layout) {
        todo!()
    }
}