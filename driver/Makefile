# SPDX-License-Identifier: GPL-2.0

KDIR ?= /lib/modules/`uname -r`/build

# Usage:
# make KDIR=... [lsp-config | clean]

# Compile the driver (default command)
default:
	$(MAKE) -C $(KDIR) M=$$PWD LLVM=1 ARCH=arm

# Configure Rust LSP support (Do this first!)
lsp-config:
	$(MAKE) -C $(KDIR) M=$$PWD LLVM=1 ARCH=arm rust-analyzer

# Remove all compiled artefacts
clean:
	$(MAKE) -C $(KDIR) M=$$PWD LLVM=1 ARCH=arm clean
