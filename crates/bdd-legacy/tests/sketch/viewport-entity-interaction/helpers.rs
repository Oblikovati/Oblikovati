// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for `features/sketch/viewport-entity-interaction`.
use super::super::super::{ApplicationWorld, diagnostics};
use oblikovati_model::sketch::{
    DistanceMeasure, LineRelation, MeasuredDimensionOperands, PlanarConstraint, Sketch2D,
    SketchConstraintId, SketchDimensionalConstraintCreation, SketchEntityId,
};
use oblikovati_session::selection::{SketchPick, SketchPickTarget};
use oblikovati_viewport::{ViewportNavigation, ViewportPhysicalKey};
use std::cell::RefCell;

pub(super) const EMPTY_SPACE: [i32; 2] = [1100, 650];

#[derive(Default)]
pub(super) struct VeiMemory {
    pub last_click: Option<[i32; 2]>,
    pub former_glyph_pixel: Option<[i32; 2]>,
    pub hidden_relation: Option<SketchConstraintId>,
    pub source_ellipse: Option<SketchEntityId>,
    pub offset_ellipse: Option<SketchEntityId>,
    pub crossing_line: Option<SketchEntityId>,
    pub circle_center: Option<SketchEntityId>,
}

thread_local! {
    pub(super) static VEI_MEM: RefCell<VeiMemory> = RefCell::new(VeiMemory::default());
}

pub(super) fn reset_mem() {
    VEI_MEM.with(|slot| *slot.borrow_mut() = VeiMemory::default());
}

pub(super) fn click(world: &mut ApplicationWorld, position: [i32; 2]) {
    VEI_MEM.with(|slot| slot.borrow_mut().last_click = Some(position));
    super::native_click(world, position);
}

pub(super) fn right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    #[cfg(target_os = "linux")]
    super::super::super::x11_input::right_click(position);
    #[cfg(not(target_os = "linux"))]
    world.right_click(position);
    world.pump(Vec::new());
}

pub(super) fn hover(world: &mut ApplicationWorld, position: [i32; 2]) {
    #[cfg(target_os = "linux")]
    super::super::super::x11_input::move_pointer(position);
    #[cfg(not(target_os = "linux"))]
    world.hover(position);
    world.pump(Vec::new());
}

pub(super) fn double_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.double_click(position);
    world.pump(Vec::new());
}

pub(super) fn press_escape(world: &mut ApplicationWorld) {
    #[cfg(target_os = "linux")]
    super::super::super::x11_input::press_escape();
    #[cfg(not(target_os = "linux"))]
    world.escape();
    world.pump(Vec::new());
}

pub(super) fn press_key(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    world.key(key, false);
    world.pump(Vec::new());
}

pub(super) fn fit_view(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.35 });
    world.pump(Vec::new());
}

pub(super) fn open_fixture(world: &mut ApplicationWorld, rel: &str, writable: bool) {
    reset_mem();
    let source = super::super::super::scenario_root().join(rel);
    if writable {
        let name = source
            .file_name()
            .expect("fixture file name")
            .to_string_lossy()
            .into_owned();
        let copy = world.scratch_folder().join(name);
        std::fs::copy(&source, &copy)
            .unwrap_or_else(|err| panic!("copy fixture {source:?}: {err}"));
        world.open_fixture(&copy);
    } else {
        world.open_fixture(&source);
    }
    world.pump(Vec::new());
}

