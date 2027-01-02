// SPDX-License-Identifier: GPL-2.0-only
//! The structure and the accuracy of an offset surface (#4405).

use super::*;
use crate::{surfacing::primary_surfaces::primitive_plane, vec3};

/// An arch over 10 x 10 cm with one span of degree 2 along U.
fn arch(middle: f64) -> NurbsSurfacePatch {
    let row = |x: f64, z: f64| vec![[x, 0.0, z], [x, 10.0, z]];
    let poles = vec![row(0.0, 0.0), row(5.0, middle), row(10.0, 0.0)];
    let (u, v) = (vec![0.0, 0.0, 0.0, 2.0, 2.0, 2.0], vec![0.0, 0.0, 1.0, 1.0]);
    NurbsSurfacePatch::new(2, 1, u, v, poles, None).expect("an arch")
}

fn with(mode: OffsetMode) -> OffsetRecipe {
    OffsetRecipe {
        mode: Some(mode),
        ..OffsetRecipe::default()
    }
}

fn automatic(tolerance: f64, min_span: f64) -> OffsetRecipe {
    with(OffsetMode::Automatic {
        tolerance,
        min_span,
    })
}

/// The largest distance from the exact offset over these shares of V.
fn worst_gap(source: &NurbsSurfacePatch, offset: &NurbsSurfacePatch, shares: &[f64]) -> f64 {
    let (start, end) = source.u_domain();
    let places = (0..=60).map(|i| start + (end - start) * f64::from(i) / 60.0);
    let gap = |u: f64, v: f64| {
        let away = vec3::scale(source.normal(u, v).expect("a normal"), 1.0);
        vec3::dist(offset.eval(u, v), vec3::add(source.eval(u, v), away))
    };
    let gaps = places.flat_map(|u| shares.iter().map(move |v| gap(u, *v)));
    gaps.fold(0.0, f64::max)
}

#[test]
fn a_larger_tolerance_gives_fewer_spans_and_keeps_its_limit() {
    let source = arch(4.0);
    let poles = [1.0e-3, 0.05].map(|tolerance| {
        let offset = automatic(tolerance, 0.0).offset(&source, 1.0).expect("fit");
        let gap = worst_gap(&source, &offset, &[0.0, 0.5, 1.0]);
        assert!(gap < 1.2 * tolerance, "{gap} cm for {tolerance} cm");
        offset.poles_u()
    });
    assert!(poles[0] > poles[1], "{poles:?}");
}

#[test]
fn a_tolerance_that_needs_shorter_spans_is_refused_with_both_values() {
    let refusal = automatic(1.0e-3, 9.0).offset(&arch(4.0), 1.0);
    let refusal = refusal.expect_err("spans shorter than 90 mm");
    assert!(refusal.contains("90 mm"), "{refusal}");
    assert!(refusal.contains("minimum span length"), "{refusal}");
}

#[test]
fn an_explicit_offset_has_the_given_structure_on_the_domain_of_the_source() {
    let mode = OffsetMode::Explicit {
        degrees: [3, 2],
        spans: [4, 1],
    };
    let offset = with(mode).offset(&arch(2.0), 1.0).expect("an offset");
    assert_eq!((offset.u_degree, offset.v_degree), (3, 2));
    assert_eq!((offset.poles_u(), offset.poles_v()), (7, 3));
    assert_eq!(offset.u_domain(), (0.0, 2.0));
}

#[test]
fn an_original_offset_has_the_structure_of_the_source() {
    let source = arch(4.0);
    let offset = with(OffsetMode::Original).offset(&source, 1.0);
    let offset = offset.expect("an offset");
    assert_eq!(offset.u_knots, source.u_knots);
    assert_eq!(offset.poles_u(), source.poles_u());
    let middle = vec3::sub(offset.eval(1.0, 0.5), source.eval(1.0, 0.5));
    assert!((middle[2] - 1.0).abs() < 1e-9, "exact at the pole places");
}

