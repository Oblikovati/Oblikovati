// SPDX-License-Identifier: GPL-2.0-only
//! Planarization, primitives, retopology, sweeps, and symmetry of subdivision bodies. The
//! application has the freeform primitives and the freeform face (#4304, review of #4453).

use super::{
    cages::{BODY, Cage, add_sheet, cage_of, crease_near, made_cage, move_vertices},
    meshes::{Triangle, add_mesh, cross, distance_to, grid, triangles_of},
};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_freeform_cage_min_faces,
            audit::notes::{recall, remember},
            domain_checks::create_keypoint_circle,
            edit_panel::set_open_choice,
            eval::blackbox::set_live_symmetry,
            geometry_probe::{Point3, distance, dot, minus},
            shared::{click_ui_widget, create_cv_curve, create_nurbs_primitive},
            tool_picks::{accept, begin, made, pick_at, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const PLANARIZE: &str = "Subdiv Planarize Edges";
const CYLINDER: &str = "Freeform.Cylinder";
const FREEFORM_FACE: &str = "Freeform.Face";
const REFORM: &str = "Subdiv Reform";
const REVOLVE: &str = "Subdiv Revolve";
const SMOOTH: &str = "Subdiv Smooth";
const SWEEP: &str = "Subdiv Sweep";
const SYMMETRY_ALIGN: &str = "Subdiv Symmetry Align";
const MESH: &str = "ReferenceMesh";
/// Distance in cm of the CVs of a sheet of 4 x 4 faces with a side of 10 cm.
const CV_STEP: f64 = 2.5;
/// Largest distance in cm of a CV from the plane or the line that it is on.
const ON_CM: f64 = 1e-3;

/// Index of the cage vertex that is nearest to `at`.
fn vertex_near(cage: &Cage, at: Point3) -> usize {
    let far = |index: &usize| distance(cage.vertices[*index], at);
    let nearest = (0..cage.vertices.len()).min_by(|a, b| far(a).total_cmp(&far(b)));
    nearest.expect("a cage with a vertex")
}

/// The CV row at y = 0 of a sheet of 4 x 4 faces.
fn middle_row(cage: &Cage) -> Vec<Point3> {
    let places = [-2.0, -1.0, 0.0, 1.0, 2.0].map(|step| [step * CV_STEP, 0.0, 0.0]);
    places
        .map(|at| cage.vertices[vertex_near(cage, at)])
        .to_vec()
}

/// A sheet whose middle row goes up and down by 5 mm, and from side to side. A row that only goes
/// up and down is already in one vertical plane, thus it proves nothing.
fn add_wavy_sheet(world: &mut BddWorld) {
    add_sheet(world, BODY, 4);
    let cage = cage_of(world, BODY);
    for (step, side, height) in [(-1.0, 0.4, 0.5), (0.0, -0.3, -0.5), (1.0, 0.1, 0.5)] {
        let vertex = vertex_near(&cage, [step * CV_STEP, 0.0, 0.0]);
        move_vertices(world, BODY, &[vertex], [0.0, side, height]);
    }
    let off = off_plane(&middle_row(&cage_of(world, BODY)));
    assert!(off > 0.1, "expected a row that is not flat, got {off} cm");
}

/// Largest distance in cm of a place from the plane through the first, the last and the place that
/// is most to one side of them.
fn off_plane(row: &[Point3]) -> f64 {
    let along = minus(row[row.len() - 1], row[0]);
    let normals = row.iter().map(|at| cross(along, minus(*at, row[0])));
    let size = |v: &Point3| dot(*v, *v).sqrt();
    let widest = normals.max_by(|a, b| size(a).total_cmp(&size(b)));
    let normal = widest.expect("a row with a place");
    let length = size(&normal).max(f64::MIN_POSITIVE);
    let far = |at: &Point3| (dot(minus(*at, row[0]), normal) / length).abs();
    row.iter().map(far).fold(0.0, f64::max)
}

#[given("a wavy subdivision edge loop")]
#[given("an open chain of 4 edges with Lock Ends on")]
fn given_wavy_edge_loop(world: &mut BddWorld) {
    add_wavy_sheet(world);
}

fn pick_row_edges(world: &mut BddWorld) {
    let row = middle_row(&cage_of(world, BODY));
    begin(world, PLANARIZE);
    for ends in row.windows(2) {
        let middle = std::array::from_fn(|axis| (ends[0][axis] + ends[1][axis]) / 2.0);
        pick_at(world, "Edges", middle);
    }
}

#[when("I planarize it to its best-fit plane")]
fn when_planarize_best_fit(world: &mut BddWorld) {
    pick_row_edges(world);
    set_open_choice(world, "Plane Type", "Best Fit");
    accept(world);
}

#[then("all CVs of the loop lie in one plane")]
fn then_all_cvs_in_one_plane(world: &mut BddWorld) {
    let row = middle_row(&made_cage(world));
    let off = off_plane(&row);
    assert!(off < ON_CM, "{off} cm from one plane: {row:?}");
}

#[when("I planarize")]
fn when_planarize_chain(world: &mut BddWorld) {
    pick_row_edges(world);
    expect::widget_checked(world, &["Lock Ends"], true);
    accept(world);
}

#[then("the two end CVs have not moved")]
fn then_end_cvs_not_moved(world: &mut BddWorld) {
    then_all_cvs_in_one_plane(world);
    let row = middle_row(&made_cage(world));
    assert_eq!(
        [row[0], row[4]],
        [[-5.0, 0.0, 0.0], [5.0, 0.0, 0.0]],
        "ends of the chain"
    );
}

#[when("I create a subdivision cube primitive")]
fn when_create_subd_cube_primitive(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "SubDCube1");
}

