// SPDX-License-Identifier: GPL-2.0-only
//! Rolled edges on a flat plate and on a cylinder, against their analytic values (#4405).
use super::*;
use crate::{
    surfacing::{
        primary_surfaces::{primitive_plane, primitives::primitive_cylinder},
        trim_extend::{TrimKeepRegion, signed_area_2d, trim_surface_with_uv_loop},
    },
    vec3,
};

type Vec3 = [f64; 3];

/// A plate from (0, 0, 0) to (10, 10, 0) cm with the normal +Z.
pub(super) fn plate() -> NurbsSurfacePatch {
    primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0).unwrap()
}

pub(super) fn line(start: Vec3, end: Vec3) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(1, vec![start, end], None).unwrap()
}

/// A line on the plate at this X, in the direction of +Y.
fn line_at(x: f64) -> NurbsCurve3D {
    line([x, 0.0, 0.0], [x, 10.0, 0.0])
}

/// A tube with the radius 2 mm and a flange of 8 mm.
pub(super) fn tube(panel: NurbsSurfacePatch, curve: NurbsCurve3D) -> RolledEdgeSpec {
    let side = RollSide {
        panel,
        panel_body: None,
        curves: vec![curve],
        start: RollStart::Contact,
        section: RollSection {
            mode: SurfaceFilletMode::Circular,
            measure: RollMeasure::Radius,
            size: RollLaw::constant(0.2),
            form_factor: 1.0,
            flip: false,
        },
        flange: RollFlange {
            create: true,
            end: RollEnd::Sweep,
            angle: RollLaw::constant(90.0),
            length: RollLaw::constant(0.8),
            flip: false,
        },
        range: [0.0, 1.0],
    };
    RolledEdgeSpec {
        sides: vec![side],
        gap: None,
        trim: FilletTrimType::None,
        show_wall: false,
        variable: RollVariable::Radius,
        chain: false,
        piece: RollPiece::FirstRoll,
    }
}

/// A fillet with the radius 2 mm against a wall through the edge x = 10.
pub(super) fn walled(angle: f64) -> RolledEdgeSpec {
    let mut spec = tube(plate(), line_at(10.0));
    spec.sides[0].start = RollStart::Wall(RollWall {
        direction: WallDirection::Normal,
        angle: RollLaw::constant(angle),
        flip: false,
    });
    spec
}

/// A gap of 4 mm in the plate at x = 4, with G1 sections on the side against the normal.
fn gap() -> RolledEdgeSpec {
    let mut spec = tube(plate(), line_at(4.0));
    spec.sides[0].start = RollStart::Wall(RollWall {
        direction: WallDirection::Normal,
        angle: RollLaw::constant(0.0),
        flip: true,
    });
    spec.sides.push(spec.sides[0].clone());
    spec.gap = Some(RollGap {
        distance: RollLaw::constant(0.4),
        is_centered: true,
        flip: false,
        closeout: true,
    });
    spec.trim = FilletTrimType::Automatic;
    spec
}

fn body(spec: &RolledEdgeSpec, piece: RollPiece) -> BrepBodyModel {
    build_rolled_edge(&spec.with_piece(piece)).unwrap()
}

pub(super) fn patch(spec: &RolledEdgeSpec, piece: RollPiece) -> NurbsSurfacePatch {
    NurbsSurfacePatch::from_brep_body_first_surface(&body(spec, piece)).unwrap()
}

pub(super) fn assert_at(found: Vec3, wanted: Vec3) {
    assert!(vec3::dist(found, wanted) < 1e-4, "{found:?} {wanted:?}");
}

fn refusal(spec: &RolledEdgeSpec) -> String {
    build_rolled_edge(spec).unwrap_err()
}

/// The area of the trimmed plate in cm².
pub(super) fn plate_area(body: &BrepBodyModel) -> f64 {
    let places = |face: &crate::feature::non_parametric_base::BrepFaceModel| {
        let uses = face.loops[0].uses.iter();
        let first = uses.map(|edge| &edge.pcurve.as_ref().unwrap().poles[0]);
        first.map(|pole| [pole.x, pole.y]).collect::<Vec<_>>()
    };
    let areas = body.faces.iter().map(|face| signed_area_2d(&places(face)));
    areas.sum::<f64>() * 100.0
}