#[test]
fn a_cv_offset_moves_each_pole_by_the_distance() {
    let source = arch(4.0);
    let offset = with(OffsetMode::CvOffset).offset(&source, 1.0);
    let offset = offset.expect("an offset");
    let poles = source.cv_grid.iter().zip(&offset.cv_grid);
    for (before, after) in poles.flat_map(|(a, b)| a.iter().zip(b)) {
        assert!((vec3::dist(*before, *after) - 1.0).abs() < 1e-12);
    }
}

#[test]
fn a_flipped_offset_is_on_the_other_side() {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let plane = primitive_plane([0.0; 3], axes[0], axes[1], 6.0, 4.0).expect("a plane");
    let flipped = OffsetRecipe {
        flipped: true,
        ..OffsetRecipe::default()
    };
    let heights = [OffsetRecipe::default(), flipped].map(|recipe| {
        recipe
            .offset(&plane, 1.5)
            .expect("an offset")
            .eval(0.5, 0.5)[2]
    });
    assert_eq!(heights, [1.5, -1.5]);
}

/// For both kinds of structure the edges along V = 0 and V = 1 are nearer to the exact offset.
#[test]
fn edge_accuracy_makes_the_edges_more_accurate() {
    let explicit = with(OffsetMode::Explicit {
        degrees: [3, 1],
        spans: [1, 1],
    });
    for recipe in [automatic(0.05, 0.0), explicit] {
        let accurate = OffsetRecipe {
            edge_accuracy: true,
            ..recipe
        };
        let source = arch(4.0);
        let [plain, accurate] = [recipe, accurate].map(|recipe| {
            let offset = recipe.offset(&source, 1.0).expect("an offset");
            worst_gap(&source, &offset, &[0.0, 1.0])
        });
        assert!(accurate < plain, "{accurate} cm and {plain} cm: {recipe:?}");
    }
}

#[test]
fn the_sizes_of_the_recipe_follow_their_parameters() {
    let mut recipe = OffsetRecipe::default();
    assert!(recipe.follow("deviationTolerance", 0.02));
    assert!(recipe.follow("minSpanLength", 0.5));
    assert_eq!(recipe, automatic(0.02, 0.5));
    assert!(!recipe.follow("distance", 1.0));
    assert!(!with(OffsetMode::CvOffset).follow("minSpanLength", 1.0));
}

#[test]
fn a_corner_distance_follows_its_parameter() {
    let mut recipe = OffsetRecipe {
        corners: Some([1.0; 4]),
        ..OffsetRecipe::default()
    };
    assert!(recipe.follow("cornerDistances/2", 3.0));
    assert_eq!(recipe.corners, Some([1.0, 1.0, 3.0, 1.0]));
    assert!(!recipe.follow("cornerDistances/4", 1.0));
}

#[test]
fn the_distance_between_the_corners_is_bilinear() {
    let source = arch(0.0);
    let recipe = OffsetRecipe {
        corners: Some([0.1, 0.2, 0.3, 0.4]),
        ..OffsetRecipe::default()
    };
    let offset = recipe.offset(&source, 0.0).expect("an offset");
    for ([u, v], height) in [([0.0, 0.0], 0.1), ([2.0, 0.0], 0.2), ([2.0, 1.0], 0.3)] {
        assert!((offset.eval(u, v)[2].abs() - height).abs() < 1e-9);
    }
    assert!((offset.eval(0.5, 0.5)[2].abs() - 0.25).abs() < 1e-3);
}

#[test]
fn a_plain_recipe_has_one_form_and_an_old_file_reads_it() {
    let plain = OffsetRecipe::default();
    assert_eq!(OffsetRecipe::stored(plain.effective_mode()), None);
    assert!(plain.is_plain());
    let read: OffsetRecipe = serde_json::from_str("{}").expect("no option");
    assert_eq!(read, plain);
    let recipe = automatic(0.01, 0.01);
    let text = serde_json::to_string(&recipe).expect("text");
    assert_eq!(
        serde_json::from_str::<OffsetRecipe>(&text).expect("read"),
        recipe
    );
}
