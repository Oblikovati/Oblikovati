// SPDX-License-Identifier: GPL-2.0-only
//! The readers of the scan formats.

use super::samples::{Samples, decode};

fn point_of(samples: &Samples, row: usize) -> ([f64; 3], Option<[u8; 3]>, Option<f32>) {
    let color = samples.colors.get(row).copied().flatten();
    let intensity = samples.intensities.get(row).copied().flatten();
    (samples.positions[row], color, intensity)
}

#[test]
fn a_text_scan_gives_places_intensities_and_colors() {
    let text = b"3\n# comment\n// also\n10 20 30\nbad line here\n10 0 0 7.5\n0 0 10 1 255 0 9\n1 2 3 4 5\n";
    let samples = decode("Scan.PTS", text).unwrap();
    assert_eq!(point_of(&samples, 0), ([1., 2., 3.], None, None));
    assert_eq!(point_of(&samples, 1), ([1., 0., 0.], None, Some(7.5)));
    assert_eq!(
        point_of(&samples, 2),
        ([0., 0., 1.], Some([255, 0, 9]), Some(1.))
    );
    assert_eq!(samples.positions.len(), 4);
    assert_eq!(samples.intensity_range(), Some([1., 7.5]));
}

#[test]
fn files_that_are_not_scans_are_refused_by_name() {
    for (source, bytes, cause) in [
        ("a.e57", &b"x"[..], "\"e57\" is not supported yet"),
        ("a.laz", b"x", "\"laz\" is not supported yet"),
        ("a.stl", b"x", "extension \"stl\""),
        ("a.xyz", b"hello\n", "expected at least one point"),
        ("a.ply", b"solid", "PLY signature"),
        ("a.las", b"LASF", "LAS header of 4 bytes"),
    ] {
        let refusal = decode(source, bytes).unwrap_err();
        assert!(
            refusal.contains(cause) && refusal.contains(source),
            "{refusal}"
        );
    }
}

fn ply(format: &str, color: &str) -> Vec<u8> {
    let header = format!(
        "ply\nformat {format} 1.0\ncomment made here\nelement vertex 2\nproperty float x\nproperty float y\nproperty double z\nproperty {color} red\nproperty {color} green\nproperty {color} blue\nproperty ushort intensity\nelement face 1\nproperty list uchar int vertex_indices\nend_header\n"
    );
    header.into_bytes()
}

#[test]
fn the_three_ply_encodings_give_the_same_points() {
    let mut text = ply("ascii", "uchar");
    text.extend(b"10 0 0 255 0 51 3\n0 10 20 0 0 0 9\n3 0 1 0\n");
    let mut little = ply("binary_little_endian", "uchar");
    let mut big = ply("binary_big_endian", "uchar");
    let rows = [
        (10_f32, 0_f32, 0_f64, [255_u8, 0, 51], 3_u16),
        (0., 10., 20., [0; 3], 9),
    ];
    for (x, y, z, color, level) in rows {
        little.extend(
            x.to_le_bytes()
                .into_iter()
                .chain(y.to_le_bytes())
                .chain(z.to_le_bytes()),
        );
        little.extend(color.into_iter().chain(level.to_le_bytes()));
        big.extend(
            x.to_be_bytes()
                .into_iter()
                .chain(y.to_be_bytes())
                .chain(z.to_be_bytes()),
        );
        big.extend(color.into_iter().chain(level.to_be_bytes()));
    }
    let expected = decode("a.ply", &text).unwrap();
    assert_eq!(
        point_of(&expected, 0),
        ([1., 0., 0.], Some([255, 0, 51]), Some(3.))
    );
    assert_eq!(
        point_of(&expected, 1),
        ([0., 1., 2.], Some([0; 3]), Some(9.))
    );
    assert_eq!(decode("a.ply", &little).unwrap(), expected);
    assert_eq!(decode("a.ply", &big).unwrap(), expected);
    big.pop();
    assert!(
        decode("a.ply", &big)
            .unwrap_err()
            .contains("expected 2 records")
    );
}

#[test]
fn a_ply_color_of_a_float_type_goes_to_one() {
    let mut text = ply("ascii", "float");
    text.extend(b"0 0 0 1 0.2 0 3\n0 0 0 0 0 0 0\n");
    assert_eq!(
        point_of(&decode("a.ply", &text).unwrap(), 0).1,
        Some([255, 51, 0])
    );
}

