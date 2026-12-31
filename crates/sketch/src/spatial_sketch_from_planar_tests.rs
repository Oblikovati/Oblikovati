// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::sketch::Sketch2D;

const TOP: f64 = -0.9617;

fn target(normal: [f64; 3]) -> SpatialProjectFacePlane {
    SpatialProjectFacePlane {
        face_index: 1,
        origin: [3.0, -4.0, TOP],
        x_axis: [1.0, 0.0, 0.0],
        y_axis: [0.0, 1.0, 0.0],
        normal,
    }
}

fn id(number: u64) -> SketchEntityId {
    SketchEntityId(number)
}

/// The points 1 to 4, and then the curves that `add` makes.
fn document(add: impl FnOnce(&mut Sketch2D)) -> (DocumentSketches, DocumentSketchId) {
    let mut flat = Sketch2D::default();
    let places = [[0.5, 0.62], [1.5, 0.62], [0.5, 1.62], [2.0, 3.0]];
    for (number, place) in (1..).zip(places) {
        flat.add_point(id(number), place).expect("a point");
    }
    add(&mut flat);
    let mut sketches = DocumentSketches::default();
    let source = DocumentSketchId(1);
    sketches
        .add(source, "Sketch3", SketchPlane::xy(), flat)
        .expect("the document");
    (sketches, source)
}

fn project(
    (sketches, source): &mut (DocumentSketches, DocumentSketchId),
    targets: &[SpatialProjectFacePlane],
) -> Result<DocumentSketchId, SketchError> {
    let mut ids = RecipeIdAllocator::restore(Some(100), &[]).expect("ids");
    sketches.project_onto_planes((*source, SketchPlane::xy()), targets, &mut ids)
}

fn circles(flat: &mut Sketch2D) {
    flat.add_circle(id(10), id(1), 0.4).expect("a circle");
    flat.add_circle(id(11), id(1), 0.2).expect("a circle");
}

#[test]
fn circles_go_onto_a_parallel_face_with_one_link() {
    for side in [1.0, -1.0] {
        let mut document = document(circles);
        let made = project(&mut document, &[target([0.0, 0.0, side])]).expect("projected");
        let sketch = document.0.spatial(made).expect("the 3D sketch");
        assert_eq!(sketch.name(), Some("3D Sketch1"));
        let found: Vec<_> = sketch
            .circles()
            .iter()
            .map(|it| (it.center, it.radius))
            .collect();
        let center = [0.5, 0.62, TOP];
        assert_eq!(found, [(center, 0.4), (center, 0.2)]);
        let [link] = sketch.projected_from_2d() else {
            panic!("expected one link, got {:?}", sketch.projected_from_2d());
        };
        assert_eq!(link.display_name(), "Project from Sketch3");
        assert_eq!(link.circle_ids.len(), 2);
    }
}

#[test]
fn lines_and_points_go_onto_a_tilted_face_along_the_sketch_normal() {
    let mut document = document(|flat| {
        flat.add_line(id(10), [id(1), id(2)]).expect("a line");
    });
    let made = project(&mut document, &[target([1.0, 0.0, 1.0])]).expect("projected");
    let sketch = document.0.spatial(made).expect("the 3D sketch");
    // On the face, z = TOP - (x - 3), and a line along Z changes only z.
    for point in sketch.points() {
        let [x, _, z] = point.position;
        assert!((z - (TOP + 3.0 - x)).abs() < 1e-12, "{:?}", point.position);
    }
    let link = &sketch.projected_from_2d()[0];
    assert_eq!((link.line_ids.len(), link.point_ids.len()), (1, 4));
}

#[test]
fn an_arc_keeps_its_ends_and_its_direction() {
    let mut document = document(|flat| {
        flat.add_arc(id(10), id(1), [id(2), id(3)], true)
            .expect("an arc");
    });
    let made = project(&mut document, &[target([0.0, 0.0, -1.0])]).expect("projected");
    let sketch = document.0.spatial(made).expect("the 3D sketch");
    let arc = &sketch.arcs()[0];
    assert_eq!(arc.normal, [0.0, 0.0, 1.0]);
    assert!((arc.sweep_radians - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    assert_eq!(sketch.projected_from_2d()[0].arc_ids, [arc.id]);
}

#[test]
fn each_target_has_its_own_curves_and_link() {
    let mut document = document(circles);
    let low = target([0.0, 0.0, 1.0]);
    let high = SpatialProjectFacePlane {
        origin: [0.0, 0.0, 2.0],
        ..low
    };
    let made = project(&mut document, &[low, high]).expect("projected");
    let sketch = document.0.spatial(made).expect("the 3D sketch");
    let links = sketch.projected_from_2d().iter();
    let heights: Vec<_> = links
        .flat_map(|link| &link.circle_ids)
        .filter_map(|id| Some(sketch.circle(*id)?.center[2]))
        .collect();
    assert_eq!(heights, [TOP, TOP, 2.0, 2.0]);
}

#[test]
fn a_projection_that_cannot_be_exact_is_refused() {
    let edge_on = target([0.0, 1.0, 0.0]);
    let tilted = target([1.0, 0.0, 1.0]);
    let refused = |add: fn(&mut Sketch2D), targets: &[SpatialProjectFacePlane]| {
        let mut document = document(add);
        let refused = project(&mut document, targets).expect_err("refused");
        assert!(document.0.spatial_sketches().is_empty());
        refused.to_string()
    };
    assert!(refused(circles, &[tilted]).contains("parallel to the sketch"));
    assert!(refused(|_| (), &[edge_on]).contains("edge-on"));
    assert!(refused(circles, &[]).contains("got 0"));
}

#[test]
fn break_link_removes_the_link_and_keeps_the_curves() {
    let mut document = document(circles);
    let made = project(&mut document, &[target([0.0, 0.0, 1.0])]).expect("projected");
    let sketches = &mut document.0;
    let open = sketches.spatial(made).expect("the 3D sketch").clone();
    let link = open.projected_from_2d()[0].id.0;
    sketches
        .replace_spatial(open.with_editing(true))
        .expect("open");
    sketches.break_spatial_link(link).expect("the link");
    let sketch = sketches.spatial(made).expect("the 3D sketch");
    assert_eq!(
        (sketch.circles().len(), sketch.projected_from_2d().len()),
        (2, 0)
    );
    assert!(sketches.break_spatial_link(link).is_err(), "no link");
}

#[test]
fn the_mark_of_the_sketch_origin_stays_behind() {
    let mut document = document(circles);
    let (sketches, source) = &mut document;
    let marked = sketches.set_origin_point_projection(*source, id(4));
    marked.expect("the projected origin");
    let made = project(&mut document, &[target([0.0, 0.0, 1.0])]).expect("projected");
    let sketch = document.0.spatial(made).expect("the 3D sketch");
    assert_eq!(sketch.points().len(), 2, "only the free points 2 and 3");
}
