// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for `features/sketch/constraint-glyph-hover` native BDD steps.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use oblikovati_model::sketch::{
    LineRelation, PlanarConstraint, SketchConstraintId, SketchEntityId,
    SketchGeometricConstraintCreation, SketchLine2D,
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) const EMPTY_SPACE: [i32; 2] = [1100, 650];

pub(super) fn button(world: &mut ApplicationWorld, position: [i32; 2], btn: ViewportButton) {
    let modifiers = ViewportModifiers::default();
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers,
    });
    world.pump(vec![ViewportEvent::Focus(true), motion]);
    for pressed in [true, false] {
        world.pump(vec![
            ViewportEvent::Focus(true),
            motion,
            ViewportEvent::Input(ViewportInput::Button {
                button: btn,
                pressed,
                position,
                modifiers,
            }),
        ]);
    }
    world.pump(Vec::new());
}

pub(super) fn click(world: &mut ApplicationWorld, pos: [i32; 2]) {
    button(world, pos, ViewportButton::Left);
}

pub(super) fn right_click(world: &mut ApplicationWorld, pos: [i32; 2]) {
    button(world, pos, ViewportButton::Right);
}

pub(super) fn edge_by(world: &mut ApplicationWorld, max: bool, axis: usize) -> SketchEntityId {
    let g = world.edited_geometry();
    let key = |l: &SketchLine2D| {
        g.point(l.endpoints[0]).unwrap().position[axis]
            .midpoint(g.point(l.endpoints[1]).unwrap().position[axis])
    };
    let cmp = |a: &&SketchLine2D, b: &&SketchLine2D| key(a).total_cmp(&key(b));
    let found = if max {
        g.lines().iter().max_by(cmp)
    } else {
        g.lines().iter().min_by(cmp)
    };
    found.expect("expected rectangle edge").id
}

pub(super) fn rect_edges(world: &mut ApplicationWorld) -> [SketchEntityId; 4] {
    [
        edge_by(world, true, 1),  // top
        edge_by(world, false, 1), // bottom
        edge_by(world, false, 0), // left
        edge_by(world, true, 0),  // right
    ]
}

pub(super) fn ensure_rectangle_parallel_constraints(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let [top, bottom, left, right] = rect_edges(world);
    let has_tb = world.edited_geometry().constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::Lines { lines, relation: LineRelation::Parallel }
                if lines.contains(&top) && lines.contains(&bottom)
        )
    });
    if !has_tb {
        let to_remove: Vec<_> = world
            .edited_geometry()
            .constraints()
            .iter()
            .filter_map(|c| match c.relation {
                PlanarConstraint::LineHorizontal { line } if line == top => Some(c.id),
                PlanarConstraint::LineVertical { line } if line == left => Some(c.id),
                _ => None,
            })
            .collect();
        let mut commands = world.app().owner.document_commands(edit.document);
        for id in to_remove {
            commands
                .delete_sketch_geometric_constraint(edit.sketch, id)
                .unwrap();
        }
        for pair in [[top, bottom], [left, right]] {
            commands
                .create_sketch_geometric_constraint(
                    edit.sketch,
                    &SketchGeometricConstraintCreation::Relation(PlanarConstraint::Lines {
                        lines: pair,
                        relation: LineRelation::Parallel,
                    }),
                )
                .unwrap();
        }
        world.key(ViewportPhysicalKey::F8, false);
        world.pump(Vec::new());
        world.pump(Vec::new());
        world.text_creation_baseline = Some(world.edited_geometry());
    }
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
        .expect("expected Parallel constraint on rectangle edge")
}

pub(super) fn top_single_edge_constraint(world: &mut ApplicationWorld) -> SketchConstraintId {
    let top = edge_by(world, true, 1);
    world
        .edited_geometry()
        .constraints()
        .iter()
        .find_map(|c| match c.relation {
            PlanarConstraint::LineHorizontal { line } | PlanarConstraint::LineVertical { line }
                if line == top =>
            {
                Some(c.id)
            }
            _ => None,
        })
        .expect("expected single-edge constraint on rectangle top edge")
}