pub(super) fn edit_sketch1(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_none() {
        let center = world
            .frame
            .runs
            .iter()
            .find(|run| run.text.starts_with("[DOF") || run.text == "Sketch1")
            .expect("expected Sketch1 browser row")
            .center();
        double_click(world, diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
    }
    assert!(world.state().sketch_at_ready);
    fit_view(world);
    world.remember_sketch_baseline();
    world.record_initial_sketch();
}

pub(super) fn open_and_edit_sketch1(world: &mut ApplicationWorld, rel: &str, writable: bool) {
    open_fixture(world, rel, writable);
    edit_sketch1(world);
}

pub(super) fn selected_picks(world: &mut ApplicationWorld) -> Vec<SketchPick> {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .selected_sketch_picks(edit.sketch)
}

pub(super) fn assert_entity_selected(world: &mut ApplicationWorld, id: SketchEntityId) {
    assert!(
        world
            .state()
            .sketch_selection
            .entities
            .iter()
            .any(|(_, entity)| *entity == id),
        "expected entity {id:?} selected, got {:?}",
        world.state().sketch_selection.entities
    );
}

pub(super) fn assert_entity_unselected(world: &mut ApplicationWorld, id: SketchEntityId) {
    assert!(
        !world
            .state()
            .sketch_selection
            .entities
            .iter()
            .any(|(_, entity)| *entity == id),
        "expected entity {id:?} unselected, got {:?}",
        world.state().sketch_selection.entities
    );
}

pub(super) fn assert_constraint_selected(world: &mut ApplicationWorld, id: SketchConstraintId) {
    let picks = selected_picks(world);
    assert!(
        picks
            .iter()
            .any(|p| p.target() == SketchPickTarget::GeometricConstraint(id)),
        "expected constraint {id:?} selected, got {picks:?}"
    );
}

pub(super) fn assert_dimension_selected(world: &mut ApplicationWorld) {
    assert!(
        !world.state().selected_sketch_dimensions.is_empty(),
        "expected a selected sketch dimension"
    );
}

pub(super) fn assert_no_dimension_selected(world: &mut ApplicationWorld) {
    assert!(
        world.state().selected_sketch_dimensions.is_empty(),
        "expected no selected sketch dimension, got {:?}",
        world.state().selected_sketch_dimensions
    );
}

pub(super) fn open_select_other_at(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    right_click(world, pixel);
    let center = world.run("Select Other").center();
    click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

pub(super) fn select_other_items(world: &ApplicationWorld) -> Vec<(String, [i32; 2])> {
    let row = world.run("Select Other");
    let mut items: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            run.minimum[0] > row.maximum[0]
                && (run.minimum[1] - row.minimum[1]).abs() < 220.
                && matches!(
                    run.text.as_str(),
                    "Dimension"
                        | "Point"
                        | "Constraint"
                        | "Line"
                        | "Arc"
                        | "Circle"
                        | "Ellipse"
                        | "Curve"
                        | "Spline"
                )
        })
        .map(|run| (run.text.clone(), run.minimum[1], run.center()))
        .collect();
    items.sort_by(|a, b| a.1.total_cmp(&b.1));
    items
        .into_iter()
        .map(|(text, _, center)| (text, diagnostics::pointer_pixels(center)))
        .collect()
}

pub(super) fn create_rect_in_session(world: &mut ApplicationWorld, a: [f64; 2], b: [f64; 2]) {
    for _ in 0..3 {
        let btn = diagnostics::pointer_pixels(world.run("Rectangle").center());
        click(world, btn);
        if world.state().sketch_tool_keyboard {
            break;
        }
    }
    let pa = world.sketch_pixel_of(a);
    let pb = world.sketch_pixel_of(b);
    click(world, pa);
    click(world, pb);
    press_escape(world);
    fit_view(world);
    world.text_creation_baseline = Some(world.edited_geometry());
    world.record_initial_sketch();
}

pub(super) fn ensure_rect_parallels(world: &mut ApplicationWorld) {
    use oblikovati_model::sketch::SketchGeometricConstraintCreation;
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let [top, bottom, left, right] = rect_edges(&world.edited_geometry());
    for pair in [[top, bottom], [left, right]] {
        let already = world.edited_geometry().constraints().iter().any(|c| {
            matches!(
                c.relation,
                PlanarConstraint::Lines {
                    lines,
                    relation: LineRelation::Parallel,
                } if lines.contains(&pair[0]) && lines.contains(&pair[1])
            )
        });
        if !already {
            let _ = world
                .app()
                .owner
                .document_commands(edit.document)
                .create_sketch_geometric_constraint(
                    edit.sketch,
                    &SketchGeometricConstraintCreation::Relation(PlanarConstraint::Lines {
                        lines: pair,
                        relation: LineRelation::Parallel,
                    }),
                );
        }
    }
    world.pump(Vec::new());
    world.text_creation_baseline = Some(world.edited_geometry());
    world.record_initial_sketch();
}

/// `[top, bottom, left, right]` of the newest 4-edge rectangle in the sketch.
pub(super) fn rect_edges(geometry: &Sketch2D) -> [SketchEntityId; 4] {
    let mut horiz = Vec::new();
    let mut vert = Vec::new();
    for line in geometry.lines() {
        let a = geometry.point(line.endpoints[0]).unwrap().position;
        let b = geometry.point(line.endpoints[1]).unwrap().position;
        if (a[1] - b[1]).abs() < (a[0] - b[0]).abs() {
            horiz.push((line.id, a[1].midpoint(b[1])));
        } else {
            vert.push((line.id, a[0].midpoint(b[0])));
        }
    }
    // Use the last 2 horizontal and last 2 vertical lines (the newest rectangle).
    let h_slice = &horiz[horiz.len().saturating_sub(2)..];
    let v_slice = &vert[vert.len().saturating_sub(2)..];
    let (top, bottom) = if h_slice[0].1 >= h_slice[1].1 {
        (h_slice[0].0, h_slice[1].0)
    } else {
        (h_slice[1].0, h_slice[0].0)
    };
    let (left, right) = if v_slice[0].1 <= v_slice[1].1 {
        (v_slice[0].0, v_slice[1].0)
    } else {
        (v_slice[1].0, v_slice[0].0)
    };
    [top, bottom, left, right]
}

