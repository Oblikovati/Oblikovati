// SPDX-License-Identifier: GPL-2.0-only
use super::super::{
    decimate_large::decimate_mesh_spatial_clustering, mesh_deviation, test_sheets::sheet,
};

/// The border of the coarse mesh was 0.8 mm inside the border of the source.
#[test]
fn a_coarse_mesh_keeps_its_border_and_its_corners() {
    let waves = sheet(120, |x, y| 0.3 * (x * 0.6).sin() * (y * 0.6).cos());
    let coarse = decimate_mesh_spatial_clustering(&waves, 2_880);
    let deviation = mesh_deviation(&waves, &coarse);
    assert!(deviation < 0.005, "{deviation} cm");
    for corner in [0, 120, 121 * 120, 121 * 121 - 1] {
        let corner = waves.vertices[corner];
        assert!(coarse.vertices.contains(&corner), "{corner:?}");
    }
}
