// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::DocumentId;

fn scan(count: usize) -> Vec<u8> {
    let rows = (0..count).map(|x| format!("{x} 1.5 -2 {x} 10 20 30\n"));
    rows.collect::<String>().into_bytes()
}

fn rows_after(count: usize, limits: [f64; 2]) -> Samples {
    let samples = decode("a.xyz", &scan(count)).unwrap();
    let text = text_of_rows(&samples, even_rows(count, kept_count(count, limits)));
    decode("a.xyz", text.as_bytes()).unwrap()
}

#[test]
fn the_kept_points_are_even_and_keep_their_place_and_color() {
    let kept = rows_after(100, [10.0, 1e6]);
    assert_eq!(kept.positions.len(), 10);
    for (row, [x, y, z]) in kept.positions.iter().enumerate() {
        let gap = (x - row as f64).abs() + (y - 0.15).abs() + (z + 0.2).abs();
        assert!(gap < 1e-9, "point {row}: {x} {y} {z} cm");
    }
    assert_eq!(kept.colors[9], Some([10, 20, 30]));
    assert_eq!(kept.intensities[9], Some(90.0));
}

#[test]
fn the_largest_number_of_points_is_a_limit_after_the_sampling() {
    assert_eq!(rows_after(100, [50.0, 7.0]).positions.len(), 7);
    assert_eq!(kept_count(3, [1.0, 1e6]), 1, "one point stays");
}

#[test]
fn a_part_keeps_the_small_scan_and_refuses_an_empty_one() {
    let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part");
    let made = part.attach_thinned_cloud("a.PTS", &scan(40), [25.0, 1e6]);
    assert_eq!(made.unwrap().total_point_count, 10);
    assert!(
        part.attach_thinned_cloud("b.xyz", b"", [25.0, 1e6])
            .is_err()
    );
}
