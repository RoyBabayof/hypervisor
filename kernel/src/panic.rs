use core::arch::asm;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    let panic_signature: u64 = 0xAFAFAFAFAFAFAFAA;
    unsafe { asm!("mov rdx, {sig}",sig = in(reg) panic_signature,options(noreturn)) }
}
//objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x100000 kernel.bin | less
