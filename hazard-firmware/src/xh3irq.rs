/// Control & Status registers of the `XH3IRQ` Interrupt Controller
#[repr(usize)]
pub enum Regs {
    /// External interrupt enable array. Contains a read-write bit for each external interrupt request: a 1 bit
    /// indicates that interrupt is currently enabled. At reset, all external interrupts are disabled.
    /// 
    /// If enabled, an external interrupt can cause assertion of the standard RISC-V machine external
    /// interrupt pending flag (mip.meip), and therefore cause the processor to enter the external interrupt
    /// vector. See h3.meipa.
    /// 
    /// There are up to 512 external interrupts. The upper half of this register contains a 16-bit window into
    /// the full 512-bit vector. The window is indexed by the 5 LSBs of the write data. For example:
    /// 
    /// ```asm
    /// csrrs a0, meiea, a0 // Read IRQ enables from the window selected by a0
    /// csrw meiea, a0      // Write a0[31:16] to the window selected by a0[4:0]
    /// csrr a0, meiea      // Read from window 0 (edge case)
    /// ```
    /// 
    /// The purpose of this scheme is to allow software to index an array of interrupt enables (something not
    /// usually possible in the CSR space) without introducing a stateful CSR index register which may have
    /// to be saved/restored around IRQs.
    MEIEA = 0xbe0,

    /// External interrupt pending array. Contains a read-only bit for each external interrupt request.
    /// Similarly to h3.meiea, this register is a window into an array of up to 512 external interrupt flags. The
    /// status appears in the upper 16 bits of the value read from h3.meipa, and the lower 5 bits of the value
    /// written by the same CSR instruction (or 0 if no write takes place) select a 16-bit window of the full
    /// interrupt pending array.
    /// 
    /// A 1 bit indicates that interrupt is currently asserted. IRQs are assumed to be level-sensitive, and the
    /// relevant h3.meipa bit is cleared by servicing the requester so that it deasserts its interrupt request.
    /// 
    /// When any interrupt of sufficient priority is both set in h3.meipa and enabled in h3.meiea, the standard
    /// RISC-V external interrupt pending bit mip.meip is asserted. In other words, h3.meipa is filtered by
    /// h3.meiea to generate the standard mip.meip flag. So, an external interrupt is taken when all of the
    /// following are true:
    /// 
    /// + An interrupt is currently asserted in h3.meipa
    /// + The matching interrupt enable bit is set in h3.meiea
    /// + The interrupt priority is greater than or equal to the preemption priority in h3.meicontext
    /// + The standard M-mode interrupt enable mstatus.mie is set
    /// + The standard M-mode global external interrupt enable mie.meie is set
    /// 
    /// In this case, the processor jumps to either:
    /// 
    /// + mtvec directly, if vectoring is disabled (mtvec\[0\] is 0)
    /// + mtvec + 0x2c, if vectoring is enabled (mtvec\[0\] is 1)
    MEIPA = 0xbe1,

    /// External interrupt force array. Contains a read-write bit for every interrupt request. Writing a 1 to a
    /// bit in the interrupt force array causes the corresponding bit to become pending in h3.meipa. Software
    /// can use this feature to manually trigger a particular interrupt.
    /// 
    /// There are no restrictions on using h3.meifa inside of an interrupt. The more useful case here is to
    /// schedule some lower-priority handler from within a high-priority interrupt, so that it will execute
    /// before the core returns to the foreground code. Implementers may wish to reserve some external
    /// IRQs with their external inputs tied to 0 for this purpose.
    /// 
    /// Bits can be cleared by software, and are cleared automatically by hardware upon a read of h3.meinext
    /// which returns the corresponding IRQ number in h3.meinext.irq (no matter whether h3.meinext.update is written).
    /// 
    /// h3.meifa implements the same array window indexing scheme as h3.meiea and h3.meipa.
    MEIFA = 0xbe2,

    /// External interrupt priority array. Each interrupt has an (up to) 4-bit priority value associated with it,
    /// and each access to this register reads and/or writes a 16-bit window containing four such priority
    /// values. When less than 16 priority levels are available, the LSBs of the priority fields are hardwired to
    /// 0.
    /// 
    /// When an interrupt’s priority is lower than the current preemption priority h3.meicontext.preempt, it is
    /// treated as not being pending. The pending bit in h3.meipa will still assert, but the machine external
    /// interrupt pending bit mip.meip will not, so the processor will ignore this interrupt. See h3.meicontext.
    MEIPRA = 0xbe3,

    /// Get next interrupt. Contains the index of the highest-priority external interrupt which is both
    /// asserted in h3.meipa and enabled in h3.meiea, left-shifted by 2 so that it can be used to index an array
    /// of 32-bit function pointers. If there is no such interrupt, the MSB is set.
    ///
    /// When multiple interrupts of the same priority are both pending and enabled, the lowest-numbered
    /// wins. Interrupts with priority less than h3.meicontext.ppreempt — the previous preemption
    /// priority — are treated as though they are not pending. This is to ensure that a preempting interrupt
    /// frame does not service interrupts which may be in progress in the frame that was preempted.
    MEINEXT = 0xbe4,

