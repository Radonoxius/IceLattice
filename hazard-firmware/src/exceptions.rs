use core::panic::PanicInfo;

/// Synchronous machine exception cause numbers recognized by this runtime.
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
    MachineEnvironmentCall = 11,
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    halt()
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
fn ExceptionHandler(_: &riscv_rt::TrapFrame) -> ! {
    halt()
}

fn halt() -> ! {
    loop {}
}
