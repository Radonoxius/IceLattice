/// Machine-level interrupt cause numbers used by the Hazard3 core.
///
/// Hazard3's external IRQ inputs raise machine-external interrupt cause 11;
/// they do not receive separate RISC-V cause numbers.
#[repr(usize)]
#[riscv::pac_enum(unsafe CoreInterruptNumber)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Interrupts {
    MachineSoft = 3,
    MachineTimer = 7,
    MachineExternal = 11,
}
