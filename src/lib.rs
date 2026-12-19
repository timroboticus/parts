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
    "bss138-level-shifter-4ch.ron",
    "camera-module-3-wide.ron",
    "esp32-devkitc.ron",
    "gy-521-mpu6050.ron",
    "hc-sr04.ron",
    "lm2596-buck-5v.ron",
    "pololu-ball-caster-3-4in-metal.ron",
    "pololu-d24v50f5.ron",
    "pololu-magnetic-encoder-12cpr.ron",
    "pololu-mmg-100-hp-6v.ron",
    "raspberry-pi-5.ron",
    "samsung-25r-2s1p-pack.ron",
    "tb6612fng-carrier.ron",
    "vl53l0x-breakout.ron",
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
