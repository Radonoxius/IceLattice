#![no_main]
#![no_std]

use core::ptr::{read_volatile, write_volatile};
use hazard_firmware::{consts::LED_CNTL_OUTR, heap::is_heap_config_correct, setup, xh3irq_operation};
use riscv::interrupt::{enable, enable_interrupt};

#[riscv_rt::entry]
fn main() -> ! {
    unsafe {
        xh3irq_operation!(write, MEIEA, 1 << 16);
        xh3irq_operation!(write, MEIPRA, 0b1110 << 16);

        enable_interrupt(setup::Interrupts::MachineExternal);
        enable();
    }

    loop {
        unsafe {
            let mut xyz: usize = 0;
            let stack_counter = &mut xyz as *mut usize;

            for i in 0..100_000 {
                write_volatile(
                    stack_counter,
                    read_volatile(stack_counter) + i
                );
            }

            write_volatile(LED_CNTL_OUTR, if is_heap_config_correct() { 15 } else { 0 });
        }
    }
}