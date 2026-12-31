use core::arch::asm;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    let panic_signature: u64 = 0xAFAFAFAFAFAFAFAF;
    unsafe { asm!("mov rdx, {sig}",sig = in(reg) panic_signature,options(noreturn)) }
}
