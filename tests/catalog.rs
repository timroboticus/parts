use engine::catalog::{Model, Pin, PowerSource};

#[test]
fn every_file_is_embedded() {
    let mut on_disk: Vec<String> = std::fs::read_dir("catalog/parts")
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    on_disk.sort();
    let embedded: Vec<String> = parts::PART_FILES
        .iter()
        .map(|(n, _)| n.to_string())
        .collect();
    assert_eq!(
        on_disk, embedded,
        "add new files to the files! list in src/lib.rs"
    );
}

#[test]
fn parts_are_sane() {
    let catalog = parts::catalog();
    for (file, _) in parts::PART_FILES {
        let id = file.trim_end_matches(".ron");
        let part = catalog
            .parts
            .get(id)
            .unwrap_or_else(|| panic!("{file}: id must match file name"));
        assert!(
            part.datasheet.starts_with("https://"),
            "{id}: datasheet URL"
        );
        assert!(
            catalog.materials.contains_key(&part.material),
            "{id}: unknown material"
        );
        assert!(part.mass_kg > 0.0, "{id}: mass");
        for req in &part.power {
            assert!(
                part.pins.contains_key(&req.pin),
                "{id}: power pin {}",
                req.pin
            );
            assert!(
                req.min_v < req.max_v && req.current_a >= 0.0,
                "{id}: power range"
            );
        }
        for pin in part.pins.values() {
            if let Pin::PowerOut(PowerSource::Regulated { from, .. }) = pin {
                assert!(part.pins.contains_key(from), "{id}: regulator input {from}");
            }
        }
        let limits = &part.limits;
        if let (Some(long), Some(once)) = (limits.max_c, limits.fails_c) {
            assert!(long < once, "{id}: temperatures");
        }
        match &part.model {
            Model::RangeSensor {
                interface,
                min_range_m,
                max_range_m,
                ..
            } => {
                assert!(interface.iter().all(|p| part.pins.contains_key(p)), "{id}");
                assert!(min_range_m < max_range_m, "{id}: range");
            }
            Model::Imu { interface, .. }
            | Model::Switch { interface, .. }
            | Model::Encoder { interface, .. } => {
                assert!(interface.iter().all(|p| part.pins.contains_key(p)), "{id}");
            }
            Model::DcMotor {
                free_current_a,
                stall_current_a,
                ..
            } => assert!(free_current_a < stall_current_a, "{id}: currents"),
            Model::Battery { cell_ocv_curve, .. } => assert!(
                cell_ocv_curve
                    .windows(2)
                    .all(|w| w[0].0 < w[1].0 && w[0].1 <= w[1].1),
                "{id}: OCV curve must be ascending"
            ),
            _ => {}
        }
    }
}

#[test]
fn materials_know_heat_and_strength() {
    for (id, material) in &parts::catalog().materials {
        let heat = material.heat.unwrap_or_else(|| panic!("{id}: heat"));
        let strength = material
            .strength
            .unwrap_or_else(|| panic!("{id}: strength"));
        assert!(heat.softens_c > 23.0, "{id}: softening");
        assert!((0.0..1.0).contains(&strength.endurance), "{id}: endurance");
    }
}

#[test]
fn tolerances_are_sane() {
    let catalog = parts::catalog();
    for (id, material) in &catalog.materials {
        let (low, high) = material.friction_range();
        assert!(
            0.0 < low && low <= material.friction && material.friction <= high && high < 2.0,
            "{id}: friction range"
        );
        assert!((0.0..0.2).contains(&material.density_tolerance()), "{id}");
    }
    for (id, part) in &catalog.parts {
        let t = part.tolerance();
        for share in [
            t.torque_constant,
            t.winding_resistance,
            t.friction,
            t.gear_efficiency,
            t.internal_resistance,
            t.capacity_fade,
        ] {
            assert!((0.0..0.5).contains(&share), "{id}: {t:?}");
        }
        assert!((0.0..0.05).contains(&t.zero_offset_rad), "{id}: zero");
        if let Some(given) = &part.tolerance {
            assert!(
                !given.source.is_empty(),
                "{id}: where the tolerance is from"
            );
        }
    }
}
