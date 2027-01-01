use core::{alloc::GlobalAlloc, cell::UnsafeCell, marker::PhantomPinned, pin::Pin, ptr::{null, null_mut}};

use crate::heap::{SYSTEM_HEAP_SIZE, SYSTEM_PAGE_TABLE_LEN, USER_PAGE_TABLE_LEN, allocator::{AllocatorMode::User, MemPageSize::{SZ_128, SZ_256, SZ_512, SZ_1024}}, is_heap_config_correct, utils::{sys_heap_start, user_heap_start}};

//pub(crate) static mut ALLOCATOR: Pin<&'static mut TinyPageAllocator> = todo!();

/// Represents the current mode that the heap allocator is in
//pub(crate) static mut ALLOCATOR_MODE: AllocatorMode = System;

/// Represents the type of heap memory that will be provided by
/// the allocator
#[derive(Clone, Copy)]
#[repr(u8)]
pub(crate) enum AllocatorMode {
    /// Allocates memory from the user heap zone. Used for generic, non-critical purposes
    User,

    /// Allocates memory from the system heap zone. Used for crictical scenarios where speed
    /// and efficiency is required and supports special operations
    System
}

/// Represents the page required for a specific memory allocation
pub(self) type AllocationStrategy = (u8, u8, u8, u8);

/// Represnts the page size of the heap memory provided
#[derive(Clone, Copy)]
#[allow(non_camel_case_types)]
#[repr(u8)]
pub enum MemPageSize {
    /// 128 Byte Page
    SZ_128  = 28,

    /// 256 Byte Page
    SZ_256  = 29,

    /// 512 Byte Page
    SZ_512  = 30,

    /// 1024 Byte Page
    SZ_1024 = 31
}

impl MemPageSize {
    /// Returns the OR'ed value of all the supported size classes/bitfields
    pub(self) const fn combined_tag_value() -> usize {
        1 << SZ_128 as usize |
        1 << SZ_256 as usize |
        1 << SZ_512 as usize |
        1 << SZ_1024 as usize
    }

    /// Returns the page size in bytes
    pub(super) const fn as_size_in_bytes(self) -> usize {
        match self {
            SZ_128 => 128,
            SZ_256 => 256,
            SZ_512 => 512,
            SZ_1024 => 1024
        }
    }

    /// Returns `MemPageSize` from bytes
    /// 
    /// # Safety
    /// `size` must be 128, 256, 512 or 1024. Other values are invalid
    pub(super) const unsafe fn from_size_in_bytes(size: usize) -> Self {
        match size {
            128 => SZ_128,
            256 => SZ_256,
            512 => SZ_512,
            1024 => SZ_1024,
            _ => unreachable!()
        }
    }
}

/// Represents an address that is tagged with the page size
/// 
/// Since the upper 4 bits of the system are meant to be unused, this lets us do some
/// fun optimisations
pub(self) struct TaggedMemAddress(usize, PhantomPinned);

impl TaggedMemAddress {
    /// Returns a `TaggedMemAddress` that signifies that it doesnt contain any
    /// valid physical address, meaning its unused (default, starting state)
    pub(self) const fn unused() -> Self {
        Self(0, PhantomPinned)
    }

    /// Returns a `TaggedMemAddress` that signifies that it doesnt contain any
    /// valid physical address, meaning its reserved (currently, it doesnt mean anything)
    pub(self) const fn reserved() -> Self {
        Self(usize::MAX, PhantomPinned)
    }

    /// Returns a `TaggedMemAddress` thats created by tagging the provided physical address
    /// with the provided page size.
    /// 
    /// # Safety
    /// Physical address must be within the heap zone bounds.
    pub(self) unsafe fn tag_address_with(page_size: MemPageSize, physical_address: usize) -> Self {
        Self(
            physical_address | (1 << page_size as usize),
            PhantomPinned
        )
    }

    /// Returns the tagged address
    ///
    /// # Safety
    /// If `TaggedMemAddress` is unused or reserved, it returns an invalid tagged address
    /// that **must not be used to obtain a physical address!**
    pub(self) unsafe fn get_tagged_address(&self) -> usize {
        self.0
    }