#[test]
fn a_tube_starts_at_its_curve_and_its_flange_continues_it() {
    let spec = tube(plate(), line_at(8.0));
    let (roll, flange) = (
        patch(&spec, RollPiece::FirstRoll),
        patch(&spec, RollPiece::FirstFlange),
    );
    for part in [0.0, 0.3, 1.0] {
        let y = 10.0 * part;
        assert_at(roll.eval(part, 0.0), [8.0, y, 0.0]);
        assert_at(roll.eval(part, 1.0), [8.2, y, -0.2]);
        assert_at(flange.eval(part, 0.0), [8.2, y, -0.2]);
        assert_at(flange.eval(part, 1.0), [8.2, y, -1.0]);
        let middle = vec3::dist(roll.eval(part, 0.5), [8.0, y, -0.2]);
        assert!((middle - 0.2).abs() < 1e-9, "{middle}");
        let tangent = vec3::normalize(roll.dv(part, 0.0), 1e-12).unwrap();
        assert!(vec3::dist(tangent, [1.0, 0.0, 0.0]) < 1e-9, "{tangent:?}");
    }
}

#[test]
fn the_two_flips_of_a_tube_change_its_two_directions() {
    let mut spec = tube(plate(), line_at(8.0));
    spec.sides[0].section.flip = true;
    assert_at(
        patch(&spec, RollPiece::FirstRoll).eval(0.5, 1.0),
        [8.2, 5.0, 0.2],
    );
    spec.sides[0].flange.flip = true;
    let flange = patch(&spec, RollPiece::FirstFlange);
    assert_at(flange.eval(0.5, 0.0), [7.8, 5.0, 0.2]);
    assert_at(flange.eval(0.5, 1.0), [7.8, 5.0, 1.0]);
}

/// A turn of 180 degrees needs two arcs, and both are on the circle.
#[test]
fn a_hem_turns_back_under_the_plate() {
    let mut spec = tube(plate(), line_at(10.0));
    spec.sides[0].flange.angle = RollLaw::constant(180.0);
    let roll = patch(&spec, RollPiece::FirstRoll);
    for v in [0.0, 0.2, 0.5, 0.9] {
        let radius = vec3::dist(roll.eval(0.5, v), [10.0, 5.0, -0.2]);
        assert!((radius - 0.2).abs() < 1e-9, "{radius}");
    }
    let flange = patch(&spec, RollPiece::FirstFlange);
    assert_at(flange.eval(0.5, 1.0), [9.2, 5.0, -0.4]);
}

/// The tube on the end of a cylinder is a part of a torus.
#[test]
fn a_tube_on_a_closed_edge_is_a_torus() {
    let pipe = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 2.0, 5.0).unwrap();
    let along_v = vec3::norm(pipe.dv(0.0, 0.5)) > 1e-9 && pipe.v_degree == 1;
    let side = if along_v {
        super::super::SurfaceEdgeSide::VMax
    } else {
        super::super::SurfaceEdgeSide::UMax
    };
    let edge = super::super::extract_edge_curve(&pipe, side).unwrap();
    let height = edge.eval(edge.domain().0)[2];
    let roll = patch(&tube(pipe, edge), RollPiece::FirstRoll);
    for (u, v) in [(0.0, 0.5), (0.21, 0.3), (0.5, 1.0), (0.83, 0.7)] {
        let [x, y, z] = roll.eval(u, v);
        let tube_radius = (x.hypot(y) - 1.8).hypot(z - height);
        assert!((tube_radius - 0.2).abs() < 1e-4, "{tube_radius}");
    }
}

#[test]
fn a_fillet_against_a_wall_keeps_the_perimeter() {
    let spec = walled(0.0);
    let roll = patch(&spec, RollPiece::FirstRoll);
    assert_at(roll.eval(0.4, 0.0), [9.8, 4.0, 0.0]);
    assert_at(roll.eval(0.4, 1.0), [10.0, 4.0, 0.2]);
    let flange = patch(&spec, RollPiece::FirstFlange);
    assert_at(flange.eval(0.4, 1.0), [10.0, 4.0, 1.0]);
}

