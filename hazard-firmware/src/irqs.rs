use crate::setup::Interrupts;
use core::ptr::{read_volatile, write_volatile};
use crate::consts::{LED_CNTL_OUTR, SWITCH_CNTL_IN_IRQCLRR};

#[riscv_rt::core_interrupt(Interrupts::MachineExternal)]
fn machine_external() {
    unsafe {
        let switches = read_volatile(SWITCH_CNTL_IN_IRQCLRR);
        write_volatile(LED_CNTL_OUTR, switches); // force bit 0 on to verify LEDs
        write_volatile(SWITCH_CNTL_IN_IRQCLRR, 1);
    }
}