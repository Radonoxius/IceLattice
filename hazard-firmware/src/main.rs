#![no_main]
#![no_std]

use core::ptr::{read_volatile, write_volatile};
use hazard_firmware::{consts, setup, xh3irq_operation};
use riscv::interrupt::{enable, enable_interrupt};
use riscv::register::{mcause, mepc, mie, misa, mimpid, mip, mstatus, mtval, mtvec};

#[riscv_rt::entry]
fn main() -> ! {
    initialize();
    main_loop()
}

fn initialize() {
    unsafe {
        xh3irq_operation!(write, MEIEA, 1 << 16);
        xh3irq_operation!(write, MEIPRA, 7 << 17);

        enable_interrupt(setup::Interrupts::MachineExternal);
        enable();
    }
}

fn main_loop() -> ! {
    let dump_base = consts::HZ3_CORE_SRAM_BASE;
    let mut loop_count = 0usize;

    loop {
        loop_count = loop_count.wrapping_add(1);
        let switches = unsafe { read_volatile(consts::SWITCH_CNTL_IN_IRQCLRR) };

        let regs: [usize; 16] = [
            loop_count,
            mstatus::read().bits(),
            misa::read().bits(),
            mie::read().bits(),
            mtvec::read().bits(),
            mepc::read(),
            mcause::read().bits(),
            mtval::read(),
            mip::read().bits(),
            mimpid::read().bits(),
            unsafe { xh3irq_operation!(read, MEIEA) }, // hz3.meiea
            unsafe { xh3irq_operation!(read, MEIPA) }, // hz3.meipa
            unsafe { xh3irq_operation!(read, MEIFA) }, // hz3.meifa
            unsafe { xh3irq_operation!(read, MEIPRA) }, // hz3.meipra
            unsafe { xh3irq_operation!(read, MEINEXT) }, // hz3.meinext
            unsafe { xh3irq_operation!(read, MEICONTEXT) }, // hz3.meicontext
        ];

        unsafe {
            for (index, &value) in regs.iter().enumerate() {
                write_volatile(dump_base.add(index), value);
            }
            write_volatile(dump_base.add(18), switches);
        }
    }
}
