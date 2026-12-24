// SPDX-License-Identifier: GPL-2.0

use kernel::{
    firmware::Firmware, io::{Io, mem::ExclusiveIoMem, io_project}, of, platform, prelude::*
};

use pin_init::{pin_data, pin_init_scope, pinned_drop};

pub(crate) const FIRMWARE_BINARY_SIZE: usize = 0x8000;

pub(crate) struct IceLatticeDriver;

#[pin_data(PinnedDrop)]
pub(crate) struct IceLatticeDriverData<'bound> {
    #[pin]
    rom_zone: ExclusiveIoMem<'bound, FIRMWARE_BINARY_SIZE>,

    #[pin]
    reset_n_pio_zone: ExclusiveIoMem<'bound, 0x10>
}

kernel::of_device_table!(
    OF_TABLE,
    <IceLatticeDriver as platform::Driver>::IdInfo,
    [
        (of::DeviceId::new(c"radon.ix,icelattice"), ())
    ]
);

impl platform::Driver for IceLatticeDriver {
    type IdInfo = ();
    type Data<'bound> = IceLatticeDriverData<'bound>;

    const OF_ID_TABLE: Option<of::IdTable<Self::IdInfo>> = Some(&OF_TABLE);

    fn probe<'bound>(
        pdev: &'bound platform::Device<kernel::device::Core<'_>>,
        _info: Option<&'bound Self::IdInfo>,
    ) -> impl PinInit<Self::Data<'bound>, Error> + 'bound {
        pin_init_scope(move || {
            pr_info!("driver was probed!\n");

            let rom_zone = pdev
                .io_request_by_name(c"rom").ok_or(ENODEV)?
                .iomap_exclusive_sized::<FIRMWARE_BINARY_SIZE>()?;

            let reset_n_pio_zone = pdev
                .io_request_by_name(c"reset_n_pio").ok_or(ENODEV)?
                .iomap_exclusive_sized::<0x10>()?;

            pr_info!("requesting firmware...\n");
            let fw = Firmware::request(c"icelattice/hazard3.bin", pdev.as_ref())?;
            let blob = fw.data();

            if fw.size() > FIRMWARE_BINARY_SIZE || fw.size() == 0 {
                pr_alert!("invalid hazard3 binary size!\n");
                Err(EINVAL)
            } else {
                reset_n_pio_zone.write32(0x0, 0x0);

                pr_info!("flashing firmware...\n");
                let rom = rom_zone.cast::<[u8; FIRMWARE_BINARY_SIZE]>();
                let dst = io_project!(rom, [try: ..fw.size()]);
                dst.copy_from_slice(blob);

                pr_info!("started hazard3 core!\n");
                reset_n_pio_zone.write32(0x1, 0x0);

                pr_info!("initialised successfully!\n");
                Ok(pin_init!(IceLatticeDriverData {
                    rom_zone <- rom_zone,
                    reset_n_pio_zone <- reset_n_pio_zone
                }? Error))
            }
        })
    }
}

#[pinned_drop]
impl PinnedDrop for IceLatticeDriverData<'_> {
    fn drop(self: Pin<&mut Self>) {
        pr_info!("stopped hazard3 core!\n");
        self.reset_n_pio_zone.write32(0x0, 0x0);
        pr_info!("data was de-initialised successfully!\n");
    }
}