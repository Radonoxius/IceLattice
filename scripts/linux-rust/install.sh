#!/bin/bash

# Run `compile.sh` first.
# Once that's done, copy this to the root and execute.
#
# Usage: ./install.sh <install_path>
#
# This script assumes that the boot partition of the SD card is mounted to /boot
# folder in the root partition of the SD card.
# Basically mount the root partition first, then the boot partition.
#
# EXAMPLE:
#
#   mkdir Z
#   sudo mount /dev/sdX2 Z/
#   sudo mount /dev/sdX1 Z/boot/
#   ./install.sh Z

set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "Usage: $0 <install_path>" >&2
    exit 2
fi

INSTALL_PATH="$1"

if [[ ! -d "$INSTALL_PATH" ]]; then
    echo "Install path does not exist: $INSTALL_PATH" >&2
    exit 1
fi

if [[ ! -d "$INSTALL_PATH/boot" ]]; then
    echo "Boot directory not found: $INSTALL_PATH/boot (mount the boot partition there)" >&2
    exit 1
fi

sudo make LLVM=1 ARCH=arm INSTALL_MOD_PATH="$INSTALL_PATH" modules_install
sudo cp arch/arm/boot/zImage "$INSTALL_PATH/boot/"
