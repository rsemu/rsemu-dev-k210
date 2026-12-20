//! Boot the same two-hart image as the bare K210, then exercise each
//! board's peripherals through SPI0, GPIOHS and the DW I2C controllers.
//! Register layout follows the SDK headers listed in the parent module and
//! Kendryte's Apache-2.0 i2c.h. Each board's sources are in its machine file.

use super::*;
use rsemu_core::host::display::{PixelFormat, Scanout, Surface};
use rsemu_core::machine::BuildOptions;
use rsemu_dev_display::lcd::panel_display::capture;

#[cfg(feature = "machine-maix-cube")]
const I2C0: u64 = 0x5028_0000;
const I2C2: u64 = 0x502a_0000;

fn pad(m: &Machine, io: u64) -> bool {
    peek(m, FPIOA + 4 * io, Width::U32) & (1 << 31) != 0
}

/// Write a register pointer and read a reply with a repeated START.
/// The GT911 uses two-byte pointers, the other parts use one.
fn read<const N: usize>(m: &mut Machine, bus: u64, address: u64, pointer: &[u8]) -> [u8; N] {
    poke(m, bus + 0x6c, 0); // IC_ENABLE
    poke(m, bus, 0x63); // master, fast, restart, slave disabled
    poke(m, bus + 4, address); // IC_TAR
    poke(m, bus + 0x6c, 1);
    for &byte in pointer {
        poke(m, bus + 0x10, u64::from(byte));
    }
    for i in 0..N {
        // DATA_CMD read, with STOP on the last byte.
        poke(m, bus + 0x10, if i + 1 == N { 0x300 } else { 0x100 });
    }
    run(m, 500);
    assert_eq!(peek(m, bus + 0x80, Width::U32), 0, "NACK at {address:#x}");
    assert_eq!(peek(m, bus + 0x78, Width::U32), N as u64);
    std::array::from_fn(|_| {
        m.space("mem")
            .unwrap()
            .read(bus + 0x10, Width::U32, MemAttrs::DEFAULT)
            .unwrap() as u8
    })
}

/// An octal SPI0 transfer clocks one 8080 byte. Hold RESET high on
/// GPIOHS3 while toggling D/CX on GPIOHS2.
fn send(m: &mut Machine, command: u8, data: &[u8]) {
    for (i, byte) in std::iter::once(&command).chain(data).enumerate() {
        poke(m, GPIOHS + 0x0c, 8 | (u64::from(i != 0) << 2));
        poke(m, SPI0 + SPI_DR, u64::from(*byte));
        run(m, 1);
        assert_eq!(
            peek(m, SPI0 + SPI_SR, Width::U32) & (SR_TFE | SR_BUSY),
            SR_TFE
        );
    }
}

