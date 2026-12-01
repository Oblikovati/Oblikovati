// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::SketchPlacementTool;
use oblikovati_martensite::planar_curve::MartensiteSketchConstruction;
use oblikovati_model::sketch::CircumcircleOptions;

fn state_for(tool: SketchPlacementTool) -> SketchPlacementState {
    SketchPlacementState::new(7, DocumentSketchId(3), 11, SketchPlane::xy(), tool).unwrap()
}

#[test]
fn three_point_tools_emit_intermediate_stage_preview_on_pointer_move() {
    let construction = MartensiteSketchConstruction;
    let options = CircumcircleOptions {
        maximum_point_residual: 1e-4,
    };
    let tools = [
        SketchPlacementTool::ThreePointArc { options },
        SketchPlacementTool::CenterPointArc,
        SketchPlacementTool::ThreePointCircle { options },
        SketchPlacementTool::ThreePointRectangle,
        SketchPlacementTool::ThreePointCenterRectangle,
        SketchPlacementTool::SlotCenterToCenter,
        SketchPlacementTool::SlotOverall,
        SketchPlacementTool::SlotCenterPoint,
        SketchPlacementTool::Ellipse,
        SketchPlacementTool::CenterPointArcSlot { width: 2. },
        SketchPlacementTool::ThreePointArcSlot { width: 2., options },
    ];
    for tool in tools {
        let mut state = state_for(tool);
        state.cursor(Some([0., 0.]), false, &construction).unwrap();
        assert!(
            state.stage_preview.is_none(),
            "{tool:?}: no preview before first click"
        );
        state.cursor(Some([0., 0.]), true, &construction).unwrap();
        assert!(
            state.stage_preview.is_none(),
            "{tool:?}: no preview on click before moving"
        );
        state.cursor(Some([10., 0.]), false, &construction).unwrap();
        assert!(
            state.preview.is_none(),
            "{tool:?}: finishing preview stays empty at intermediate stage"
        );
        let stage = state
            .stage_preview
            .as_ref()
            .unwrap_or_else(|| panic!("{tool:?}: expected stage 1 preview on move"));
        assert!(
            !stage.members.is_empty(),
            "{tool:?}: stage 1 preview must have drawable geometry"
        );
        state.cursor(Some([10., 0.]), true, &construction).unwrap();
        state.cursor(Some([5., 4.]), false, &construction).unwrap();
        assert!(
            state.stage_preview.is_none(),
            "{tool:?}: stage preview clears at finishing stage"
        );
        assert!(
            state.preview.is_some(),
            "{tool:?}: finishing stage populates full preview"
        );
    }
}

#[test]
fn four_point_arc_slots_emit_line_then_arc_stage_previews() {
    let construction = MartensiteSketchConstruction;
    let options = CircumcircleOptions {
        maximum_point_residual: 1e-4,
    };
    for tool in [
        SketchPlacementTool::SlotArc { options },
        SketchPlacementTool::SlotCenterPointArc,
    ] {
        let mut state = state_for(tool);
        state.cursor(Some([0., 0.]), true, &construction).unwrap();
        state.cursor(Some([10., 0.]), false, &construction).unwrap();
        assert!(
            state.stage_preview.is_some(),
            "{tool:?}: expected stage 1 line preview"
        );
        assert!(state.preview.is_none());

        state.cursor(Some([10., 0.]), true, &construction).unwrap();
        state.cursor(Some([5., 5.]), false, &construction).unwrap();
        let stage2 = state
            .stage_preview
            .as_ref()
            .unwrap_or_else(|| panic!("{tool:?}: expected stage 2 arc preview"));
        assert!(
            !stage2.members.is_empty(),
            "{tool:?}: stage 2 arc preview must have drawable geometry"
        );
        assert!(state.preview.is_none());

        state.cursor(Some([5., 5.]), true, &construction).unwrap();
        state.cursor(Some([5., 7.]), false, &construction).unwrap();
        assert!(state.stage_preview.is_none());
        assert!(state.preview.is_some());
    }
}

#[test]
fn typed_stage_length_steers_intermediate_preview_and_restart_clears_it() {
    let construction = MartensiteSketchConstruction;
    let mut state = state_for(SketchPlacementTool::ThreePointRectangle);
    state.cursor(Some([0., 0.]), true, &construction).unwrap();
    state.cursor(Some([4., 0.]), false, &construction).unwrap();
    for ch in "12".chars() {
        state.event(ViewportEvent::Input(ViewportInput::Text(ch)));
    }
    state.evaluate_line_values(&|_, text| text.parse::<f64>().ok());
    state.refresh_stage_preview(&construction);
    let stage = state.stage_preview.as_ref().unwrap();
    let end = stage.points[1];
    assert!(
        (end[0] - 12.).abs() < 1e-9 && end[1].abs() < 1e-9,
        "{end:?}"
    );

    state.abandon_press();
    assert!(state.stage_preview.is_none());
    state.cursor(Some([4., 0.]), false, &construction).unwrap();
    assert!(state.stage_preview.is_some());
    state.restart(12);
    assert!(state.stage_preview.is_none());
}