#[then("a subdivision body with a cube cage and a smooth limit surface is created")]
fn then_cube_cage_and_smooth_limit(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 6);
}

#[when("I set cylinder Spans Radial to 2")]
fn when_set_cylinder_spans_radial_2(world: &mut BddWorld) {
    begin(world, CYLINDER);
    fill_field(world, "Faces Around", "2");
}

#[then("it is clamped to 3")]
fn then_clamped_to_3(world: &mut BddWorld) {
    expect::field_value(world, "Faces Around", "3");
}

/// The triangles of a curved panel from 0 to 10 cm, 1 cm high in its middle.
fn curved_panel() -> Vec<Triangle> {
    let height = |x: f64, y: f64| x * (10.0 - x) * y * (10.0 - y) / 625.0;
    grid([0.0; 2], [10.0; 2], 10, height, |_, _| true)
}

#[given("a scanned mesh")]
#[given(regex = r"^a (?:reference|target) mesh$")]
fn given_scanned_mesh(world: &mut BddWorld) {
    add_mesh(world, MESH, &curved_panel());
}

#[when("I reform a subdivision body to it")]
#[when("I run Reform")]
fn when_reform_subd_to_mesh(world: &mut BddWorld) {
    begin(world, REFORM);
    pick_at(world, "Mesh", [3.5, 4.2, 0.6]);
    click_ui_widget(world, "OK");
}

/// The limit surface is near the mesh at places that are over all of it.
#[then("a subdivision body that approximates the mesh is created")]
fn then_reformed_subd_created(world: &mut BddWorld) {
    let body = triangles_of(world, &made(world));
    let scan = curved_panel();
    let gaps = scan
        .iter()
        .step_by(7)
        .map(|triangle| distance_to(&body, triangle[0]));
    let worst = gaps.fold(0.0, f64::max);
    assert!(worst < 0.1, "the body is {worst} cm from the mesh");
}