/// Send a known pixel through the panel bus. RAMCTRL.ENDIAN swaps its
/// bytes on the parallel interface, catching an accidental SPI4 panel.
fn boot(name: &str, dc: u64, reset: u64, ips: bool) -> (Machine, BuildOptions) {
    let entry = catalog::machine(name).expect("the enabled board");
    assert_eq!(entry.media, ["firmware", "flash"]);
    let mut options = catalog::build_options().unwrap();
    options
        .realize
        .media
        .insert("flash", kflash(&two_hart_program()));
    capture::install(&mut options).unwrap();
    let mut m = rsemu_core::machine::build(
        entry.name,
        entry.source,
        &catalog::registry().unwrap(),
        &options,
    )
    .unwrap_or_else(|e| panic!("{name} failed to realize: {e}"));
    let console = ports::open(&options.realize.hosts, "console").unwrap();
    run(&mut m, 3000);
    assert_eq!(console.drain(), b"AB", "both harts boot on {name}");

    let picture = capture::take(&options.realize.hosts).unwrap();
    let cube = name == "maix-cube";
    let height = if cube { 240 } else { 320 };
    let info = picture.info();
    assert_eq!((info.width, info.height), (240, height));

    poke(&m, FPIOA + 4 * dc, (FUNC_GPIOHS0 + 2) | (1 << 12));
    poke(&m, FPIOA + 4 * reset, (FUNC_GPIOHS0 + 3) | (1 << 12));
    poke(&m, GPIOHS + 8, 12);
    poke(&m, GPIOHS + 0x0c, 8);
    // SPI0 in octal frame format, transmit only, 8 bits per frame, SS3.
    poke(&m, SPI0 + SPI_CTRLR0, (3 << 21) | (7 << 16) | (1 << 8));
    poke(&m, SPI0 + SPI_BAUDR, 4);
    poke(&m, SPI0 + SPI_SER, 1 << 3);
    poke(&m, SPI0 + SPI_SSIENR, 1);
    send(&mut m, 0x11, &[]); // SLPOUT
    send(&mut m, 0x3a, &[0x55]); // COLMOD 565
    send(&mut m, 0xb0, &[0, 0xf8]); // RAMCTRL ENDIAN = 1
    if ips {
        send(&mut m, 0x21, &[]); // INVON
    }
    send(&mut m, 0x29, &[]); // DISPON
    send(&mut m, 0x2a, &[0, 0, 0, 0]);
    send(&mut m, 0x2b, &[0, 0, 0, 0]);
    send(&mut m, 0x2c, &[0xe0, 0x07]); // RAMWR, green LSB first
    let mut surface = Surface::new(PixelFormat::RGB888, 240, height);
    picture.capture(&mut surface);
    // The Cube's module is turned anticlockwise.
    assert_eq!(
        surface.get(0, if cube { 239 } else { 0 }),
        Some([4, 255, 4]),
        "{name}"
    );
    assert_eq!(surface.get(1, 1), Some([0, 0, 0]));

    // CMOS_CFG releases the camera's reset and enables its clock.
    poke(&m, DVP + 0x10, (1 << 16) | (1 << 8));
    (m, options)
}

#[cfg(feature = "machine-maix-dock")]
#[test]
fn maix_dock() {
    use rsemu_dev_periph::rotary::{Movement, ports};
    let (mut m, options) = boot("maix-dock", 38, 37, false);
    assert_eq!(read(&mut m, I2C2, 0x21, &[0xf0]), [0x9d]); // GC0328
    let dial = ports::open(&options.realize.hosts, "rotary").unwrap();
    assert!(pad(&m, 9));
    dial.apply(Movement::Press);
    dial.apply(Movement::Forward);
    for (a, b) in [(false, true), (false, false), (true, false), (true, true)] {
        run(&mut m, 2_000);
        assert_eq!((pad(&m, 10), pad(&m, 11)), (a, b));
        assert!(!pad(&m, 9));
    }
    dial.apply(Movement::Release);
    assert!(pad(&m, 9));
}

#[cfg(feature = "machine-maix-cube")]
fn buttons(m: &Machine, options: &BuildOptions, pins: &[(&str, u64)]) {
    let keys = rsemu_dev_periph::keypad::keys::get(&options.realize.hosts, "keypad")
        .unwrap()
        .unwrap();
    for &(key, io) in pins {
        assert!(pad(m, io));
        assert!(keys.press(key, true));
        for &(_, other) in pins {
            assert_eq!(pad(m, other), io != other, "{key} on IO{other}");
        }
        assert!(keys.press(key, false));
        assert!(pad(m, io));
    }
}

#[cfg(feature = "machine-maix-cube")]
#[test]
fn maix_cube() {
    let (mut m, options) = boot("maix-cube", 38, 37, true);
    assert_eq!(read(&mut m, I2C2, 0x21, &[0x0a]), [0x77, 0x42]); // OV7740
    let [power] = read(&mut m, I2C0, 0x34, &[0]);
    assert_eq!(power & 0xc0, 0xc0, "AXP173 AC input present and usable");
    buttons(&m, &options, &[("A", 10), ("B", 16), ("C", 11)]);
}
