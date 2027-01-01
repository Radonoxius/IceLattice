pub const HZ3_CORE_ROM_BASE: *const usize = 0x0 as *const usize;
pub const HZ3_CORE_ROM_LEN: usize = 0x8000;

pub const HZ3_CORE_SRAM_BASE: *mut usize = 0x20_0000 as *mut usize;
pub const HZ3_CORE_SRAM_LEN: usize = 0x8000;

pub const LED_CNTL_OUTR: *mut usize = 0x40_0000 as *mut usize;
pub const SWITCH_CNTL_IN_IRQCLRR: *mut usize = 0x40_1000 as *mut usize;