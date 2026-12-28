//! Catalog of real-world parts and materials for the robots engine, embedded at compile time.

use engine::prelude::PartCatalog;

macro_rules! files {
    ($($name:literal),* $(,)?) => {
        /// (file name, contents) of every part file.
        pub const PART_FILES: &[(&str, &str)] =
            &[$(($name, include_str!(concat!("../catalog/parts/", $name)))),*];
    };
}

files!(
    "adafruit-bno055.ron",
    "anker-a7516-usb-hub.ron",
    "arducam-b0454-wide-usb.ron",
    "as5600-breakout.ron",
    "b-g431b-esc1.ron",
    "beelink-mini-s12-n95.ron",
    "bss138-level-shifter-4ch.ron",
    "camera-module-3-wide.ron",
    "dfrobot-fit0170-12v.ron",
    "dynamixel-xm430-w350-t.ron",
    "dynatect-efs16.ron",
    "esp32-devkitc.ron",
    "feetech-sts3215-12v.ron",
    "feetech-sts3215-7v4.ron",
    "feetech-sts3250.ron",
    "gy-521-mpu6050.ron",
    "hc-sr04.ron",
    "hiwonder-im10a.ron",
    "keeppower-3s2p-5200mah.ron",
    "lm2596-buck-5v.ron",
    "mad-5010-110kv.ron",
    "mad-m6c12-150kv.ron",
    "meanwell-gst60a12-p1j.ron",
    "molicel-p30b-2s1p.ron",
    "nsk-6806zz.ron",
    "omron-ss-10.ron",
    "pololu-ball-caster-3-4in-metal.ron",
    "pololu-d24v50f5.ron",
    "pololu-d42v110f12.ron",
    "pololu-magnetic-encoder-12cpr.ron",
    "pololu-mmg-100-hp-6v.ron",
    "raspberry-pi-5.ron",
    "raspberry-pi-zero-2-w.ron",
    "realsense-d435i.ron",
    "robotis-fr12-h101.ron",
    "robotis-u2d2.ron",
    "robstride-05.ron",
    "robstride-06.ron",
    "samsung-25r-2s1p-pack.ron",
    "skf-623-2z.ron",
    "skf-626-2z.ron",
    "spektrum-6s-4000mah-30c.ron",
    "tb6612fng-carrier.ron",
    "vex-omni-wheel-4in.ron",
    "vl53l0x-breakout.ron",
    "waveshare-bus-servo-adapter-a.ron",
    "waveshare-usb-can-a.ron",
    "xpg2-headlight-rcd24.ron",
);

pub const MATERIALS: &str = include_str!("../catalog/materials.ron");

/// All parts and materials in this catalog.
pub fn catalog() -> PartCatalog {
    let mut catalog = PartCatalog::default();
    catalog
        .add_materials_ron("materials.ron", MATERIALS)
        .expect("materials.ron is checked by tests");
    for (name, text) in PART_FILES {
        catalog
            .add_part_ron(name, text)
            .expect("part files are checked by tests");
    }
    catalog
}
