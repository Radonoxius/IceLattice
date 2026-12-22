# IceLattice
A Linux compatible ML-KEM accelerator design on Terasic DE10-Standard!

# Hardware Requirement
Terasic DE10-Standard board running our base Yocto Image with a custom Linux Kernel (7.3.9-stable).

**NOTE: This project requires Terasic DE10-Standard board to work properly!**

# FPGA Usage
The FPGA is flashed by U-Boot before booting into Linux, automatically.

You will need to use Quartus Lite 25.1 to create an RBF (Raw Binary File) file (use Passive Parallel x16 and enable Compression in properties) from your compiled SOF (SRAM Object File) file.
Rename the generated file **strictly** as `fpga.rbf` and copy it to the boot partition on the SD card that the board will use.

If the RBF file doesnt exist or has a different name, the FPGA will **not** be flashed.

### Flashing Hazard3 Firmware
Hazard3 (v1.1.1) Core starts running from ROM (its SRAM under the hood actually! :P)

First compile the `firmware-loader` program:
```bash
cargo firmware-loader
```
Place the executable in `/root` (or anywhere suitable) on the SD card.

After that, compile the firmware:
```bash
cargo firmware
./scripts/firmware2bin.sh
```
The script turns the compiled firmware into `hazard3.bin` for the ROM.
Once generated, place this binary blob in `/lib/firmware/icelattice` on the SD card.

Run the `firmware-loader` program on the board to flash the firmware onto the ROM and start the core.

If the binary doesnt exist, has a different name, or is put in the wrong location, the firmware will **not** be flashed.

# Build Requirements
This project requires:
+ `Linux x86_64 Host/Development machine`
+ `rust via rustup` (armv7-unknown-linux-gnueabihf & riscv32im-unknown-none-elf targets)
+ `clang`
+ `lld`
+ `llvm-objcopy`
+ `bash`
+ `picocom`
+ Included Sysroot

To compile the FPGA design, youll need to install Quartus Lite 25.1 (keep the defaults!).

### Building Rust kernel driver
Youll need to download the required tools to compile the Linux Kernel with Rust support for the `arm` arch. Use the provided linux config and
`linux-rust` scripts to compile the kernel first.

Read the `Makefile` for further instructions.

### Installing Sysroot
The sysroot for the board has been provided in this repo to make things easier
for development. It was extracted from the Yocto Linux build (nodistro, full-cli image).

Just extract `cortexa9t2hf-neon-sysroot.tar.xz` in /opt, on your development machine.
Youre good to go after that!