    /// Returns the physical address
    /// 
    /// # Safety
    /// If `TaggedMemAddress` is unused or reserved, it returns an invalid physical address
    /// that **must not be dereferenced!**
    pub(self) unsafe fn get_actual_address(&self) -> usize {
        if self.0 == TaggedMemAddress::reserved().0 {
            return TaggedMemAddress::reserved().0;
        }

        if self.0 == TaggedMemAddress::unused().0 {
            return TaggedMemAddress::unused().0;
        }

        let tagged_addr;
        let tag;

        unsafe {
            tagged_addr = self.get_tagged_address();
            tag = self.get_tagged_address() & MemPageSize::combined_tag_value();
        }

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

    /// Returns the size of the page associated with the given `TaggedMemAddress`
    /// 
    /// # Safety
    /// If `TaggedMemAddress` is unused or reserved, it returns an **invalid page size!**
    pub(self) unsafe fn get_page_size_in_bytes(&self) -> usize {
        if self.0 == TaggedMemAddress::reserved().0 {
            return TaggedMemAddress::reserved().0;
        }

        if self.0 == TaggedMemAddress::unused().0 {
            return TaggedMemAddress::unused().0;
        }

        let tag;

        unsafe {
            tag = self.get_tagged_address() & MemPageSize::combined_tag_value();
        }

        if tag == 1 << SZ_128 as usize {
            SZ_128.as_size_in_bytes()
        } else if tag == 1 << SZ_256 as usize {
            SZ_256.as_size_in_bytes()
        } else if tag == 1 << SZ_512 as usize {
            SZ_512.as_size_in_bytes()
        } else if tag == 1 << SZ_1024 as usize {
            SZ_1024.as_size_in_bytes()
        } else {
            unreachable!()
        }
    }
}

pub struct TinyPageAllocator {
    user_page_table: UnsafeCell<[TaggedMemAddress; USER_PAGE_TABLE_LEN]>,
    user_page_table_len: UnsafeCell<usize>,

    system_page_table: UnsafeCell<[TaggedMemAddress; SYSTEM_PAGE_TABLE_LEN]>,
    system_page_table_len: UnsafeCell<usize>,

    mode: UnsafeCell<AllocatorMode>,