/// A wall that leans out by 30 degrees leaves a turn of 60 degrees.
#[test]
fn a_leaning_wall_changes_the_contact_and_the_turn() {
    let mut spec = walled(30.0);
    spec.sides[0].flange.end = RollEnd::Tangent;
    let roll = patch(&spec, RollPiece::FirstRoll);
    let back = 0.2 * 30.0_f64.to_radians().tan();
    assert_at(roll.eval(0.5, 0.0), [10.0 - back, 5.0, 0.0]);
    let (sine, cosine) = 30.0_f64.to_radians().sin_cos();
    assert_at(
        roll.eval(0.5, 1.0),
        [10.0 + back * sine, 5.0, back * cosine],
    );
    let flange = patch(&spec, RollPiece::FirstFlange);
    let across = vec3::scale(
        vec3::sub(flange.eval(0.5, 1.0), flange.eval(0.5, 0.0)),
        1.25,
    );
    assert_at(across, [sine, 0.0, cosine]);
}

#[test]
fn a_draft_wall_follows_its_vector_and_cannot_be_in_the_panel() {
    let draft = |vector| {
        let mut spec = walled(0.0);
        let RollStart::Wall(wall) = &mut spec.sides[0].start else {
            unreachable!()
        };
        wall.direction = WallDirection::Draft(vector);
        spec.sides[0].flange.end = RollEnd::Tangent;
        spec.show_wall = true;
        spec
    };
    let wall = patch(&draft([0.0, 0.0, -2.0]), RollPiece::Wall);
    let end = wall.eval(0.5, 1.0);
    assert!((end[0] - 10.0).abs() < 1e-9 && end[2] < -0.2, "{end:?}");
    let text = refusal(&draft([1.0, 0.0, 0.0]));
    assert!(text.contains("degrees from the panel"), "{text}");
}

#[test]
fn a_free_section_has_the_asked_radius_in_its_middle() {
    for mode in [SurfaceFilletMode::G1Tangent, SurfaceFilletMode::G2Curvature] {
        let mut spec = walled(0.0);
        let section = &mut spec.sides[0].section;
        section.mode = mode;
        section.measure = RollMeasure::CenterRadius;
        section.size = RollLaw::constant(0.5);
        section.form_factor = 0.5;
        let roll = patch(&spec, RollPiece::FirstRoll);
        let (_, tangent) = (roll.eval(0.5, 0.5), roll.dv(0.5, 0.5));
        let step = 1e-4;
        let [before, after] = [0.5 - step, 0.5 + step].map(|v| roll.dv(0.5, v));
        let second = vec3::scale(vec3::sub(after, before), 0.5 / step);
        let bend = vec3::norm(vec3::cross(tangent, second)) / vec3::norm(tangent).powi(3);
        assert!((1.0 / bend - 0.5).abs() < 1e-4, "{mode:?} {bend}");
        let start = vec3::normalize(roll.dv(0.5, 0.0), 1e-12).unwrap();
        assert!(vec3::dist(start, [1.0, 0.0, 0.0]) < 1e-9, "{start:?}");
    }
}

#[test]
fn the_tangent_offset_is_the_distance_to_the_corner() {
    let mut spec = walled(30.0);
    spec.sides[0].section.measure = RollMeasure::TangentOffset;
    spec.sides[0].flange.end = RollEnd::Tangent;
    assert_at(
        patch(&spec, RollPiece::FirstRoll).eval(0.5, 0.0),
        [9.8, 5.0, 0.0],
    );
}

/// The draft is the angle between the flange and the pull direction.
#[test]
fn a_drafted_flange_has_its_angle_to_the_pull_direction() {
    let mut spec = tube(plate(), line_at(8.0));
    spec.sides[0].flange.end = RollEnd::Draft([0.0, 0.6, 0.8]);
    spec.sides[0].flange.angle = RollLaw::constant(5.0);
    let flange = patch(&spec, RollPiece::FirstFlange);
    let normal = flange.normal(0.5, 0.5).unwrap();
    let sine = vec3::dot(normal, [0.0, 0.6, 0.8]).abs();
    assert!((sine - 5.0_f64.to_radians().sin()).abs() < 1e-6, "{sine}");
    let across = vec3::sub(flange.eval(0.5, 1.0), flange.eval(0.5, 0.0));
    assert!(across[0] > 0.0 && across[2] < 0.0, "{across:?}");
    spec.sides[0].flange.angle = RollLaw::constant(60.0);
    let text = refusal(&spec);
    assert!(text.contains("60.00 degrees from the pull"), "{text}");
}

