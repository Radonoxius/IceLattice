use std::io::Result;

pub(crate) mod utils;

use utils::{
    FIRMWARE_BIN_NAME,
    FIRMWARE_SEARCH_PATH,
    flash_firmware,
    map_lwaxi_bus,
    read_firmware_from_disk,
    start_hazard_core
};

use crate::utils::map_axi_bus;

fn main() -> Result<()> {
    println!("Reading firmware from: {FIRMWARE_SEARCH_PATH}/{FIRMWARE_BIN_NAME}");
    let bin = read_firmware_from_disk()?;

    let lwaxi_base_addr = map_lwaxi_bus()?;
    let axi_base_addr = map_axi_bus()?;

    flash_firmware(bin, axi_base_addr)?;
    println!("Finished flashing firmware!");

    unsafe {
        start_hazard_core(lwaxi_base_addr);
    }
    println!("Hazard3 core is active!");

    Ok(())
}
