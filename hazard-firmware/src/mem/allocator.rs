use core::{alloc::GlobalAlloc, marker::PhantomPinned, pin::Pin};

use crate::mem::{HEAP_SIZE, PAGE_TABLE_LEN, SYSTEM_HEAP_SIZE, USER_HEAP_SIZE, allocator::{AllocatorMode::User, MemPageSize::{SZ_128, SZ_256, SZ_512, SZ_1024}}, heap::{__heap_start, sys_heap_start, user_heap_start}};

pub(crate) static mut ALLOCATOR_MODE: AllocatorMode = User;

#[repr(u8)]
pub(crate) enum AllocatorMode {
    User,
    System
}

pub(self) type AllocationStrategy = (u8, u8, u8, u8);

#[allow(non_camel_case_types)]
#[repr(u8)]
pub(self) enum MemPageSize {
    SZ_128  = 28,
    SZ_256  = 29,
    SZ_512  = 30,
    SZ_1024 = 31
}

impl MemPageSize {
    pub(self) fn combined_tag_value() -> usize {
        1 << SZ_128 as usize |
        1 << SZ_256 as usize |
        1 << SZ_512 as usize |
        1 << SZ_1024 as usize
    }

    pub(self) fn as_size_in_bytes(self) -> usize {
        match self {
            SZ_128 => 128,
            SZ_256 => 256,
            SZ_512 => 512,
            SZ_1024 => 1024
        }
    }
}

#[derive(Clone, Copy)]
pub(self) struct TaggedMemAddress(usize);

impl TaggedMemAddress {
    pub(self) fn unused() -> Self {
        Self(0)
    }

    pub(self) fn reserved() -> Self {
        Self(usize::MAX)
    }

    pub(self) fn tag_address_with(page_size: MemPageSize, address: usize) -> Self {
        Self({
            address | (1 << page_size as usize)
        })
    }

    pub(self) fn get_tagged_address(&self) -> usize {
        self.0
    }

