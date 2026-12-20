#! /bin/bash

# Copy the provided linux-x.y.z-rust.conf file to the root of your linux source tree and rename the copied file as `.config`.
# Once thats done, copy this to the root and execute.
#
# This script assumes the availability of build tools necessary to compile a Linux kernel with Rust features enabled.
# This script also assumes the presence of `.config` in the root folder

make LLVM=1 ARCH=arm olddefconfig
make LLVM=1 ARCH=arm -j$(nproc) zImage modules
