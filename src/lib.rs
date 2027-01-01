use std::{io::Result, ptr::null_mut};

use libc::{MAP_FAILED, MAP_SHARED, O_RDWR, O_SYNC, PROT_READ, PROT_WRITE, c_char, mmap, off_t, open};

pub const LW_HPS_TO_FPGA_BASE: usize = 0xFF20_0000;
pub const LW_HPS_TO_FPGA_SPAN: usize = 0x0020_0000;

pub const LED_OUT_REGISTER_OFFSET: usize = 0x4_0000;
pub const SWITCH_IN_REGISTER_OFFSET: usize = 0x4_1000;

/// Maps the LWAXI Bus address range to the program's VM and retuns the
/// starting address of the VMA
pub fn map_lwaxi_bus() -> Result<usize> {
    unsafe {
        let devmem_fd = open(
            b"/dev/mem\0".as_ptr() as *const c_char,
            O_RDWR | O_SYNC
        );
        if devmem_fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let lwaxi_base = mmap(
            null_mut(),
            LW_HPS_TO_FPGA_SPAN,
            PROT_READ | PROT_WRITE,
            MAP_SHARED,
            devmem_fd,
            LW_HPS_TO_FPGA_BASE as off_t,
        );
        if lwaxi_base == MAP_FAILED {
            return Err(std::io::Error::last_os_error());
        }

        Ok(lwaxi_base as usize)
    }
}