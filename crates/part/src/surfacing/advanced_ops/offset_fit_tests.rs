// SPDX-License-Identifier: GPL-2.0-only
//! The offset has its distance everywhere, not only at the solved places (#4405).

use super::super::offset_surface;
use crate::{
    surfacing::primary_surfaces::{NurbsSurfacePatch, primitive_plane, primitive_sphere},
    vec3,
};

/// An arch over 10 x 10 cm, 5 mm high, with degree 2 along U and degree 1 along V.
fn arch(middle: f64) -> NurbsSurfacePatch {
    let row = |x: f64, z: f64| vec![[x, 0.0, z], [x, 10.0, z]];
    let poles = vec![row(0.0, 0.0), row(5.0, middle), row(10.0, 0.0)];
    let (u, v) = (vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]);
    NurbsSurfacePatch::new(2, 1, u, v, poles, None).expect("an arch")
}

/// Largest distance of the offset from the place at `distance` over the same U and V.
fn worst_gap(source: &NurbsSurfacePatch, offset: &NurbsSurfacePatch, distance: f64) -> f64 {
    let ((u0, u1), (v0, v1)) = (source.u_domain(), source.v_domain());
    let shares = (0..=40).flat_map(|i| (0..=40).map(move |j| [i, j].map(|k| f64::from(k) / 40.0)));
    let gaps = shares.filter_map(|[s, t]| {
        let (u, v) = (u0 + (u1 - u0) * s, v0 + (v1 - v0) * t);
        let away = vec3::scale(source.normal(u, v)?, distance);
        let wanted = vec3::add(source.eval(u, v), away);
        Some(vec3::norm(vec3::sub(offset.eval(u, v), wanted)))
    });
    gaps.fold(0.0, f64::max)
}

#[test]
fn the_offset_of_an_arch_has_its_distance_everywhere() {
    for (middle, distance) in [(1.0, 0.2), (4.0, 1.0), (4.0, -1.0)] {
        let source = arch(middle);
        let offset = offset_surface(&source, distance).expect("an offset");
        let gap = worst_gap(&source, &offset, distance);
        assert!(
            gap < 1.2e-3,
            "{gap} cm for the middle {middle} and {distance}"
        );
        assert_eq!(
            offset.v_degree, 1,
            "V is straight, thus it keeps its degree"
        );
    }
}

#[test]
fn a_flat_source_keeps_its_degrees_and_its_knots() {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let plane = primitive_plane([0.0; 3], axes[0], axes[1], 6.0, 4.0).expect("a plane");
    let offset = offset_surface(&plane, 1.75).expect("an offset");
    assert_eq!(
        (&offset.u_knots, offset.u_degree),
        (&plane.u_knots, plane.u_degree)
    );
    assert_eq!(
        (&offset.v_knots, offset.v_degree),
        (&plane.v_knots, plane.v_degree)
    );
}

/// The rational source has poles, where many places of U are one point.
#[test]
fn the_offset_of_a_sphere_is_a_larger_sphere() {
    let sphere = primitive_sphere([0.0; 3], 5.0).expect("a sphere");
    let offset = offset_surface(&sphere, 1.0).expect("an offset");
    let gap = worst_gap(&sphere, &offset, 1.0);
    assert!(gap < 1.2e-3, "{gap} cm from the larger sphere");
}

/// The normal jumps at the knot of the edge, thus the true offset has two parts.
#[test]
fn a_source_with_an_edge_inside_is_refused() {
    let row = |x: f64, z: f64| vec![[x, 0.0, z], [x, 10.0, z]];
    let poles = vec![row(0.0, 0.0), row(5.0, 5.0), row(10.0, 0.0)];
    let (u, v) = (vec![0.0, 0.0, 0.5, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]);
    let roof = NurbsSurfacePatch::new(1, 1, u, v, poles, None).expect("a roof");
    let refusal = offset_surface(&roof, 1.0).expect_err("a roof has an edge");
    assert!(refusal.contains("edge inside"), "{refusal}");
}