/// Three triangles have the side from (5, 0, 0) to (5, 10, 0).
#[given("a non-manifold mesh")]
fn given_non_manifold_mesh_for_reform(world: &mut BddWorld) {
    let mut triangles = grid([0.0; 2], [10.0; 2], 2, |_, _| 0.0, |_, _| true);
    triangles.push([[5.0, 0.0, 0.0], [5.0, 5.0, 0.0], [5.0, 2.5, 4.0]]);
    add_mesh(world, MESH, &triangles);
}

#[then("I am told to repair the mesh")]
fn then_told_to_repair_mesh(world: &mut BddWorld) {
    expect::text_shown(world, &["repair"]);
}

/// Four corners of the mesh, in the order around a face.
fn quad_corners() -> [Point3; 4] {
    let on_mesh = |x: f64, y: f64| [x, y, x * (10.0 - x) * y * (10.0 - y) / 625.0];
    [
        on_mesh(3.0, 3.0),
        on_mesh(6.0, 3.0),
        on_mesh(6.0, 6.0),
        on_mesh(3.0, 6.0),
    ]
}

fn draw_quad(world: &mut BddWorld) {
    begin(world, FREEFORM_FACE);
    for at in quad_corners() {
        pick_at(world, "Corners", at);
    }
    accept(world);
}

#[when("I draw new cage faces over it with Retopo")]
#[when("I click four points on it")]
fn when_draw_retopo_faces(world: &mut BddWorld) {
    draw_quad(world);
}

#[then("the new faces snap to the reference surface and form a clean subdivision body")]
#[then("one quad face lying on the mesh is created")]
fn then_quad_on_mesh_created(world: &mut BddWorld) {
    let cage = cage_of(world, &made(world));
    assert_eq!(
        (cage.faces.len(), cage.vertices.len()),
        (1, 4),
        "faces and vertices"
    );
    let scan = curved_panel();
    let gaps = cage.vertices.iter().map(|at| distance_to(&scan, *at));
    let worst = gaps.fold(0.0, f64::max);
    assert!(worst < ON_CM, "the face is {worst} cm from the mesh");
}

fn add_profile(world: &mut BddWorld) {
    let line = [0.0, 2.0, 4.0, 6.0].map(|z| [4.0, 0.0, z]);
    create_cv_curve(world, "ProfileCurve", &line);
}

fn revolve_profile(world: &mut BddWorld, segments: &str) {
    begin(world, REVOLVE);
    pick_edge_near(world, "Curve", [4.0, 0.0, 3.0]);
    set_open_choice(world, "Axis", "Z");
    fill_field(world, "Sweep Start", "0 deg");
    fill_field(world, "Sweep End", "360 deg");
    fill_field(world, "Radial Segments", segments);
    accept(world);
}

#[given("a profile curve beside the Z axis")]
fn given_profile_beside_z(world: &mut BddWorld) {
    add_profile(world);
}

#[when("I revolve it about Z into a subdivision body with 8 segments")]
fn when_revolve_z_8_segments(world: &mut BddWorld) {
    revolve_profile(world, "8");
}

/// Each segment starts at its own angle around Z.
#[then("a subdivision body of revolution with 8 cage segments is created")]
fn then_revolve_8_segments_created(world: &mut BddWorld) {
    let cage = cage_of(world, &made(world));
    let angle = |at: &Point3| at[1].atan2(at[0]).to_degrees().rem_euclid(360.0).round() as i64;
    let angles: std::collections::BTreeSet<i64> = cage.vertices.iter().map(angle).collect();
    assert_eq!(angles.len(), 8, "angles of the cage vertices: {angles:?}");
}

#[given("a profile revolved 360 degrees")]
fn given_profile_revolved_360(world: &mut BddWorld) {
    add_profile(world);
    revolve_profile(world, "8");
}

/// The body is open at its two ends only, thus a seam gives a border edge that goes along Z.
#[then("the result has no seam border")]
fn then_result_no_seam_border(world: &mut BddWorld) {
    let cage = cage_of(world, &made(world));
    let borders = cage.borders().into_iter();
    let is_upright = |edge: &[usize; 2]| {
        let [a, b] = edge.map(|end| cage.vertices[end]);
        (a[2] - b[2]).abs() > ON_CM
    };
    let seam: Vec<_> = borders.filter(is_upright).collect();
    assert!(seam.is_empty(), "border edges along the axis: {seam:?}");
}