    pub(self) unsafe fn get_actual_address(&self) -> usize {
        if self.0 == TaggedMemAddress::reserved().0 {
            return TaggedMemAddress::reserved().0;
        }

        if self.0 == TaggedMemAddress::unused().0 {
            return TaggedMemAddress::unused().0;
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

pub struct TinyPageAllocator {
    page_table: [TaggedMemAddress; PAGE_TABLE_LEN],
    len: usize,

    _pin: PhantomPinned
}

impl<'a> TinyPageAllocator {
    pub fn init() -> Pin<&'a mut Self> {
        unsafe {
            let allocator_ptr = __heap_start() as *mut Self;

            allocator_ptr.write(Self {
                page_table: [TaggedMemAddress::unused(); PAGE_TABLE_LEN],
                len: 0,

                _pin: PhantomPinned
            });

            let allocator_size = TinyPageAllocator::get_mem_required(size_of::<TinyPageAllocator>());

            // Allocator size must not exceed 256 bytes!
            if allocator_size > 256 {
                panic!();
            }

            let page_0_entry =
                &mut allocator_ptr.as_mut_unchecked().page_table[0] as *mut TaggedMemAddress;

            if allocator_size == 256 {
                let address = TinyPageAllocator::get_aligned_page_address(SZ_256, 0);
                page_0_entry.write(TaggedMemAddress::tag_address_with(SZ_256, address));
            } else {
                let address = TinyPageAllocator::get_aligned_page_address(SZ_128, 0);
                page_0_entry.write(TaggedMemAddress::tag_address_with(SZ_128, address));
            }

            Pin::new_unchecked(&mut *allocator_ptr)
        }
    }

    pub(self) fn reset(self: Pin<&'a mut Self>) {
        unsafe {
            let allocator_ptr = self.get_unchecked_mut() as *mut Self;

            allocator_ptr.write(Self {
                page_table: [TaggedMemAddress::unused(); PAGE_TABLE_LEN],
                len: 0,

                _pin: PhantomPinned
            });
        }
    }

    pub(self) fn get_mem_required(size: usize) -> usize {
        let mut result = 0;

        for i in 1..=PAGE_TABLE_LEN {
            if 128 * i >= size {
                result = i;
                break;
            }
        }

        128 * result
    }

    pub(self) unsafe fn get_aligned_page_address(
        page_size: MemPageSize,
        page_index: usize
    ) -> usize {
        if let User = ALLOCATOR_MODE {
            user_heap_start() + (page_size.as_size_in_bytes() * page_index)
        } else {
            sys_heap_start() + (page_size.as_size_in_bytes() * page_index)
        }
    }

    pub(self) unsafe fn get_allocation_strategy(size: usize) -> AllocationStrategy {
        let mut result = (0, 0, 0, 0);
        let mut rounded_size = Self::get_mem_required(size);

        if rounded_size >= 2048 {
            rounded_size = rounded_size - 2048;
            result = (2, 0, 0, 0);
        }

        if rounded_size & MemPageSize::as_size_in_bytes(SZ_1024) == rounded_size {
            result.0 += 1;
        }
        if rounded_size & MemPageSize::as_size_in_bytes(SZ_512) == rounded_size {
            result.1 += 1;
        }
        if rounded_size & MemPageSize::as_size_in_bytes(SZ_256) == rounded_size {
            result.2 += 1;
        }
        if rounded_size & MemPageSize::as_size_in_bytes(SZ_128) == rounded_size {
            result.3 += 1;
        }

        result
    }

    pub(self) fn __allocate(self: Pin<&'a mut Self>, allocation_strategy: AllocationStrategy) {
        unsafe {
            let get_max_page_count = |page_size: MemPageSize| {
                if let User = ALLOCATOR_MODE {
                    USER_HEAP_SIZE / page_size.as_size_in_bytes()
                } else {
                    SYSTEM_HEAP_SIZE / page_size.as_size_in_bytes()
                }
            };

            let base_address: usize =
                if allocation_strategy.0 > 0 {
                    let mut result = 0;

                    for i in 0..self.len {
                        for j in 0..get_max_page_count(SZ_1024) {
                            if
                                self.page_table[i].get_actual_address() ==
                                TinyPageAllocator::get_aligned_page_address(SZ_1024, j)
                            {
                                result = TinyPageAllocator::get_aligned_page_address(SZ_1024, j);
                                break;
                            }
                        }
                    }

                    result
                } else if allocation_strategy.1 > 0 {
                    let mut result = 0;

                    for i in 0..self.len {
                        for j in 0..get_max_page_count(SZ_512) {
                            if
                                self.page_table[i].get_actual_address() ==
                                TinyPageAllocator::get_aligned_page_address(SZ_512, j)
                            {
                                result = TinyPageAllocator::get_aligned_page_address(SZ_512, j);
                                break;
                            }
                        }
                    }

                    result
                } else if allocation_strategy.2 > 0 {
                    let mut result = 0;

                    for i in 0..self.len {
                        for j in 0..get_max_page_count(SZ_256) {
                            if
                                self.page_table[i].get_actual_address() ==
                                TinyPageAllocator::get_aligned_page_address(SZ_256, j)
                            {
                                result = TinyPageAllocator::get_aligned_page_address(SZ_256, j);
                                break;
                            }
                        }
                    }

                    result
                } else {
                    let mut result = 0;

                    for i in 0..self.len {
                        for j in 0..get_max_page_count(SZ_128) {
                            if
                                self.page_table[i].get_actual_address() ==
                                TinyPageAllocator::get_aligned_page_address(SZ_128, j)
                            {
                                result = TinyPageAllocator::get_aligned_page_address(SZ_128, j);
                                break;
                            }
                        }
                    }

                    result
                };

            if allocation_strategy.0 > 0 {
                
            }
        }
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
            Self::get_allocation_strategy(layout.size())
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