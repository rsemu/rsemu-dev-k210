//! The boards the `dev-k210` family ships (`docs/split/design.md` §5, A5):
//! their descriptions, compiled in, and what registering them adds to a
//! [`Catalog`] — each board under its own
//! `machine-*` feature, with the families its description names.

// Every board is optional; a build with none still compiles this module.
#[allow(unused_imports)]
use rsemu_core::machine::{BuiltinImage, Catalog, CatalogEntry};

/// A Kendryte K210 on its own: two RV64GC harts of the privileged
/// specification 1.9.1, 8 MiB of SRAM and a 16 MiB boot flash on SPI3, with
/// no display — the base [`K210`] and [`M5STICKV`] extend. The `firmware`
/// slot takes an application `.bin`, loaded as the boot ROM would load it;
/// the `flash` slot takes the whole flash, which the ROM reads.
#[cfg(feature = "machine-k210")]
#[cfg_attr(docsrs, doc(cfg(feature = "machine-k210")))]
pub static K210_SOC: CatalogEntry = CatalogEntry {
    name: "k210-soc",
    summary: "Kendryte K210 alone: two RV64GC harts (privileged 1.9.1), 8 MiB SRAM, 16 MiB SPI flash; the base the K210 boards extend",
    media: &["firmware", "flash"],
    source: include_str!("../machines/k210-soc.machine"),
};

/// A Kendryte K210 on a Sipeed Maix Dock/Go: [`K210_SOC`] with an ST7789
/// panel on SPI0 — the chip under the Maix modules and the other boards Krux
/// runs on. Its description `include`s k210-soc's and `extends` it.
#[cfg(feature = "machine-k210")]
#[cfg_attr(docsrs, doc(cfg(feature = "machine-k210")))]
pub static K210: CatalogEntry = CatalogEntry {
    name: "k210",
    summary: "Kendryte K210 (Maix, Krux boards): two RV64GC harts (privileged 1.9.1), 8 MiB SRAM, 16 MiB SPI flash, ST7789 panel",
    media: &["firmware", "flash"],
    source: include_str!("../machines/k210.machine"),
};

/// M5Stack's StickV: [`K210_SOC`] with its 1.14" 135x240 ST7789 IPS panel,
/// the AXP192 power-management IC on I2C and the A and B buttons — the
/// smallest board Krux runs on. Its description `include`s k210-soc's and
/// `extends` it.
#[cfg(feature = "machine-m5stickv")]
#[cfg_attr(docsrs, doc(cfg(feature = "machine-m5stickv")))]
pub static M5STICKV: CatalogEntry = CatalogEntry {
    name: "m5stickv",
    summary: "M5Stack StickV: a K210 with a 135x240 ST7789 IPS panel, an AXP192 PMU and two buttons (Krux's M5StickV)",
    media: &["firmware", "flash"],
    source: include_str!("../machines/m5stickv.machine"),
};

/// Sipeed's Maix Amigo: [`K210_SOC`] with its 3.5" 320x480 ILI9486 panel on
/// SPI0's octal 8-bit bus, the FT6x36 touch panel and the AXP173 PMU on I2C,
/// the OV7740 camera and three buttons — Krux's Amigo. Its description
/// `include`s k210-soc's and `extends` it.
#[cfg(feature = "machine-maix-amigo")]
#[cfg_attr(docsrs, doc(cfg(feature = "machine-maix-amigo")))]
pub static MAIX_AMIGO: CatalogEntry = CatalogEntry {
    name: "maix-amigo",
    summary: "Sipeed Maix Amigo: a K210 with a 320x480 ILI9486 panel, FT6x36 touch, an AXP173 PMU, an OV7740 camera and three buttons (Krux's Amigo)",
    media: &["firmware", "flash"],
    source: include_str!("../machines/maix-amigo.machine"),
};

/// Maix Dock with a camera and an external click encoder on IO9–11.
#[cfg(feature = "machine-maix-dock")]
#[cfg_attr(docsrs, doc(cfg(feature = "machine-maix-dock")))]
pub static MAIX_DOCK: CatalogEntry = CatalogEntry {
    name: "maix-dock",
    summary: "Sipeed Maix Dock with a 240x320 ST7789, GC0328 camera and rotary encoder",
    media: &["firmware", "flash"],
    source: include_str!("../machines/maix-dock.machine"),
};

/// Maix Cube with its square IPS display and three-way button.
#[cfg(feature = "machine-maix-cube")]
#[cfg_attr(docsrs, doc(cfg(feature = "machine-maix-cube")))]
pub static MAIX_CUBE: CatalogEntry = CatalogEntry {
    name: "maix-cube",
    summary: "Sipeed Maix Cube with a 240x240 ST7789, OV7740 camera, AXP173 PMU and three-way button",
    media: &["firmware", "flash"],
    source: include_str!("../machines/maix-cube.machine"),
};

/// Add this family's boards, chip templates and built-in images to `c`, and
/// register the families the boards' descriptions name.
///
/// # Errors
///
/// If a board or template of the same name and different text is already in
/// the catalog, or registering a family fails.
#[allow(unused_variables)]
pub(crate) fn register(c: &mut Catalog) -> rsemu_core::Result<()> {
    #[cfg(feature = "machine-k210")]
    {
        rsemu_cpu_riscv::register(c)?;
        rsemu_dev_display::register(c)?;
        rsemu_dev_platform::register(c)?;
        rsemu_dev_storage::register(c)?;
        c.add_machine(&K210_SOC)?;
        c.add_machine(&K210)?;

        // Every populated board extends machine-k210 and adds at least
        // one device from the peripheral family.
        let boards: &[&CatalogEntry] = &[
            #[cfg(feature = "machine-m5stickv")]
            &M5STICKV,
            #[cfg(feature = "machine-maix-amigo")]
            &MAIX_AMIGO,
            #[cfg(feature = "machine-maix-dock")]
            &MAIX_DOCK,
            #[cfg(feature = "machine-maix-cube")]
            &MAIX_CUBE,
        ];
        if !boards.is_empty() {
            rsemu_dev_periph::register(c)?;
            for board in boards {
                c.add_machine(board)?;
            }
        }
    }
    Ok(())
}
