use core::panic::PanicInfo;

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