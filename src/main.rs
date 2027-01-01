use std::io::Result;
use std::ptr::{read_volatile, write_volatile};

use icelattice::{LED_OUT_REGISTER_OFFSET, SWITCH_IN_REGISTER_OFFSET, map_lwaxi_bus};

fn main() -> Result<()> {
    let lwaxi_base = map_lwaxi_bus()?;
    
    unsafe {
        let base = lwaxi_base as *mut u32;

        let switch_inr = base.byte_add(SWITCH_IN_REGISTER_OFFSET);
        let led_outr = base.byte_add(LED_OUT_REGISTER_OFFSET);

        loop {
            write_volatile(
                led_outr,
                read_volatile(switch_inr)
            );
        }
    }
}