pub(super) fn line_mid_pixel(world: &mut ApplicationWorld, line_id: SketchEntityId) -> [i32; 2] {
    let g = world.edited_geometry();
    let line = g.line(line_id).unwrap();
    let a = g.point(line.endpoints[0]).unwrap().position;
    let b = g.point(line.endpoints[1]).unwrap().position;
    world.sketch_pixel_of([a[0].midpoint(b[0]), a[1].midpoint(b[1])])
}

pub(super) fn parallel_id_for(
    world: &mut ApplicationWorld,
    edge: SketchEntityId,
) -> SketchConstraintId {
    world
        .edited_geometry()
        .constraints()
        .iter()
        .find_map(|c| match c.relation {
            PlanarConstraint::Lines {
                lines,
                relation: LineRelation::Parallel,
            } if lines.contains(&edge) => Some(c.id),
            _ => None,
        })
        .expect("expected Parallel constraint on edge")
}

pub(super) fn glyph_pixel_for(
    world: &mut ApplicationWorld,
    constraint: SketchConstraintId,
    near_entity: Option<SketchEntityId>,
) -> [i32; 2] {
    let marks: Vec<_> = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .filter(|m| m.constraint == constraint)
        .collect();
    assert!(
        !marks.is_empty(),
        "expected visible glyph for {constraint:?}"
    );
    let chosen = if let Some(entity) = near_entity {
        let g = world.edited_geometry();
        let target = entity_center(&g, entity);
        marks
            .iter()
            .min_by(|a, b| {
                let da = (a.at[0] - target[0]).hypot(a.at[1] - target[1]);
                let db = (b.at[0] - target[0]).hypot(b.at[1] - target[1]);
                da.total_cmp(&db)
            })
            .unwrap()
    } else {
        &marks[0]
    };
    let px = world.sketch_pixel_of(chosen.at);
    [px[0] + 14, px[1] + 14]
}

fn entity_center(g: &Sketch2D, entity: SketchEntityId) -> [f64; 2] {
    if let Ok(line) = g.line(entity) {
        let a = g.point(line.endpoints[0]).unwrap().position;
        let b = g.point(line.endpoints[1]).unwrap().position;
        [a[0].midpoint(b[0]), a[1].midpoint(b[1])]
    } else if let Ok(pt) = g.point(entity) {
        pt.position
    } else {
        [0., 0.]
    }
}

pub(super) fn add_top_edge_dimension(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let g = world.edited_geometry();
    let [top, _, _, _] = rect_edges(&g);
    let line = g.line(top).unwrap();
    let p0 = g.point(line.endpoints[0]).unwrap().position;
    let p1 = g.point(line.endpoints[1]).unwrap().position;
    let mid = [p0[0].midpoint(p1[0]), p0[1].midpoint(p1[1])];
    world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_dimension(
            edit.sketch,
            &oblikovati_model::history::SketchDimensionCreation {
                operands: SketchDimensionalConstraintCreation::Measured(
                    MeasuredDimensionOperands::Distance {
                        points: line.endpoints,
                        measure: DistanceMeasure::Aligned,
                    },
                ),
                expression: "50 mm".into(),
                reference: false,
                text_point: Some([mid[0], mid[1] + 0.8]),
            },
        )
        .unwrap();
    world.pump(Vec::new());
    fit_view(world);
    world.record_initial_sketch();
}

pub(super) fn assert_glyphs_red(
    world: &mut ApplicationWorld,
    constraint: SketchConstraintId,
    expected_count: usize,
) {
    let marks: Vec<_> = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .filter(|m| m.constraint == constraint)
        .collect();
    assert!(
        marks.len() >= expected_count,
        "expected at least {expected_count} marks for {constraint:?}, got {}",
        marks.len()
    );
    assert!(
        marks.iter().all(|m| m.selected),
        "expected selected (red) glyphs for {constraint:?}"
    );
}

pub(super) fn assert_sketch_unchanged(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world
        .observed_sketch
        .as_ref()
        .expect("recorded sketch")
        .geometry;
    assert_eq!(current.lines().len(), before.lines().len());
    assert_eq!(current.circles().len(), before.circles().len());
    assert_eq!(current.arcs().len(), before.arcs().len());
    assert_eq!(current.ellipses().len(), before.ellipses().len());
}
