cargo build \
  --target x86_64-unknown-none \
  --config 'target.x86_64-unknown-none.rustflags=["-C", "relocation-model=static", "-C", "code-model=small"]'

cp ../target/x86_64-unknown-none/debug/kernel ../../hypervisor/bootloader/esp/efi/boot/kernel