/// Sum of the squares of the edge lengths: an even distribution makes it smaller.
fn unevenness(cage: &Cage) -> f64 {
    let row = middle_row(cage);
    row.windows(2)
        .map(|pair| distance(pair[0], pair[1]).powi(2))
        .sum()
}

#[given("a subdivision body with an uneven CV distribution")]
fn given_subd_uneven_cvs(world: &mut BddWorld) {
    add_wavy_sheet(world);
}

#[given("a creased edge inside the brushed region")]
fn given_creased_edge_in_brush(world: &mut BddWorld) {
    add_wavy_sheet(world);
    crease_near(world, BODY, [CV_STEP / 2.0, 0.0, 0.0], 1.0);
    let row = middle_row(&cage_of(world, BODY));
    remember(world, "creased-cvs", &row[2..4].concat());
}

#[when(regex = r"^I smooth(?: the selected region)?$")]
fn when_smooth_subd(world: &mut BddWorld) {
    let row = middle_row(&cage_of(world, BODY));
    begin(world, SMOOTH);
    for at in &row[1..4] {
        pick_at(world, "Vertices", *at);
    }
    accept(world);
}

#[then("CV spacing becomes more even and zig-zags are reduced")]
fn then_cv_spacing_more_even(world: &mut BddWorld) {
    // Two edges of the row rise 5 mm, and two of them rise 10 mm.
    let before = 4.0 * CV_STEP.powi(2) + 2.0 * 0.25 + 2.0;
    let after = unevenness(&made_cage(world));
    assert!(
        after < before - ON_CM,
        "expected less than {before} cm², got {after}"
    );
}

#[then("the creased CVs have not moved")]
fn then_creased_cvs_not_moved(world: &mut BddWorld) {
    let cage = made_cage(world);
    let kept = recall(world, "creased-cvs");
    assert_eq!(kept.len(), 6, "the two CVs of the edge");
    for at in kept.chunks(3).map(|at| [at[0], at[1], at[2]]) {
        assert!(
            cage.has_vertex_at(at),
            "expected the creased CV at {at:?} cm"
        );
    }
}

/// The profile stands on the start of the rail, at `x` cm.
fn add_sweep_profile(world: &mut BddWorld, x: f64) {
    let line = [0.0, 1.0, 2.0, 3.0].map(|z| [x, 0.0, z]);
    create_cv_curve(world, "ProfileCurve", &line);
}

