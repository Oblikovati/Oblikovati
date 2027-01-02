// SPDX-License-Identifier: GPL-2.0-only
use super::super::{
    SketchConstraintSlice, SketchToolKind, SketchToolSlice, tool_session::SketchInteractiveTool,
};
use super::*;
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelValue, ToolLaunchMode, ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::RecipeIdAllocator;

/// A 6 mm by 11 mm rectangle with the lines 10 to 13, a circle 20 of 6 mm, and a free line 30.
fn sources_sketch() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let id = SketchEntityId;
    let points = [
        [0.0, 0.0],
        [0.6, 0.0],
        [0.6, 1.1],
        [0.0, 1.1],
        [-2.0, 0.0],
        [2.0, 0.0],
        [3.0, 1.0],
    ];
    for (point, at) in (1..).zip(points) {
        sketch.add_defining_point(id(point), at).unwrap();
    }
    for n in 0..4 {
        let ends = [id(n + 1), id((n + 1) % 4 + 1)];
        sketch.add_line(id(10 + n), ends).unwrap();
    }
    sketch.add_circle(id(20), id(5), 0.6).unwrap();
    sketch.add_line(id(30), [id(6), id(7)]).unwrap();
    sketch
}

fn sheet() -> ParameterSheet {
    ParameterSheet::new(Default::default())
}

fn offset_tool() -> SketchInteractiveTool {
    SketchInteractiveTool::new(SketchToolKind::Offset, ToolLaunchMode::Create)
}

fn curve(id: &str) -> ToolPick {
    let (id, role) = (id.to_owned(), "curve".to_owned());
    ToolPick::Entity { id, role }
}

/// What the document does with the finished tool: the new entities and the dimensions.
fn commit(
    tool: &SketchInteractiveTool,
    sketch: &mut Sketch2D,
) -> Result<(Vec<u64>, Vec<AddDimensionArgs>), DomainError> {
    let mut ids = RecipeIdAllocator::restore(Some(100), &[]).unwrap();
    let slice = SketchToolSlice::new(SketchToolKind::Offset);
    slice.edit_sketch(&tool.commit_values(), sketch, &sheet(), &mut ids, None)
}

fn check(tool: &SketchInteractiveTool, pick: &ToolPick) -> SketchPickCheck {
    let slice = SketchToolSlice::new(SketchToolKind::Offset);
    slice.check_pick(&tool.commit_values(), pick, &sources_sketch(), &sheet())
}

#[test]
fn one_click_takes_the_loop_and_the_next_one_places_it() {
    let (mut sketch, mut tool) = (sources_sketch(), offset_tool());
    assert_eq!(tool.prompt(), "Select sketch curve or loop to offset");
    tool.on_viewport_pick(curve("11@0.6 cm,0.5 cm"));
    assert_eq!(
        tool.prompt(),
        "Select the offset position, or enter the distance"
    );
    let placed = tool.on_viewport_pick(ToolPick::Point2D([0.8, 0.5]));
    assert!(
        matches!(placed, ToolStepOutcome::Committed { .. }),
        "{placed:?}"
    );
    let (made, sizes) = commit(&tool, &mut sketch).unwrap();
    assert_eq!((made.len(), sizes.len()), (4, 1));
    let measured = SketchConstraintSlice::measured_size(&sketch, &sizes[0]).unwrap();
    assert!((measured.value - 0.2).abs() < 1e-9, "{measured:?}");
}

#[test]
fn a_typed_distance_goes_inside_when_the_pointer_is_on_the_source() {
    let (mut sketch, mut tool) = (sources_sketch(), offset_tool());
    tool.on_viewport_pick(curve("20@-1.4 cm,0 cm"));
    tool.on_panel_edit("primary", PanelValue::Expression("2 mm".into()));
    let on_source = curve("20@-1.4 cm,0 cm");
    assert_eq!(check(&tool, &on_source), SketchPickCheck::Fits);
    tool.on_viewport_pick(on_source);
    let (made, sizes) = commit(&tool, &mut sketch).unwrap();
    let circle = sketch.circle(SketchEntityId(made[0])).unwrap();
    assert!((circle.radius - 0.4).abs() < 1e-12);
    assert_eq!(sizes[0].expression, "2 mm");
    assert_eq!(sizes[0].entities, Some(vec![20, made[0]]));
    let measured = SketchConstraintSlice::measured_size(&sketch, &sizes[0]).unwrap();
    assert!((measured.value - 0.2).abs() < 1e-12);
}

#[test]
fn distances_without_a_result_are_red_and_keep_the_step() {
    for typed in ["0", "-2", "6 mm", "7 mm"] {
        let mut tool = offset_tool();
        tool.on_viewport_pick(curve("20@-1.4 cm,0 cm"));
        tool.on_panel_edit("primary", PanelValue::Expression(typed.into()));
        let checked = check(&tool, &ToolPick::Point2D([-1.6, 0.0]));
        let (field, reason) = (Some("primary"), None);
        assert_eq!(
            checked,
            SketchPickCheck::Refused { field, reason },
            "{typed}"
        );
    }
}

#[test]
fn single_curves_wait_for_continue_and_must_be_connected() {
    let (mut sketch, mut tool) = (sources_sketch(), offset_tool());
    tool.on_panel_edit("loop_select", PanelValue::Toggle(false));
    tool.on_panel_edit("constrain_offset", PanelValue::Toggle(false));
    tool.on_viewport_pick(curve("11@0.6 cm,0.5 cm"));
    assert!(tool.prompt().contains("Continue"), "{}", tool.prompt());
    let refused = check(&tool, &curve("30@2.5 cm,0.5 cm"));
    assert!(matches!(
        refused,
        SketchPickCheck::Refused {
            field: None,
            reason: Some(_)
        }
    ));
    assert_eq!(
        check(&tool, &curve("12@0.3 cm,1.1 cm")),
        SketchPickCheck::Fits
    );
    let continued = tool.on_enter();
    assert!(
        matches!(continued, ToolStepOutcome::Continue { .. }),
        "{continued:?}"
    );
    tool.on_viewport_pick(ToolPick::Point2D([1.0, 0.5]));
    let (made, sizes) = commit(&tool, &mut sketch).unwrap();
    assert_eq!((made.len(), sizes.len()), (1, 0));
    assert!(sketch.constraints().is_empty());
}

#[test]
fn the_field_shows_the_distance_at_the_pointer() {
    let mut tool = offset_tool();
    assert!(!tool.dimension_input_focused());
    tool.on_viewport_pick(curve("20@-1.4 cm,0 cm"));
    assert!(tool.dimension_input_focused());
    let slice = SketchToolSlice::new(SketchToolKind::Offset);
    let pick = ToolPick::Point2D([-1.0, 0.0]);
    let sizes = slice.sizes_at(&tool.commit_values(), &pick, &sources_sketch(), &sheet());
    assert_eq!(sizes.unwrap(), [("primary", "4.000 mm".to_owned())]);
}

#[test]
fn undo_opens_the_source_again_and_the_command_line_finishes_with_a_distance() {
    let mut tool = offset_tool();
    tool.on_viewport_pick(curve("20@-1.4 cm,0 cm"));
    tool.on_command_token(&CommandToken::Keyword("Undo".into()));
    assert_eq!(tool.prompt(), "Select sketch curve or loop to offset");
    tool.on_viewport_pick(curve("20@-1.4 cm,0 cm"));
    let done = tool.on_command_token(&CommandToken::Value(1.0));
    assert!(
        matches!(done, ToolStepOutcome::Committed { .. }),
        "{done:?}"
    );
    assert!(commit(&tool, &mut sources_sketch()).is_ok());
}