pub(super) fn glyph_click_pixel(
    world: &mut ApplicationWorld,
    constraint: SketchConstraintId,
    near_edge: SketchEntityId,
) -> [i32; 2] {
    let mid = {
        let g = world.edited_geometry();
        let line = g.line(near_edge).unwrap();
        let a = g.point(line.endpoints[0]).unwrap().position;
        let b = g.point(line.endpoints[1]).unwrap().position;
        [a[0].midpoint(b[0]), a[1].midpoint(b[1])]
    };
    let marks = world.app().owner.sketch_constraint_marks();
    let mark = marks
        .iter()
        .filter(|m| m.constraint == constraint)
        .min_by(|a, b| {
            let da = (a.at[0] - mid[0]).hypot(a.at[1] - mid[1]);
            let db = (b.at[0] - mid[0]).hypot(b.at[1] - mid[1]);
            da.total_cmp(&db)
        })
        .expect("expected visible constraint mark")
        .clone();
    let px = world.sketch_pixel_of(mark.at);
    [px[0] + 12, px[1] + 12]
}

pub(super) fn assert_rectangle_unmoved(world: &mut ApplicationWorld) {
    let before = world
        .text_creation_baseline
        .clone()
        .expect("expected recorded rectangle baseline");
    let after = world.edited_geometry();
    assert_eq!(after.lines().len(), before.lines().len());
    for line in before.lines() {
        for pt in line.endpoints {
            let p0 = before.point(pt).unwrap().position;
            let p1 = after.point(pt).unwrap().position;
            assert!((p0[0] - p1[0]).hypot(p0[1] - p1[1]) < 1e-6);
        }
    }
}

pub(super) fn assert_glyphs_red(
    world: &mut ApplicationWorld,
    id: SketchConstraintId,
    count: usize,
) {
    let marks: Vec<_> = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .filter(|m| m.constraint == id)
        .collect();
    assert_eq!(marks.len(), count);
    assert!(
        marks.iter().all(|m| m.selected),
        "expected constraint {id:?} marks selected"
    );
    let pixels: Vec<[i32; 2]> = marks.iter().map(|m| world.sketch_pixel_of(m.at)).collect();
    let cap = super::super::super::capture_framebuffer(&mut world.app().window.native);
    let (w, h) = (cap.extent[0] as i32, cap.extent[1] as i32);
    for px in pixels {
        let has_red = (-4..=12).any(|dy| {
            (-4..=16).any(|dx| {
                let (x, y) = (px[0] + 10 + dx, px[1] + 10 + dy);
                if x < 0 || y < 0 || x >= w || y >= h {
                    return false;
                }
                let off = ((y * w + x) * 4) as usize;
                cap.rgba[off] > 170 && cap.rgba[off + 1] < 90 && cap.rgba[off + 2] < 90
            })
        });
        assert!(has_red, "expected red highlight on glyph at {px:?}");
    }
}

pub(super) fn assert_edges_blue(world: &mut ApplicationWorld, edges: &[SketchEntityId]) {
    assert!(world.app().window.native.glyph_hover.is_none());
    let state = world.state();
    for &edge in edges {
        assert!(
            state
                .sketch_selection
                .related_entities
                .iter()
                .any(|&(_, id)| id == edge),
            "expected edge {edge:?} in blue related_entities"
        );
    }
}

pub(super) fn assert_edges_unselected(world: &mut ApplicationWorld, edges: &[SketchEntityId]) {
    let state = world.state();
    for &edge in edges {
        assert!(
            !state
                .sketch_selection
                .entities
                .iter()
                .any(|&(_, id)| id == edge)
        );
        assert!(
            !state
                .sketch_selection
                .related_entities
                .iter()
                .any(|&(_, id)| id == edge)
        );
    }
}

pub(super) fn open_empty_right(world: &mut ApplicationWorld) {
    let source = scenario_root().join("fixtures/cad/empty-planar-sketch-right.opd");
    let copy = world.scratch_folder().join("empty-planar-sketch-right.opd");
    std::fs::copy(&source, &copy).unwrap();
    world.open_fixture(&copy);
    for _ in 0..3 {
        let sketch = diagnostics::pointer_pixels(world.run("Sketch1").center());
        right_click(world, sketch);
        if world.text().contains("EditSketch") {
            let item = diagnostics::pointer_pixels(world.run("Edit Sketch").center());
            click(world, item);
        }
        if world.app().owner.active_sketch_edit().is_some() {
            break;
        }
    }
    assert!(world.app().owner.active_sketch_edit().is_some());
    world.expect_ready();
}
