#![no_main]
#![no_std]

use core::ptr::{read_volatile, write_volatile};
use hazard_firmware::{consts::LED_CNTL_OUTR, mem::heap::user_heap_start, setup, xh3irq_operation};
use riscv::interrupt::{enable, enable_interrupt};

#[riscv_rt::entry]
fn main() -> ! {
    initialize();
    main_loop()
}

fn initialize() {
    unsafe {
        xh3irq_operation!(write, MEIEA, 1 << 16);
        xh3irq_operation!(write, MEIPRA, 0b1110 << 16);

        enable_interrupt(setup::Interrupts::MachineExternal);
        enable();
    }
}

fn main_loop() -> ! {
    loop {
        unsafe {
            let heap_counter = user_heap_start() as *mut usize;
            for i in 0..100_000 {
                write_volatile(
                    heap_counter,
                    read_volatile(heap_counter) + i
                );
            }

            write_volatile(LED_CNTL_OUTR, read_volatile(heap_counter));
        }
    }
}
