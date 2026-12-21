/// Machine-level interrupt cause numbers supported by the Hazard3 core.
///
/// Hazard3's external IRQ inputs raise machine-external interrupt cause 11;
/// they do not receive separate RISC-V cause numbers.
#[repr(usize)]
#[riscv::pac_enum(unsafe CoreInterruptNumber)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Interrupts {
    MachineSoft = 3,
    MachineTimer = 7,
    MachineExternal = 11
}

/// Synchronous machine exception cause numbers supported by the Hazard3 core.
#[repr(usize)]
#[riscv::pac_enum(unsafe ExceptionNumber)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Exceptions {
    InstructionAddressMisaligned = 0,
    InstructionAccessFault = 1,
    IllegalInstruction = 2,
    Breakpoint = 3,
    LoadAddressMisaligned = 4,
    LoadAccessFault = 5,
    StoreAddressMisaligned = 6,
    StoreAccessFault = 7,
    MachineEnvironmentCall = 11
}