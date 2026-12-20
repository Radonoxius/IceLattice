#!/usr/bin/env bash

# Usage: ./scripts/firmware2bin.sh [debug|release]  (defaults to release)

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname -- "$SCRIPT_DIR")"
cd "$ROOT_DIR"

PROFILE="${1:-release}"
if [[ "$PROFILE" != debug && "$PROFILE" != release ]]; then
    echo "Usage: $0 [debug|release]" >&2
    exit 2
fi

TARGET_DIR="target/riscv32im-unknown-none-elf/$PROFILE"
MAIN_ELF="$TARGET_DIR/hazard-firmware"

# Flash region from memory.x: single 32 KiB slot at 0x00000000.
IMAGE_SIZE=32768

if [[ ! -f "$MAIN_ELF" ]]; then
    echo "Missing firmware ELF: $MAIN_ELF (build the $PROFILE firmware first)" >&2
    exit 1
fi

# All intermediate files live in this temp dir and are removed on exit.
work_dir="$(mktemp -d "$ROOT_DIR/.firmware2bin.XXXXXX")"
trap 'rm -rf "$work_dir"' EXIT

llvm-objcopy -O binary "$MAIN_ELF" "$work_dir/hazard3-main.bin"

size="$(wc -c < "$work_dir/hazard3-main.bin")"
if (( size > IMAGE_SIZE )); then
    echo "Firmware image is $size bytes; flash is only $IMAGE_SIZE bytes" >&2
    exit 1
fi

# Erased flash reads as 0xff. Pad the image out to the full flash size.
head -c "$IMAGE_SIZE" /dev/zero | tr '\000' '\377' > "$work_dir/icelattice-hz3.bin"
dd if="$work_dir/hazard3-main.bin" of="$work_dir/icelattice-hz3.bin" bs=4096 seek=0 conv=notrunc status=none

mv "$work_dir/icelattice-hz3.bin" icelattice-hz3.bin

echo "Wrote icelattice-hz3.bin (32 KiB; main @ 0x0000)"