    _pin: PhantomPinned
}

impl<'a> TinyPageAllocator {
    pub fn init() -> Pin<&'a mut Self> {
        unsafe {
            let sys_heap_ptr = sys_heap_start() as *mut Self;

            sys_heap_ptr.write(Self {
                user_page_table: UnsafeCell::new([const { TaggedMemAddress::unused() }; USER_PAGE_TABLE_LEN]),
                user_page_table_len: UnsafeCell::new(0),

                system_page_table: UnsafeCell::new([const { TaggedMemAddress::unused() }; SYSTEM_PAGE_TABLE_LEN]),
                system_page_table_len: UnsafeCell::new(0),

                mode: UnsafeCell::new(AllocatorMode::System),
                _pin: PhantomPinned
            });

            let pinned_ref = Pin::new_unchecked(&mut *sys_heap_ptr);

            let allocator_size = TinyPageAllocator::get_mem_required(size_of::<TinyPageAllocator>());

            // Allocator size must not exceed 25% of the system heap!
            // You better optimize this allocator!
            if allocator_size > SYSTEM_HEAP_SIZE / 4 && !is_heap_config_correct() {
                panic!();
            }

            pinned_ref.allocate(
                MemPageSize::from_size_in_bytes(allocator_size),
                MemPageSize::from_size_in_bytes(allocator_size)
            );

            *pinned_ref.mode.as_mut_unchecked() = AllocatorMode::User;

            pinned_ref
        }
    }

    pub fn reset(self: &mut Pin<&mut Self>) {
        self.set(Self {
            user_page_table: UnsafeCell::new([const { TaggedMemAddress::unused() }; USER_PAGE_TABLE_LEN]),
            user_page_table_len: UnsafeCell::new(0),

            system_page_table: UnsafeCell::new([const { TaggedMemAddress::unused() }; SYSTEM_PAGE_TABLE_LEN]),
            system_page_table_len: UnsafeCell::new(0),

            mode: UnsafeCell::new(AllocatorMode::System),
            _pin: PhantomPinned
        });
    }

    /// Gets the amount of memory to be allocated, which is one of the
    /// supported page sizes
    /// 
    /// # Safety
    /// `size` should be less than or equal to the largest available page size
    pub(self) unsafe fn get_mem_required(size: usize) -> usize {
        if SZ_1024.as_size_in_bytes() - size < SZ_512.as_size_in_bytes() {
            SZ_1024.as_size_in_bytes()
        } else if SZ_512.as_size_in_bytes() - size < SZ_256.as_size_in_bytes() {
            SZ_512.as_size_in_bytes()
        } else if SZ_256.as_size_in_bytes() - size < SZ_128.as_size_in_bytes() {
            SZ_256.as_size_in_bytes()
        } else {
            SZ_128.as_size_in_bytes()
        }
    }

    /// Gets the maximum amount of page table entries available
    pub(self) fn get_max_page_table_len(self: &Pin<&Self>) -> usize {
        unsafe {
            if let User = self.mode.as_ref_unchecked() {
                USER_PAGE_TABLE_LEN
            } else {
                SYSTEM_PAGE_TABLE_LEN
            }
        }
    }

    /// Gets the number of page table entries currently used
    pub(self) fn get_page_table_len(self: &Pin<&Self>) -> usize {
        unsafe {
            if let User = self.mode.as_ref_unchecked() {
                *self.user_page_table_len.as_ref_unchecked()
            } else {
                *self.system_page_table_len.as_ref_unchecked()
            }
        }
    }

    /// Gets a mutable ref to the number of currently used page table entries
    pub(self) fn get_page_table_len_as_mut<'b>(self: &'b Pin<&Self>) -> Pin<&'b mut usize> {
        unsafe {
            if let User = self.mode.as_ref_unchecked() {
                Pin::new_unchecked(self.user_page_table_len.as_mut_unchecked())
            } else {
                Pin::new_unchecked(self.system_page_table_len.as_mut_unchecked())
            }
        }
    }

    /// Gets a copy of a specified page table entry
    /// 
    /// # Safety
    /// `index` must be less than `USER_PAGE_TABLE_LEN` for obtaining `User` page table entries and<br>
    /// `index` must be less than `SYSTEM_PAGE_TABLE_LEN` for obtaining `System` page table entries
    pub(self) unsafe fn get_page_table_entry(
        self: &Pin<&Self>,
        index: usize
    ) -> TaggedMemAddress {
        unsafe {
            if let User = self.mode.as_ref_unchecked() {
                TaggedMemAddress(self.user_page_table.as_ref_unchecked()[index].0, PhantomPinned)
            } else {
                TaggedMemAddress(self.system_page_table.as_ref_unchecked()[index].0, PhantomPinned)
            }
        }
    }

    /// Gets a ref to the specified page table entry
    /// 
    /// # Safety
    /// `index` must be less than `USER_PAGE_TABLE_LEN` for obtaining `User` page table entries and<br>
    /// `index` must be less than `SYSTEM_PAGE_TABLE_LEN` for obtaining `System` page table entries
    pub(self) unsafe fn get_page_table_entry_as_ref<'b>(
        self: &'b Pin<&Self>,
        index: usize
    ) -> Pin<&'b TaggedMemAddress> {
        unsafe {
            if let User = self.mode.as_ref_unchecked() {
                Pin::new_unchecked(&self.user_page_table.as_ref_unchecked()[index])
            } else {
                Pin::new_unchecked(&self.system_page_table.as_ref_unchecked()[index])
            }
        }
    }

    /// Gets a mutable ref to the specified page table entry
    /// 
    /// # Safety
    /// `index` must be less than `USER_PAGE_TABLE_LEN` for obtaining `User` page table entries and<br>
    /// `index` must be less than `SYSTEM_PAGE_TABLE_LEN` for obtaining `System` page table entries
    pub(self) unsafe fn get_page_table_entry_as_mut<'b>(
        self: &'b Pin<&Self>,
        index: usize
    ) -> Pin<&'b mut TaggedMemAddress> {
        unsafe {
            if let User = self.mode.as_ref_unchecked() {
                Pin::new_unchecked(&mut self.user_page_table.as_mut_unchecked()[index])
            } else {
                Pin::new_unchecked(&mut self.system_page_table.as_mut_unchecked()[index])
            }
        }
    }

    /// Increments the number of page table entries currently used
    /// and appends an entry to the page table
    /// 
    /// # Safety
    /// `entry` must contain a valid address
    pub(self) unsafe fn add_page_table_entry(
        self: &Pin<&mut Self>,
        entry: TaggedMemAddress
    ) {
        let this = self.as_ref();

        let mut len = this.get_page_table_len_as_mut();

        unsafe {
            let mut table_entry = this
                .get_page_table_entry_as_mut(this.get_page_table_len());

            table_entry.set(entry);
        }

        len.set(this.get_page_table_len() + 1);
    }

    /// Decrements the number of page table entries currently used
    /// and removes the entry that matches
    /// 
    /// # Safety
    /// `entry` must contain a valid address
    pub(self) unsafe fn remove_page_table_entry(self: &Pin<&mut Self>, entry: TaggedMemAddress) {
        let this = self.as_ref();

        let mut len = this.get_page_table_len_as_mut();

        unsafe {
            for i in 0..this.get_page_table_len() {
                if this.get_page_table_entry_as_ref(i).get_tagged_address() == entry.get_tagged_address() {
                    this
                        .get_page_table_entry_as_mut(i)
                        .set(this.get_page_table_entry(this.get_page_table_len() - 1));

                    len.set(this.get_page_table_len() - 1);
                    break;
                }
            }
        }
    }

    /// Gets the starting physical address of a chosen page (using the index)
    /// whose size & alignment is equal to the provided page size
    /// 
    /// # Safety
    /// `page_index` must be less than `USER_PAGE_TABLE_LEN` for obtaining `User` page address and<br>
    /// `page_index` must be less than `SYSTEM_PAGE_TABLE_LEN` for obtaining `System` page address
    pub(self) unsafe fn get_aligned_page_address(
        self: &Pin<&Self>,
        page_size: MemPageSize,
        page_index: usize
    ) -> usize {
        unsafe {
            if let User = self.mode.as_ref_unchecked() {
                user_heap_start() + (page_size.as_size_in_bytes() * page_index)
            } else {
                sys_heap_start() + (page_size.as_size_in_bytes() * page_index)
            }
        }
    }

    /// Generates an allocation strategy based on the given allocation size.
    /// 
    /// # Safety
    /// `size` should be less than or equal to the largest available page size
    pub(self) unsafe fn get_allocation_strategy(size: usize) -> AllocationStrategy {
        let mut result = (0, 0, 0, 0);
        let rounded_size = unsafe { Self::get_mem_required(size) };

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

    /// Gets the starting physical address of the first available page
    /// whose size & alignment is specified
    /// 
    /// # Safety
    /// Page alignment must be greater than equal to the page size
    /// 
    /// Returns a nullptr if the heap is full
    pub(self) unsafe fn get_first_unused_aligned_page_address(
        self: &Pin<&Self>,
        page_size: MemPageSize,
        page_alignment: MemPageSize
    ) -> usize {
        unsafe {
            let factor = page_alignment.as_size_in_bytes() >>
                (page_size.as_size_in_bytes().trailing_zeros() as usize);

            let heap_size = self.get_max_page_table_len() * SZ_128.as_size_in_bytes();
            'candidate: for page_index in 0..(heap_size / page_alignment.as_size_in_bytes()) {
                let candidate = self.get_aligned_page_address(
                    page_size,
                    page_index * factor
                );

                for i in 0..self.get_page_table_len() {
                    let used_start = self.get_page_table_entry_as_ref(i).get_actual_address();
                    let used_end = used_start + self.get_page_table_entry_as_ref(i).get_page_size_in_bytes();

                    if candidate < used_end && candidate + page_size.as_size_in_bytes() > used_start {
                        continue 'candidate;
                    }
                }

                return candidate;
            }

            null::<usize>() as usize
        }
    }

    /// Allocates a chunk of memory satisfying the provided constraints
    /// 
    /// # Safety
    /// Returns nullptr if the heap is full or if alignment is less than the size requested
    pub unsafe fn allocate(
        self: &Pin<&mut Self>,
        size: MemPageSize,
        alignment: MemPageSize
    ) -> *mut u8 {
        unsafe {
            if alignment.as_size_in_bytes() < size.as_size_in_bytes() {
                return null_mut();
            }

            let mem_size = Self::get_mem_required(size.as_size_in_bytes());
            let allocation_strategy = Self::get_allocation_strategy(mem_size);

            let page_address: usize =
                if allocation_strategy.0 > 0 {
                    self.as_ref().get_first_unused_aligned_page_address(SZ_1024, alignment)
                } else if allocation_strategy.1 > 0 {
                    self.as_ref().get_first_unused_aligned_page_address(SZ_512, alignment)
                } else if allocation_strategy.2 > 0 {
                    self.as_ref().get_first_unused_aligned_page_address(SZ_256, alignment)
                } else {
                    self.as_ref().get_first_unused_aligned_page_address(SZ_128, alignment)
                };

            if page_address == null::<usize>() as usize {
                return null_mut();
            }

            self.add_page_table_entry(TaggedMemAddress::tag_address_with(size, page_address));
            page_address as *mut u8
        }
    }
}

unsafe impl GlobalAlloc for Pin<&mut TinyPageAllocator> {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        unsafe {
            let alignment = match layout.align() {
                1024 => SZ_1024,
                512 => SZ_512,
                256 => SZ_256,
                _ => SZ_128
            };

            let size =
                MemPageSize::from_size_in_bytes(TinyPageAllocator::get_mem_required(layout.size()));
            self.allocate(size, alignment)
        }
    }

    unsafe fn alloc_zeroed(&self, layout: core::alloc::Layout) -> *mut u8 {
        todo!()
    }

    unsafe fn dealloc(&self, ptr: *mut u8, _layout: core::alloc::Layout) {
        todo!()
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: core::alloc::Layout, new_size: usize) -> *mut u8 {
        todo!()
    }
}