/// A file of format 2 with one record at `(100, 200, -300)` steps.
fn las(scale: f64, projection: &[(u16, Vec<u8>)]) -> Vec<u8> {
    let mut file = vec![0; 227];
    file[..4].copy_from_slice(b"LASF");
    (file[24], file[25], file[104]) = (1, 2, 2);
    file[94..96].copy_from_slice(&227_u16.to_le_bytes());
    file[100..104].copy_from_slice(&(projection.len() as u32).to_le_bytes());
    file[105..107].copy_from_slice(&26_u16.to_le_bytes());
    file[107..111].copy_from_slice(&1_u32.to_le_bytes());
    for axis in 0..3 {
        file[131 + axis * 8..139 + axis * 8].copy_from_slice(&scale.to_le_bytes());
    }
    file[155..163].copy_from_slice(&1_f64.to_le_bytes());
    for (id, payload) in projection {
        let mut head = [0; 54];
        head[2..17].copy_from_slice(b"LASF_Projection");
        head[18..20].copy_from_slice(&id.to_le_bytes());
        head[20..22].copy_from_slice(&(payload.len() as u16).to_le_bytes());
        file.extend(head.iter().chain(payload));
    }
    let first_point = file.len() as u32;
    file[96..100].copy_from_slice(&first_point.to_le_bytes());
    file.extend(
        [100_i32, 200, -300]
            .iter()
            .flat_map(|step| step.to_le_bytes()),
    );
    file.extend(500_u16.to_le_bytes());
    file.extend([0; 6]);
    file.extend(
        [0xffff_u16, 0x8000, 0]
            .iter()
            .flat_map(|part| part.to_le_bytes()),
    );
    file
}

fn near(samples: &Samples, expected: [f64; 3]) {
    let found = samples.positions[0];
    let same = found
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(same, "{found:?} is not {expected:?}");
}

#[test]
fn a_las_scan_is_in_meters() {
    let samples = decode("a.las", &las(0.01, &[])).unwrap();
    near(&samples, [200., 200., -300.]);
    let (_, color, intensity) = point_of(&samples, 0);
    assert_eq!((color, intensity), (Some([255, 128, 0]), Some(500.)));
}

#[test]
fn a_las_scan_with_steps_of_one_meter_is_in_millimeters() {
    near(&decode("a.las", &las(1., &[])).unwrap(), [10.1, 20., -30.]);
}

#[test]
fn a_declared_unit_wins() {
    let text = br#"PROJCS["x",GEOGCS["g",UNIT["degree",0.0174]],UNIT["foot, int",0.3048,AUTHORITY["EPSG","9002"]]]"#;
    let feet = [200. * 0.3048, 200. * 0.3048, -300. * 0.3048];
    near(
        &decode("a.las", &las(0.01, &[(2112, text.to_vec())])).unwrap(),
        feet,
    );
    let keys = |values: [u16; 12]| {
        values
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    };
    let coded = keys([1, 1, 0, 1, 3076, 0, 1, 9002, 0, 0, 0, 0]);
    near(
        &decode("a.las", &las(0.01, &[(34735, coded)])).unwrap(),
        feet,
    );
    let own = keys([1, 1, 0, 2, 3076, 0, 1, 32767, 3077, 34736, 1, 0]);
    let number = 0.3048_f64.to_le_bytes().to_vec();
    let own = [(34735, own), (34736, number)];
    near(&decode("a.las", &las(0.01, &own)).unwrap(), feet);
    let degrees = br#"GEOGCS["g",UNIT["degree",0.0174]]"#.to_vec();
    near(
        &decode("a.las", &las(0.01, &[(2112, degrees)])).unwrap(),
        [200., 200., -300.],
    );
}

#[test]
fn a_las_file_that_is_too_short_or_compressed_is_refused() {
    let mut short = las(0.01, &[]);
    short.pop();
    assert!(
        decode("a.las", &short)
            .unwrap_err()
            .contains("expected 1 records")
    );
    let mut compressed = las(0.01, &[]);
    compressed[104] |= 0x80;
    assert!(
        decode("a.las", &compressed)
            .unwrap_err()
            .contains("compressed")
    );
}
