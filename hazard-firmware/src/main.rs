#![no_main]
#![no_std]

use core::ptr::{read_volatile, write_volatile};
use hazard_firmware::{consts, read_custom_csr, setup};
use riscv::interrupt::{enable, enable_interrupt};
use riscv::register::{mcause, mepc, mie, misa, mimpid, mip, mstatus, mtval, mtvec};

#[riscv_rt::entry]
fn main() -> ! {
    initialize();
    main_loop()
}

fn initialize() {
    unsafe {
        // Enable IRQ0 in window 0.
        core::arch::asm!(
            "csrw 0xbe0, {value}",
            value = in(reg) (1usize << 16),
            options(nostack)
        );

        // With three implemented priority bits, priority 7 is encoded as
        // 0b1110 in IRQ0's four-bit field at bits [19:16].
        core::arch::asm!(
            "csrw 0xbe3, {value}",
            value = in(reg) (7usize << 17),
            options(nostack)
        );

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
            read_custom_csr!("0xbe0"), // hz3.meiea
            read_custom_csr!("0xbe1"), // hz3.meipa
            read_custom_csr!("0xbe2"), // hz3.meifa
            read_custom_csr!("0xbe3"), // hz3.meipra
            read_custom_csr!("0xbe4"), // hz3.meinext
            read_custom_csr!("0xbe5"), // hz3.meicontext
        ];

        unsafe {
            for (index, &value) in regs.iter().enumerate() {
                write_volatile(dump_base.add(index), value);
            }
            write_volatile(dump_base.add(18), switches);
        }
    }
}
