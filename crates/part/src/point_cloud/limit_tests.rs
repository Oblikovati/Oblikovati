// SPDX-License-Identifier: GPL-2.0-only
//! The limits for the memory and for the frame time of a large scan (#4390).
//!
//! A row of zeros takes address space and almost no memory, thus these scans cost little.

use super::{
    cloud::{PointCloud, Scan},
    samples::{Sample, Samples, check_count, decode},
};

const MOST: usize = 50_000_000;
const DRAWN: usize = 3_000_000;

fn scan_of(points: usize) -> Samples {
    let mut samples = Samples::in_unit(1.);
    samples.positions = vec![[0.; 3]; points];
    samples
}

fn cloud_of(points: usize) -> PointCloud {
    let scan = Scan {
        source: "large.xyz".into(),
        bytes: Vec::new(),
        samples: scan_of(points),
        issue: None,
    };
    PointCloud::new("Large".into(), scan)
}

fn assert_refused(refusal: &str) {
    for part in ["50000001 points", "at most 50000000 points"] {
        assert!(refusal.contains(part), "{part}: {refusal}");
    }
}

#[test]
fn the_largest_scan_is_accepted_and_one_more_point_is_refused() {
    assert_eq!(check_count(MOST), Ok(()));
    assert_refused(&check_count(MOST + 1).unwrap_err());
}

/// A text file has no count, thus only the added points can show that it is too large.
#[test]
fn a_full_scan_refuses_the_next_point() {
    let mut full = scan_of(MOST);
    let next = Sample {
        at: [1.; 3],
        color: None,
        intensity: None,
    };
    assert_refused(&full.push(next).unwrap_err());
    assert_eq!(full.positions.len(), MOST);
}

/// The count in the header is enough for the refusal; the file does not need its points.
#[test]
fn a_file_that_declares_too_many_points_is_refused_before_they_are_read() {
    let header = "ply\nformat ascii 1.0\nelement vertex 50000001\nproperty float x\nproperty float y\nproperty float z\nend_header\n";
    assert_refused(&decode("large.ply", header.as_bytes()).unwrap_err());
    let mut las = vec![0; 227];
    las[..4].copy_from_slice(b"LASF");
    las[105..107].copy_from_slice(&20_u16.to_le_bytes());
    las[107..111].copy_from_slice(&50_000_001_u32.to_le_bytes());
    assert_refused(&decode("large.las", &las).unwrap_err());
}

#[test]
fn the_view_draws_an_even_selection_up_to_the_drawn_limit() {
    assert_eq!(cloud_of(DRAWN).displayed_count(), DRAWN);
    let mut large = cloud_of(DRAWN * 2);
    assert_eq!(large.displayed_count(), DRAWN);
    let shown: Vec<usize> = large.displayed().map(|(index, _)| index).collect();
    assert_eq!(shown.len(), DRAWN);
    assert!(shown.windows(2).all(|pair| pair[1] - pair[0] == 2));
    large.budget = DRAWN + 1;
    assert_eq!(large.displayed_count(), DRAWN, "a user cannot raise it");
    large.budget = 10;
    assert_eq!(large.displayed_count(), 10);
}
