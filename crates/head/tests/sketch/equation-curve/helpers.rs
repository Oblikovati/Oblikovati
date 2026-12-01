// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for 2D Sketch `equation-curve` BDD scenarios.
use super::*;
use crate::work_sketch::HeadSketchWork;
use oblikovati_gui::{
    GuiEquationCurveField, GuiSketchEquationCurveAction, GuiSketchEquationCurveStatus,
    GuiSketchTool,
};
use oblikovati_model::sketch::{
    DistanceMeasure, LineRelation, MeasuredDimensionOperands, PlanarConstraint,
    SketchDimensionalConstraintCreation, SketchEntityId, SketchEquationCoordinateSystem,
    SketchEquationCurve2D, SketchEquationRepresentation, SketchGeometricConstraintCreation,
    SketchPointInput, SketchPrimitiveCreation,
};
use oblikovati_session::selection::SketchPickTarget;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) const EMPTY_VIEWPORT: [i32; 2] = [820, 420];

pub(super) fn open_fixture_edit_sketch1(world: &mut ApplicationWorld, rel_path: &str) {
    let source = scenario_root().join(rel_path);
    let file_name = source
        .file_name()
        .and_then(|n| n.to_str())
        .expect("fixture file name");
    let copy = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &copy).expect("copy equation-curve fixture");
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let doc = world
        .app()
        .owner
        .document_host()
        .open_path(&copy, true)
        .expect("open equation-curve fixture");
    world.pump(Vec::new());
    let sketch = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session")
        .snapshot()
        .sketches
        .sketches()
        .first()
        .expect("expected Sketch1 in fixture")
        .id();
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch)
        .expect("begin edit Sketch1");
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.text_creation_baseline = Some(world.edited_geometry());
}

pub(super) fn start_equation_curve(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .place_sketch_tool_from_gui(GuiSketchTool::EquationCurve)
        .expect("start equation curve");
    world.pump(Vec::new());
    world.text_creation_baseline = Some(world.edited_geometry());
}

pub(super) fn eq_action(world: &mut ApplicationWorld, action: GuiSketchEquationCurveAction) {
    let _ = world.app().owner.sketch_equation_curve_from_gui(action);
    world.pump(Vec::new());
    world.text_creation_baseline = Some(world.edited_geometry());
}

pub(super) fn eq_status(world: &mut ApplicationWorld) -> GuiSketchEquationCurveStatus {
    world
        .state()
        .sketch_equation_curve
        .clone()
        .expect("expected active Equation Curve panel")
}

pub(super) fn create_parametric_cartesian(
    world: &mut ApplicationWorld,
    x_expr: &str,
    y_expr: &str,
) {
    start_equation_curve(world);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Parametric),
    );
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(
            SketchEquationCoordinateSystem::Cartesian,
        ),
    );
    eq_action(world, GuiSketchEquationCurveAction::SetExprA(x_expr.into()));
    eq_action(world, GuiSketchEquationCurveAction::SetExprB(y_expr.into()));
    eq_action(world, GuiSketchEquationCurveAction::Accept);
}

pub(super) fn create_explicit_cartesian(world: &mut ApplicationWorld, y_expr: &str) {
    start_equation_curve(world);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Explicit),
    );
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(
            SketchEquationCoordinateSystem::Cartesian,
        ),
    );
    eq_action(world, GuiSketchEquationCurveAction::SetExprA(y_expr.into()));
    eq_action(world, GuiSketchEquationCurveAction::Accept);
}

pub(super) fn create_explicit_polar(world: &mut ApplicationWorld, r_expr: &str) {
    start_equation_curve(world);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Explicit),
    );
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(SketchEquationCoordinateSystem::Polar),
    );
    eq_action(world, GuiSketchEquationCurveAction::SetExprA(r_expr.into()));
    eq_action(world, GuiSketchEquationCurveAction::Accept);
}

pub(super) fn create_parametric_polar(world: &mut ApplicationWorld, r_expr: &str, a_expr: &str) {
    start_equation_curve(world);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Parametric),
    );
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(SketchEquationCoordinateSystem::Polar),
    );
    eq_action(world, GuiSketchEquationCurveAction::SetExprA(r_expr.into()));
    eq_action(world, GuiSketchEquationCurveAction::SetExprB(a_expr.into()));
    eq_action(world, GuiSketchEquationCurveAction::Accept);
}

pub(super) fn last_equation_curve(world: &mut ApplicationWorld) -> SketchEquationCurve2D {
    world
        .edited_geometry()
        .equation_curves()
        .last()
        .expect("expected at least one equation curve")
        .clone()
}

