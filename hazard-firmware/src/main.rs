#![no_main]
#![no_std]

use core::ptr::{read_volatile, write_volatile};
use hazard_firmware::xh3irq::{Xh3irqRegs, read_xh3irq_csr, write_xh3irq_csr};
use hazard_firmware::{consts, xh3irq_reg, setup};
use riscv::interrupt::{enable, enable_interrupt};
use riscv::register::{mcause, mepc, mie, misa, mimpid, mip, mstatus, mtval, mtvec};

#[riscv_rt::entry]
fn main() -> ! {
    initialize();
    main_loop()
}

fn initialize() {
    unsafe {
        write_xh3irq_csr::<{ xh3irq_reg!(MEIEA) }>(1 << 16);
        write_xh3irq_csr::<{ xh3irq_reg!(MEIPRA) }>(7 << 17);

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
            unsafe { read_xh3irq_csr::<{ xh3irq_reg!(MEIEA) }>() }, // hz3.meiea
            unsafe { read_xh3irq_csr::<{ xh3irq_reg!(MEIPA) }>() }, // hz3.meipa
            unsafe { read_xh3irq_csr::<{ xh3irq_reg!(MEIFA) }>() }, // hz3.meifa
            unsafe { read_xh3irq_csr::<{ xh3irq_reg!(MEIPRA) }>() }, // hz3.meipra
            unsafe { read_xh3irq_csr::<{ xh3irq_reg!(MEINEXT) }>() }, // hz3.meinext
            unsafe { read_xh3irq_csr::<{ xh3irq_reg!(MEICONTEXT) }>() }, // hz3.meicontext
        ];

        unsafe {
            for (index, &value) in regs.iter().enumerate() {
                write_volatile(dump_base.add(index), value);
            }
            write_volatile(dump_base.add(18), switches);
        }
    }
}
