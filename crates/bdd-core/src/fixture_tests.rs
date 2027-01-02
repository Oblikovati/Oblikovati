// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    missing_fixtures::{MissingFixture, describe, fixture_names, missing_fixtures},
    snapshot::pinned_fixture_path_with,
};
use std::{io::Read as _, path::Path};

fn made(relative: &str) -> Vec<u8> {
    let root = Path::new("/snapshot-without-this-file");
    std::fs::read(pinned_fixture_path_with(root, relative, true).unwrap()).unwrap()
}

#[test]
fn the_made_picture_has_the_recorded_bytes() {
    let digest = crate::digest_text::sha256_hex(made("fixtures/cad/sketch-image/i-updated.bmp"));
    // From features/sketch/image/FIXTURES.md of MCAD-Scenarios.
    assert_eq!(
        digest,
        "1fa49f1ea0098d9db0ae7c6de630bcca4bbdfa0fea6cad621ff08169c5a21dfe"
    );
    assert_eq!(
        made("fixtures/cad/sketch-image/i.bmp").len(),
        54 + 80 * 60 * 3
    );
    assert_eq!(
        made("fixtures/cad/sketch-image/checkerboard.bmp").len(),
        54 + 64 * 48 * 3
    );
    assert_eq!(made("fixtures/cad/sketch-image/z.bmp").len(), 50);
}

/// The bytes that png 0.17.16 wrote for the same picture.
#[test]
fn the_made_checker_keeps_its_file_bytes() {
    let picture = made("features/application/appearance-editor/fixtures/checker-blue-gold.png");
    assert_eq!(picture.len(), 1841);
    assert_eq!(
        crate::digest_text::sha256_hex(picture),
        "4e582b90c4450e344279cf72bc01458c73ae21d1a024856af9a00c4552714834"
    );
}

#[test]
fn the_made_mesh_has_four_faces_of_the_named_size() {
    for (file, size) in [("tetrahedron", "10"), ("tetrahedron-20", "20")] {
        let text = String::from_utf8(made(&format!("fixtures/cad/import/{file}.stl"))).unwrap();
        assert_eq!(text.matches("endfacet").count(), 4);
        assert_eq!(text.matches("vertex").count(), 12);
        assert_eq!(text.matches(&format!("vertex {size} 0 0")).count(), 3);
    }
}

#[test]
fn the_made_workbook_has_the_three_points() {
    let bytes = std::io::Cursor::new(made("fixtures/cad/points-import/three-points.xlsx"));
    let mut package = zip::ZipArchive::new(bytes).unwrap();
    let mut part = |name: &str| {
        let mut text = String::new();
        let mut file = package.by_name(name).unwrap();
        file.read_to_string(&mut text).unwrap();
        text
    };
    assert!(part("xl/workbook.xml").contains(r#"name="Coordinates""#));
    let sheet = part("xl/worksheets/sheet1.xml");
    let values = sheet
        .split("<v>")
        .skip(1)
        .map(|v| v.split('<').next().unwrap());
    assert_eq!(values.collect::<Vec<_>>(), ["0", "0", "10", "0", "10", "5"]);
}

#[test]
fn the_made_line_type_files_have_the_recorded_names() {
    let text = String::from_utf8(made("fixtures/cad/geometry-format/inventory-candidate.lin"));
    let text = text.unwrap();
    let names = text.lines().filter_map(|line| line.strip_prefix('*'));
    let names = names
        .map(|line| line.split(',').next().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        (names.len(), names[0], names[37]),
        (38, "BORDER", "ACAD_ISO15W100")
    );
    let scenario = String::from_utf8(made("fixtures/cad/geometry-format/scenario-lines.lin"))
        .expect("scenario-lines.lin is UTF-8");
    assert!(scenario.contains("*BORDER,") && scenario.contains("*CENTER,"));
    assert_eq!(scenario.matches("\nA,").count(), 2);
    let folder = "fixtures/cad/geometry-format/browser-environment";
    let folder = pinned_fixture_path_with(Path::new("/none"), folder, true).unwrap();
    assert!(folder.join("acadiso.lin").is_file() && folder.join("scenario-lines.lin").is_file());
}

#[test]
fn the_made_ribbon_profile_stages_valid_xml_in_writable_dir() {
    let root = tempfile::tempdir().expect("temp snapshot root");
    const PROFILE: &str = "fixtures/preferences/ribbon-normal";
    let seed = root.path().join(PROFILE);
    std::fs::create_dir_all(&seed).expect("create snapshot profile dir");
    std::fs::write(seed.join("README.md"), "seed").expect("write snapshot README");

    let mut world = crate::BddWorld::new();
    world.checkout_root = root.path().to_path_buf();
    let staged = world
        .copy_pinned_fixture(PROFILE)
        .expect("copy snapshot profile dir");
    let xml_path = world
        .copy_pinned_fixture(&format!("{PROFILE}/ribbon-customization.xml"))
        .expect("stage generated ribbon-customization.xml");
    assert_eq!(xml_path, staged.join("ribbon-customization.xml"));
    let xml = std::fs::read_to_string(&xml_path).expect("read staged XML");
    assert!(xml.contains("version=\"5\"") && xml.contains("appearance=\"normal\""));
    assert!(staged.join("README.md").is_file());
}

#[test]
fn fixture_names_come_only_from_steps() {
    let step = "    And `fixtures/cad/a b.opd` and \"features/x/y.png\" are open";
    assert_eq!(
        fixture_names(step).collect::<Vec<_>>(),
        ["fixtures/cad/a b.opd", "features/x/y.png"]
    );
    assert_eq!(fixture_names("# `fixtures/cad/note.lua`").count(), 0);
    assert_eq!(fixture_names("Given `fixtures/cad/<name>.opd`").count(), 0);
}

#[test]
fn all_missing_names_are_in_one_report() {
    let root = tempfile::tempdir().unwrap();
    let feature = root.path().join("one.feature");
    let lines = "Given `fixtures/lost.opd`\nWhen `fixtures/cad/import/tetrahedron.stl`\n\
                 Then `fixtures/gone.oad`\nAnd `fixtures/lost.opd`\n";
    std::fs::write(&feature, lines).unwrap();
    let missing = missing_fixtures(root.path(), &[feature]).unwrap();
    let entry = |fixture: &str, steps, first: &str| MissingFixture {
        fixture: fixture.into(),
        steps,
        first_step: first.into(),
    };
    let expected = [
        entry("fixtures/gone.oad", 1, "one.feature:3"),
        entry("fixtures/lost.opd", 2, "one.feature:1"),
    ];
    assert_eq!(missing, expected);
    let message = describe(&missing);
    assert!(
        message.contains("gone.oad") && message.contains("lost.opd"),
        "{message}"
    );
}