pub(super) fn equation_curve_by_ordinal(
    world: &mut ApplicationWorld,
    ordinal: u64,
) -> SketchEquationCurve2D {
    world
        .edited_geometry()
        .equation_curves()
        .iter()
        .find(|c| c.ordinal == ordinal)
        .unwrap_or_else(|| panic!("expected Equation Curve{ordinal}"))
        .clone()
}

pub(super) fn open_edit_equation_curve(world: &mut ApplicationWorld, entity: SketchEntityId) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("expected active sketch edit");
    eq_action(
        world,
        GuiSketchEquationCurveAction::EditExisting {
            sketch: edit.sketch,
            entity,
        },
    );
}

pub(super) fn sketch_pixel(world: &mut ApplicationWorld, pt: [f64; 2]) -> [i32; 2] {
    world.sketch_pixel_of(pt)
}

pub(super) fn curve_interior_pixel(
    world: &mut ApplicationWorld,
    curve: &SketchEquationCurve2D,
) -> [i32; 2] {
    let mid = curve.samples[curve.samples.len() / 2];
    sketch_pixel(world, mid)
}

pub(super) fn curve_end_pixel(
    world: &mut ApplicationWorld,
    curve: &SketchEquationCurve2D,
) -> [i32; 2] {
    let end = *curve.samples.last().expect("end sample");
    sketch_pixel(world, end)
}

pub(super) fn syn_hover(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers,
    })]);
}

pub(super) fn syn_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
}

pub(super) fn syn_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
    world.text_creation_baseline = Some(world.edited_geometry());
}

pub(super) fn syn_escape(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.text_creation_baseline = Some(world.edited_geometry());
}

pub(super) fn syn_f8(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.text_creation_baseline = Some(world.edited_geometry());
}

pub(super) fn add_constrained_rectangle(world: &mut ApplicationWorld, with_dimension: bool) {
    let edit = world.app().owner.active_sketch_edit().expect("sketch edit");
    let corners = [[-4.0, -3.0], [-1.0, -3.0], [-1.0, -1.0], [-4.0, -1.0]];
    let mut cmds = world.app().owner.document_commands(edit.document);
    for idx in 0..4 {
        let _ = cmds.create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Line {
                endpoints: [
                    SketchPointInput::New(corners[idx]),
                    SketchPointInput::New(corners[(idx + 1) % 4]),
                ],
                construction: false,
                centerline: false,
            },
        );
    }
    let lines = world.edited_geometry().lines().to_vec();
    if lines.len() >= 4 {
        let n = lines.len();
        let _ = world
            .app()
            .owner
            .document_commands(edit.document)
            .create_sketch_geometric_constraint(
                edit.sketch,
                &SketchGeometricConstraintCreation::Relation(PlanarConstraint::Lines {
                    lines: [lines[n - 4].id, lines[n - 2].id],
                    relation: LineRelation::Parallel,
                }),
            );
    }
    if with_dimension {
        let g = world.edited_geometry();
        // Use the top horizontal edge (index 2: [-1,-1]..[-4,-1]) with text well above corners.
        let line = &g.lines()[g.lines().len() - 2];
        let pa = g.point(line.endpoints[0]).expect("p0").position;
        let pb = g.point(line.endpoints[1]).expect("p1").position;
        let text = [(pa[0] + pb[0]) * 0.5, pa[1].max(pb[1]) + 0.8];
        let _ = world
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
                    expression: "30 mm".into(),
                    reference: false,
                    text_point: Some(text),
                },
            );
    }
    world.pump(Vec::new());
    world.text_creation_baseline = Some(world.edited_geometry());
}

pub(super) fn sole_selected_target(world: &mut ApplicationWorld) -> Option<SketchPickTarget> {
    let edit = world.app().owner.active_sketch_edit()?;
    let picks = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .ok()?
        .selected_sketch_picks(edit.sketch);
    if picks.len() == 1 {
        Some(picks[0].target())
    } else {
        None
    }
}

pub(super) fn browser_has_equation_curve(world: &mut ApplicationWorld, ordinal: u64) -> bool {
    world
        .state()
        .browser
        .as_ref()
        .is_some_and(|b| b.equation_curves.iter().any(|c| c.ordinal == ordinal))
}

pub(super) fn focus_field(world: &mut ApplicationWorld, field: GuiEquationCurveField) {
    eq_action(world, GuiSketchEquationCurveAction::FocusField(field));
}
