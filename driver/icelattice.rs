// SPDX-License-Identifier: GPL-2.0

//! Sample driver

use kernel::module_platform_driver;

use crate::driver::IceLatticeDriver;

pub(crate) mod driver;

module_platform_driver! {
    type: IceLatticeDriver,
    name: "icelattice",
    authors: ["Nimesh A"],
    description: "Rust KMD sample",
    license: "GPL",
    firmware: ["icelattice/hazard3.bin"],
}