#[test]
fn each_law_changes_its_own_size() {
    let mut spec = tube(plate(), line_at(8.0));
    let law = |ends: f64, middle| {
        RollLaw::constant(ends).through(vec![(0.0, ends), (0.5, middle), (1.0, ends)])
    };
    spec.sides[0].section.size = law(0.2, 0.4).unwrap();
    spec.sides[0].flange.length = law(0.8, 1.2).unwrap();
    let flange = patch(&spec, RollPiece::FirstFlange);
    assert_at(flange.eval(0.5, 1.0), [8.4, 5.0, -1.6]);
    assert_at(flange.eval(0.0, 1.0), [8.2, 0.0, -1.0]);
}

#[test]
fn the_range_gives_a_part_of_the_curve() {
    let mut spec = tube(plate(), line_at(8.0));
    spec.sides[0].range = [0.2, 0.9];
    let roll = patch(&spec, RollPiece::FirstRoll);
    assert_at(roll.eval(0.0, 0.0), [8.0, 2.0, 0.0]);
    assert_at(roll.eval(1.0, 0.0), [8.0, 9.0, 0.0]);
}

/// The two walls have exactly the gap between them, and the closeout connects the flanges.
#[test]
fn a_centered_gap_is_symmetric_about_its_curve() {
    let spec = gap();
    let [first, second] = [RollPiece::FirstFlange, RollPiece::SecondFlange]
        .map(|piece| patch(&spec, piece).eval(0.5, 1.0));
    let (left, right) = if first[0] < second[0] {
        (first, second)
    } else {
        (second, first)
    };
    assert_at(left, [3.8, 5.0, -1.0]);
    assert_at(right, [4.2, 5.0, -1.0]);
    let closeout = patch(&spec, RollPiece::Closeout);
    assert_at(closeout.eval(0.5, 0.5), [4.0, 5.0, -1.0]);
    let panel = body(&spec, RollPiece::FirstPanel);
    assert_eq!(panel.faces.len(), 2);
    assert!(
        (plate_area(&panel) - 92.0).abs() < 1e-3,
        "{}",
        plate_area(&panel)
    );
}

/// The outside of a curve at x = 4 is the side of x = 0, thus the primary side is the larger one.
#[test]
fn the_gap_is_on_the_primary_side_or_on_the_other_one() {
    let mut spec = gap();
    let end = |spec: &RolledEdgeSpec, piece| patch(spec, piece).eval(0.5, 1.0)[0];
    for (flip, wanted) in [(false, [4.4, 4.0]), (true, [4.0, 3.6])] {
        let gap = spec.gap.as_mut().unwrap();
        (gap.is_centered, gap.flip) = (false, flip);
        let found = [RollPiece::FirstFlange, RollPiece::SecondFlange].map(|it| end(&spec, it));
        let gaps = found.iter().zip(wanted).map(|(a, b)| (a - b).abs());
        assert!(gaps.fold(0.0, f64::max) < 1e-4, "{found:?} {wanted:?}");
    }
}

/// A side with a shorter range leaves the panel up to the curve.
#[test]
fn the_ranges_of_the_two_sides_make_one_opening() {
    let mut spec = gap();
    spec.sides[0].range = [0.2, 0.8];
    let panel = body(&spec, RollPiece::FirstPanel);
    assert!(
        (plate_area(&panel) - (100.0 - 2.4 - 4.0)).abs() < 1e-3,
        "{}",
        plate_area(&panel)
    );
}

#[test]
fn the_panel_ends_at_the_contact() {
    let trimmed = |mut spec: RolledEdgeSpec| {
        spec.trim = FilletTrimType::Automatic;
        plate_area(&body(&spec, RollPiece::FirstPanel))
    };
    let edge = trimmed(walled(0.0));
    assert!((edge - 98.0).abs() < 1e-3, "{edge}");
    let inside = trimmed(tube(plate(), line_at(8.0)));
    assert!((inside - 80.0).abs() < 1e-3, "{inside}");
    let mut short = tube(plate(), line_at(8.0));
    short.sides[0].range = [0.1, 0.8];
    short.trim = FilletTrimType::Automatic;
    let text = refusal(&short.with_piece(RollPiece::FirstPanel));
    assert!(text.contains("range 0 to 1"), "{text}");
}