    /// External interrupt context register. Configures the priority level for interrupt preemption, and helps
    /// software track which interrupt it is currently in. The latter is useful when a common interrupt service
    /// routine handles interrupt requests from multiple instances of the same peripheral.
    /// 
    /// A three-level stack of preemption priorities is maintained in the preempt, ppreempt and pppreempt
    /// fields. The priority stack is saved when hardware enters the external interrupt vector, and restored by
    /// an mret instruction if h3.meicontext.mreteirq is set.
    /// 
    /// The top entry of the priority stack, preempt, is used by hardware to ensure that only higher-priority
    /// interrupts can preempt the current interrupt. The next entry, ppreempt, is used to avoid servicing
    /// interrupts which may already be in progress in a frame that was preempted. The third entry,
    /// pppreempt, has no hardware effect, but ensures that preempt and ppreempt can be correctly
    /// saved/restored across arbitrary levels of preemption.
    MEICONTEXT = 0xbe5
}

pub unsafe fn read<const REG: usize>() -> usize {
    let value;

    unsafe {
        core::arch::asm!(
            "csrr {res}, {csr_address}",
            csr_address = const REG,
            res = out(reg) value,
            options(nostack)
        );
    }

    value
}

pub unsafe fn read_window<const REG: usize>(index: usize) -> usize {
    const {
        assert!(
            REG >= 0xbe0 && REG <= 0xbe3,
            "Window access is not supported by this register!"
        );
    }

    let window_index = if REG == 0xbe3 {
        index & 0x7f
    } else {
        index & 0x1f
    };

    let value;

    unsafe {
        core::arch::asm!(
            "csrrs {res}, {csr_address}, {index}",
            csr_address = const REG,
            index = in(reg) window_index,
            res = lateout(reg) value,
            options(nostack)
        );
    }

    value
}

pub unsafe fn read_set_bits<const REG: usize>(value: usize) -> usize {
    let old;

    unsafe {
        core::arch::asm!(
            "csrrs {old}, {csr}, {value}",
            csr = const REG,
            value = in(reg) value,
            old = out(reg) old,
            options(nostack)
        );
    }

    old
}

pub unsafe fn read_clear<const REG: usize>(value: usize) -> usize {
    let old;

    unsafe {
        core::arch::asm!(
            "csrrc {old}, {csr}, {value}",
            csr = const REG,
            value = in(reg) value,
            old = out(reg) old,
            options(nostack)
        );
    }

    old
}

pub unsafe fn write<const REG: usize>(value: usize) {
    unsafe {
        core::arch::asm!(
            "csrw {csr_address}, {value}",
            csr_address = const REG,
            value = in(reg) value,
            options(nostack)
        );
    }
}

pub unsafe fn set_bits<const REG: usize>(value: usize) {
    unsafe {
        core::arch::asm!(
            "csrs {csr_address}, {value}",
            csr_address = const REG,
            value = in(reg) value,
            options(nostack)
        );
    }
}

pub unsafe fn clear_bits<const REG: usize>(value: usize) {
    unsafe {
        core::arch::asm!(
            "csrc {csr_address}, {value}",
            csr_address = const REG,
            value = in(reg) value,
            options(nostack)
        );
    }
}

pub unsafe fn swap<const REG: usize>(value: usize) -> usize {
    let old;

    unsafe {
        core::arch::asm!(
            "csrrw {old}, {csr}, {value}",
            csr = const REG,
            value = in(reg) value,
            old = out(reg) old,
            options(nostack)
        );
    }

    old
}

/// Performs the specified operation on the selected `XH3IRQ` csr register<br>
/// Use this macro to control the `XH3IRQ`. Makes life easier
/// 
/// ## Usage
/// ```rust
/// xh3irq_operation!(read, MEIPRA);
/// xh3irq_operation!(write, MEIEA, 1 << 16); // Also supports operation arguments when necessary
/// 
/// //xh3irq_operation!(op, reg [, op-args...]) in general; see the op signature to know the args required
/// ```
/// 
/// **Supported Operation Types**: `read`, `write`, `swap`, `set` & `clear`<br>
/// **Supported Registers**: `MEIEA`, `MEIPA`, `MEIFA`, `MEIPRA`, `MEINEXT` & `MEICONTEXT`
#[macro_export]
macro_rules! xh3irq_operation {
    ($func:ident, $reg:ident $(, $arg:expr)* $(,)?) => {
        $crate::xh3irq::$func::<{
            $crate::xh3irq::Regs::$reg as usize
        }>($($arg),*)
    };
}