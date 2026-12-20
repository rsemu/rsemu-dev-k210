//! Boot the same two-hart image as the bare K210, then exercise each
//! board's peripherals through SPI0, GPIOHS and the DW I2C controllers.
//! Register layout follows the SDK headers listed in the parent module and
//! Kendryte's Apache-2.0 i2c.h. Each board's sources are in its machine file.

use super::*;
use rsemu_core::host::display::{PixelFormat, Scanout, Surface};
use rsemu_core::machine::BuildOptions;
use rsemu_dev_display::lcd::panel_display::capture;

#[cfg(any(
    feature = "machine-maix-cube",
    feature = "machine-yahboom-k210",
    feature = "machine-wonder-mv",
    feature = "machine-tzt-canmv",
    feature = "machine-embed-fire-k210",
    feature = "machine-wonder-k-pro",
))]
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

#[cfg(any(
    feature = "machine-maix-cube",
    feature = "machine-yahboom-k210",
    feature = "machine-wonder-mv",
    feature = "machine-tzt-canmv",
    feature = "machine-embed-fire-k210",
    feature = "machine-wonder-k-pro",
))]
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

#[cfg(any(
    feature = "machine-yahboom-k210",
    feature = "machine-wonder-mv",
    feature = "machine-tzt-canmv",
))]
fn focaltech(name: &str, dc: u64, reset: u64, irq: u64, pins: &[(&str, u64)]) {
    let (mut m, options) = boot(name, dc, reset, true);
    buttons(&m, &options, pins);
    assert_eq!(read(&mut m, I2C2, 0x3c, &[0xf0]), [0x21, 0x45]); // GC2145
    let panel = rsemu_dev_periph::ft6x06::touch::get(&options.realize.hosts, "touch")
        .unwrap()
        .unwrap();
    assert!(pad(&m, irq));
    panel.press(45, 274);
    m.run_until(GlobalTime::from_nanos(16_100_000)).unwrap();
    assert!(!pad(&m, irq));
    // One finger, press-down, X = 45, Y = 0x112.
    assert_eq!(read(&mut m, I2C0, 0x38, &[2]), [1, 0, 45, 1, 0x12]);
}

#[cfg(feature = "machine-yahboom-k210")]
#[test]
fn yahboom_k210() {
    focaltech("yahboom-k210", 31, 23, 22, &[("B", 16), ("C", 17)]);
}

#[cfg(feature = "machine-wonder-mv")]
#[test]
fn wonder_mv() {
    focaltech("wonder-mv", 8, 21, 41, &[("A", 26), ("B", 47)]);
}

#[cfg(feature = "machine-tzt-canmv")]
#[test]
fn tzt_canmv() {
    focaltech(
        "tzt-canmv",
        37,
        39,
        22,
        &[("A", 16), ("B", 12), ("C", 11), ("X", 13)],
    );
}

#[cfg(feature = "machine-embed-fire-k210")]
#[test]
fn embed_fire_k210() {
    let (mut m, options) = boot("embed-fire-k210", 27, 29, true);
    buttons(&m, &options, &[("B", 16)]);
    assert_eq!(read(&mut m, I2C2, 0x30, &[0x0a]), [0x26, 0x42]); // OV2640
    let panel = rsemu_dev_periph::cst816s::touch::get(&options.realize.hosts, "touch")
        .unwrap()
        .unwrap();
    assert!(pad(&m, 15));
    panel.press(45, 274);
    run(&mut m, 10_100);
    assert!(!pad(&m, 15));
    // CST816S reports contact on the first scan, with X mirrored.
    assert_eq!(read(&mut m, I2C0, 0x15, &[2]), [1, 0x80, 239 - 45, 1, 0x12]);
    run(&mut m, 1000);
    assert!(pad(&m, 15));
}

#[cfg(feature = "machine-wonder-k-pro")]
#[test]
fn wonder_k_pro() {
    let (mut m, options) = boot("wonder-k-pro", 37, 36, false);
    buttons(&m, &options, &[("A", 25), ("B", 31)]);
    assert_eq!(read(&mut m, I2C2, 0x3c, &[0xf0]), [0x21, 0x45]); // GC2145
    // GPIOHS4 on IO29 releases GT911 RSTN. IO26 idles low.
    poke(&m, FPIOA + 4 * 29, (FUNC_GPIOHS0 + 4) | (1 << 12));
    poke(&m, GPIOHS + 8, 0x1c);
    poke(&m, GPIOHS + 0x0c, 0x1c);
    assert_eq!(read(&mut m, I2C0, 0x5d, &[0x81, 0x40]), *b"911\0");
    let panel = rsemu_dev_periph::gt911::touch::get(&options.realize.hosts, "touch")
        .unwrap()
        .unwrap();
    assert!(!pad(&m, 26));
    panel.press(45, 274);
    m.run_until(GlobalTime::from_nanos(10_100_000)).unwrap();
    assert!(pad(&m, 26));
    assert_eq!(
        read(&mut m, I2C0, 0x5d, &[0x81, 0x4e]),
        [0x81, 0, 45, 0, 0x12, 1]
    );
    // Reset in the middle of the pulse must immediately drop INT.
    assert!(pad(&m, 29));
    poke(&m, GPIOHS + 0x0c, 0x0c);
    assert!(!pad(&m, 29));
    assert!(panel.int_level().is_low());
    assert!(!pad(&m, 26));
}

#[cfg(any(
    feature = "machine-yahboom-k210",
    feature = "machine-tzt-canmv",
    feature = "machine-embed-fire-k210",
))]
#[test]
fn alternate_camera_modules_answer_at_their_own_addresses() {
    // Exercise the parameter overrides through the same text parser as
    // the CLI. The three variants use different slave addresses and IDs.
    fn check(name: &str, model: &str, chip_id: &str) {
        let entry = catalog::machine(name).unwrap();
        let options = catalog::build_options()
            .unwrap()
            .with_param("camera-model", model)
            .with_param("camera-id", chip_id);
        let mut m = rsemu_core::machine::build(
            entry.name,
            entry.source,
            &catalog::registry().unwrap(),
            &options,
        )
        .unwrap();
        poke(&m, DVP + 0x10, (1 << 16) | (1 << 8));
        match model {
            "ov2640" => assert_eq!(read(&mut m, I2C2, 0x30, &[0x0a]), [0x26, 0x42]),
            "gc0328" => assert_eq!(read(&mut m, I2C2, 0x21, &[0xf0]), [0x9d]),
            "gc2145" => assert_eq!(read(&mut m, I2C2, 0x3c, &[0xf0]), [0x21, 0x45]),
            _ => unreachable!(),
        }
    }

    #[cfg(feature = "machine-yahboom-k210")]
    check("yahboom-k210", "ov2640", "0x2642");
    #[cfg(feature = "machine-tzt-canmv")]
    check("tzt-canmv", "gc0328", "0x9d");
    #[cfg(feature = "machine-embed-fire-k210")]
    check("embed-fire-k210", "gc2145", "0x2145");
}
