pub const HZ3_CORE_ROM_BASE: *const usize = 0x0 as *const usize;
pub const HZ3_CORE_ROM_LEN: usize = 0x8000;

pub const HZ3_CORE_SRAM_BASE: *mut usize = 0x8000 as *mut usize;
pub const HZ3_CORE_SRAM_LEN: usize = 0x8000;

pub const HZ3_CORES_RESET_BASE: *mut usize = 0x1_8000 as *mut usize;
pub const HZ3_CORES_RESET_LEN: usize = 0x10;

pub const LED_CNTL_OUTR: *mut usize = 0x1_8140 as *mut usize;
pub const SWITCH_CNTL_IN_IRQCLRR: *mut usize = 0x1_8144 as *mut usize;
