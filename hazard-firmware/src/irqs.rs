use crate::{setup::Interrupts, xh3irq::{Xh3irqRegs, read_xh3irq_csr}, xh3irq_reg};
use core::ptr::{read_volatile, write_volatile};
use crate::consts::{HZ3_CORE_SRAM_BASE, LED_CNTL_OUTR, SWITCH_CNTL_IN_IRQCLRR};

#[riscv_rt::core_interrupt(Interrupts::MachineExternal)]
fn machine_external() {
    unsafe {
        // Mark entry at +0x40 (0x8040) before touching peripherals
        let marker = HZ3_CORE_SRAM_BASE.add(16);
        write_volatile(marker, read_volatile(marker).wrapping_add(1));

        let active = read_xh3irq_csr::<{ xh3irq_reg!(MEIEA) }>();
        write_volatile(marker.add(1), active); // +0x44 (0x8044)

        if active & (1usize << 31) != 0 || ((active >> 2) & 0x1ff) != 0 {
            return;
        }
        let switches = read_volatile(SWITCH_CNTL_IN_IRQCLRR);
        write_volatile(LED_CNTL_OUTR, switches); // force bit 0 on to verify LEDs
        write_volatile(SWITCH_CNTL_IN_IRQCLRR, 1);
    }
}