#[given("a profile curve and a rail curve")]
fn given_profile_and_rail(world: &mut BddWorld) {
    add_sweep_profile(world, 0.0);
    let rail = [
        [0.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [8.0, 3.0, 0.0],
        [12.0, 3.0, 0.0],
    ];
    create_cv_curve(world, "RailCurve", &rail);
}

fn sweep_along(world: &mut BddWorld, on_profile: Point3, on_rail: Point3) {
    begin(world, SWEEP);
    pick_edge_near(world, "Profile", on_profile);
    pick_edge_near(world, "Rail", on_rail);
    accept(world);
}

#[when("I sweep the profile along the rail")]
fn when_sweep_profile_along_rail(world: &mut BddWorld) {
    sweep_along(world, [0.0, 0.0, 1.5], [6.0, 1.5, 0.0]);
}

/// The body has the two ends of the profile at the start and at the end of the rail.
#[then("a subdivision body following the rail with the profile's cross-section is created")]
fn then_swept_subd_created(world: &mut BddWorld) {
    let limit = triangles_of(world, &made(world));
    for at in [
        [0.0; 3],
        [0.0, 0.0, 3.0],
        [12.0, 3.0, 0.0],
        [12.0, 3.0, 3.0],
    ] {
        let gap = distance_to(&limit, at);
        assert!(gap < 1e-2, "the body is {gap} cm from {at:?}");
    }
}

/// A circle with a radius of 5 cm that goes through the profile.
#[given("a closed rail")]
fn given_closed_rail(world: &mut BddWorld) {
    add_sweep_profile(world, 5.0);
    create_keypoint_circle(world, "RailCurve", "5 cm");
}

#[when("I sweep a profile along it")]
fn when_sweep_closed_rail(world: &mut BddWorld) {
    sweep_along(world, [5.0, 0.0, 1.5], [-5.0, 0.0, 0.0]);
}

/// A half sheet whose side is near the plane X = 0.
fn add_half_sheet(world: &mut BddWorld, gap: f64) {
    add_sheet(world, BODY, 4);
    let all: Vec<usize> = (0..cage_of(world, BODY).vertices.len()).collect();
    move_vertices(world, BODY, &all, [5.0 + gap, 0.0, 0.0]);
}

#[given("a half subdivision body with layer symmetry on")]
fn given_half_subd_symmetry_on(world: &mut BddWorld) {
    add_half_sheet(world, 0.0);
    // The row beside the seam is higher, thus the two halves meet at an angle.
    let cage = cage_of(world, BODY);
    let seam: Vec<usize> = (0..cage.vertices.len())
        .filter(|index| cage.vertices[*index][0].abs() < ON_CM)
        .collect();
    move_vertices(world, BODY, &seam, [0.0, 0.0, 1.0]);
    set_live_symmetry(world, true);
}

#[given("seam CVs within 0.5 mm of the symmetry plane and tolerance 1")]
fn given_seam_cvs_within_0_5mm(world: &mut BddWorld) {
    add_half_sheet(world, 0.05);
    begin(world, SYMMETRY_ALIGN);
    fill_field(world, "Tolerance", "1 mm");
}

#[when("I apply symmetry align")]
fn when_apply_symmetry_align(world: &mut BddWorld) {
    begin(world, SYMMETRY_ALIGN);
    align_seam(world);
}

#[when("I align")]
fn when_symmetry_align(world: &mut BddWorld) {
    align_seam(world);
}

fn align_seam(world: &mut BddWorld) {
    pick_edge_near(world, "Edges", [0.0, 0.0, 1.0]);
    accept(world);
}

/// The CV rows of the half sheet, from the seam.
fn rows_from_seam(world: &BddWorld) -> Vec<Vec<Point3>> {
    let mut vertices = cage_of(world, BODY).vertices;
    vertices.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    vertices.chunks(5).map(<[Point3]>::to_vec).collect()
}

#[then("they lie on the plane")]
fn then_seam_on_plane(world: &mut BddWorld) {
    let seam = rows_from_seam(world).swap_remove(0);
    assert!(
        seam.iter().all(|at| at[0].abs() < 1e-6),
        "seam CVs: {seam:?}"
    );
}

/// The mirrored half is tangent when the first cage edges are square to the plane X = 0.
#[then("the limit surface is tangent continuous across the symmetry plane")]
fn then_symmetry_aligned(world: &mut BddWorld) {
    then_seam_on_plane(world);
    let rows = rows_from_seam(world);
    for (seam, inner) in rows[0].iter().zip(&rows[1]) {
        let along = minus(*inner, *seam);
        let is_square = along[1].abs() < ON_CM && along[2].abs() < ON_CM;
        assert!(
            is_square,
            "expected an edge along X, got {seam:?} to {inner:?}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_straight_row_is_more_even_than_a_wavy_one() {
        let row = |height: f64| Cage {
            vertices: [-2.0, -1.0, 0.0, 1.0, 2.0]
                .map(|step: f64| [step * CV_STEP, 0.0, height * step.abs()])
                .to_vec(),
            faces: Vec::new(),
            creases: Vec::new(),
        };
        assert!(unevenness(&row(0.0)) < unevenness(&row(0.4)));
    }
}