/// The cut of the plate at x = 6 gives a new edge, whose outside is not the nearest natural side.
#[test]
fn the_outside_of_a_trimmed_edge_is_away_from_the_material() {
    let kept = [[0.0, 0.0], [0.6, 0.0], [0.6, 1.0], [0.0, 1.0]];
    let cut = trim_surface_with_uv_loop(&plate(), &kept, TrimKeepRegion::KeepInside).unwrap();
    let mut spec = tube(plate(), line_at(6.0));
    spec.sides[0].panel_body = Some(Box::new(cut));
    assert_at(
        patch(&spec, RollPiece::FirstRoll).eval(0.5, 1.0),
        [6.2, 5.0, -0.2],
    );
}

#[test]
fn a_roll_that_does_not_fit_tells_the_place() {
    let arc = |radius: f64| {
        let corner = radius;
        let poles = vec![
            [5.0 + radius, 5.0, 0.0],
            [5.0 + corner, 5.0 + corner, 0.0],
            [5.0, 5.0 + radius, 0.0],
        ];
        let weights = Some(vec![1.0, std::f64::consts::FRAC_1_SQRT_2, 1.0]);
        NurbsCurve3D::from_cvs(2, poles, weights).unwrap()
    };
    let mut spec = tube(plate(), arc(0.5));
    spec.sides[0].flange.flip = true;
    spec.sides[0].section.size = RollLaw::constant(0.7);
    let text = refusal(&spec);
    assert!(text.contains("folds from 0 % to 100 %"), "{text}");
    let mut wide = walled(0.0);
    wide.sides[0].section.size = RollLaw::constant(11.0);
    let text = refusal(&wide);
    assert!(
        text.contains("at 0 % of the curve") && text.contains("110.000 mm"),
        "{text}"
    );
}

#[test]
fn a_corner_and_two_panels_with_an_angle_are_refused() {
    let mut spec = tube(plate(), line([8.0, 0.0, 0.0], [8.0, 5.0, 0.0]));
    let second = line([8.0, 5.0, 0.0], [5.0, 5.0, 0.0]);
    spec.sides[0].curves.push(second);
    let text = refusal(&spec);
    assert!(text.contains("turns 90.00 degrees"), "{text}");
    let mut pair = gap();
    pair.sides[0].curves = vec![line_at(10.0)];
    pair.sides[1].curves = vec![line_at(10.0)];
    pair.sides[1].panel = primitive_plane(
        [10.0, 0.0, 0.0],
        [0.6, 0.0, 0.8],
        [0.0, 1.0, 0.0],
        5.0,
        10.0,
    )
    .unwrap();
    let text = refusal(&pair);
    assert!(text.contains("Inputs not tangent continuous"), "{text}");
}

/// Two plates that meet at x = 10 are as one plate with a curve there.
#[test]
fn a_gap_between_two_panels_has_the_same_size() {
    let mut pair = gap();
    pair.sides[0].curves = vec![line_at(10.0)];
    pair.sides[1].curves = vec![line([10.0, 10.0, 0.0], [10.0, 0.0, 0.0])];
    pair.sides[1].panel = primitive_plane(
        [10.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        5.0,
        10.0,
    )
    .unwrap();
    assert_at(
        patch(&pair, RollPiece::FirstFlange).eval(0.5, 1.0),
        [9.8, 5.0, -1.0],
    );
    assert_at(
        patch(&pair, RollPiece::SecondFlange).eval(0.5, 1.0),
        [10.2, 5.0, -1.0],
    );
    let closeout = patch(&pair, RollPiece::Closeout);
    assert_at(closeout.eval(0.0, 1.0), [10.2, 0.0, -1.0]);
    assert!(pair.other_pieces().contains(&RollPiece::SecondPanel));
}

/// The ball was held in the domain 0 to 1, thus it did not get to the edge of other panels (#4405).
#[test]
fn a_panel_can_have_a_domain_of_its_own() {
    let mut spec = walled(0.0);
    let panel = &mut spec.sides[0].panel;
    panel.u_knots.iter_mut().for_each(|knot| *knot *= 4.0);
    panel.v_knots.iter_mut().for_each(|knot| *knot *= 7.0);
    assert_at(
        patch(&spec, RollPiece::FirstRoll).eval(0.4, 0.0),
        [9.8, 4.0, 0.0],
    );
}
