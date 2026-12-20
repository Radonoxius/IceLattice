#![no_std]

pub mod consts;
pub mod exceptions;
pub mod irqs;
pub mod setup;

#[macro_export]
macro_rules! read_custom_csr {
    ($csr:literal) => {{
        let value: usize;
        unsafe {
            core::arch::asm!(
                concat!("csrr {value}, ", $csr),
                value = out(reg) value,
                options(nomem, nostack)
            );
        }
        value
    }};
}
