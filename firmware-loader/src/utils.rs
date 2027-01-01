use std::{fs::OpenOptions, io::{Error, ErrorKind::InvalidInput, Read, Result}, ptr::{null_mut, write_volatile}};

use libc::{MAP_FAILED, MAP_SHARED, O_RDWR, O_SYNC, PROT_READ, PROT_WRITE, c_char, mmap, off_t, open};
use std::ptr::copy_nonoverlapping;

pub(crate) const FIRMWARE_SEARCH_PATH: &str = "/lib/firmware/icelattice";
pub(crate) const FIRMWARE_BIN_NAME: &str = "hazard3.bin";

const LW_HPS_TO_FPGA_BASE: usize = 0xFF20_0000;
const LW_HPS_TO_FPGA_SPAN: usize = 0x0020_0000;

const HPS_TO_FPGA_BASE: usize = 0xC000_0000;
const HPS_TO_FPGA_SPAN: usize = 0x3C00_0000;

const HZ3_BOOT_ROM_BASE: usize = 0x0;
const HZ3_BOOT_ROM_LEN: usize = 0x8000;

const HZ3_RESET_PIO_BASE: usize = 0x0;
const _HZ3_RESET_PIO_LEN: usize = 0x10;

/// Reads the firmware binary from the SD card, aka the disk
pub(crate) fn read_firmware_from_disk() -> Result<Vec<u8>> {
    let mut bin: Vec<u8> = Vec::with_capacity(HZ3_BOOT_ROM_LEN);

    let res_file = OpenOptions::new()
        .read(true)
        .open(
            format!("{FIRMWARE_SEARCH_PATH}/{FIRMWARE_BIN_NAME}")
        );

    match res_file {
        Ok(mut file) => {
            let res_count = file.read_to_end(&mut bin);

            match res_count {
                Ok(count) => {
                    if count == 0 || count > HZ3_BOOT_ROM_LEN {
                        Err(Error::new(InvalidInput, "Invalid binary size!"))
                    } else {
                        Ok(bin)
                    }
                },
                Err(e) => Err(e)
            }
        },
        Err(e) => Err(e)
    }
}

/// Maps the LWAXI Bus address range to the program's VM and retuns the
/// starting address of the VMA
pub(crate) fn map_lwaxi_bus() -> Result<usize> {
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

/// Maps the Full AXI Bus address range to the program's VM and retuns the
/// starting address of the VMA
pub(crate) fn map_axi_bus() -> Result<usize> {
    unsafe {
        let devmem_fd = open(
            b"/dev/mem\0".as_ptr() as *const c_char,
            O_RDWR | O_SYNC
        );
        if devmem_fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let axi_base = mmap(
            null_mut(),
            HPS_TO_FPGA_SPAN,
            PROT_READ | PROT_WRITE,
            MAP_SHARED,
            devmem_fd,
            HPS_TO_FPGA_BASE as off_t,
        );
        if axi_base == MAP_FAILED {
            return Err(std::io::Error::last_os_error());
        }

        Ok(axi_base as usize)
    }
}

/// Writes (or Flashes) the firmware binary to the Hazard core's "ROM"
pub(crate) fn flash_firmware(bin: Vec<u8>, axi_base: usize) -> Result<()> {
    unsafe {
        let axi_base = axi_base as *mut u8;
        let hz3_rom = axi_base.byte_add(HZ3_BOOT_ROM_BASE);
        let main_firmware_len = bin.len().min(HZ3_BOOT_ROM_LEN);

        copy_nonoverlapping(bin.as_ptr(), hz3_rom, main_firmware_len);
    }

    Ok(())
}

/// Starts the Hazard3 core
pub(crate) unsafe fn start_hazard_core(lwaxi_base: usize) {
    unsafe {
        let lwaxi_base = lwaxi_base as *mut u32;
        let hz3_reset_datar = lwaxi_base.byte_add(HZ3_RESET_PIO_BASE);

        // Core reset is active low; Writing 1 releases the core from reset
        write_volatile(hz3_reset_datar, 0x1);
    }
}
