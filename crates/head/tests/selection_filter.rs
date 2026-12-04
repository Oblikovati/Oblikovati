// SPDX-License-Identifier: GPL-2.0-only
#[path = "selection_filter_surfacing.rs"]
mod surfacing_dialogs;
#[path = "selection_filter_surfacing_picks.rs"]
mod surfacing_picks;
#[path = "selection_filter_surfacing_m49_a1.rs"]
mod surfacing_m49_a1;
#[path = "selection_filter_surfacing_viewport.rs"]
mod surfacing_viewport;

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{GuiSelectionKind, GuiSelectionMode};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_session::files::FileWorkspace;

#[derive(Clone)]
struct TestWake;
impl DispatchWakeup for TestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn owner_filter_changes_are_visible_ordered_and_refuse_invalid_requests() {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        TestWake,
        DesktopDispatchOptions::default(),
    );
    assert!(
        owner
            .set_selection_enabled_from_gui(GuiSelectionKind::Face, false)
            .is_err()
    );
    owner.create_part_document().unwrap();
    assert!(
        owner
            .set_selection_enabled_from_gui(GuiSelectionKind::Face, false)
            .unwrap()
    );
    let state = owner.gui_command_state().unwrap();
    assert_eq!(state.selection_mode, GuiSelectionMode::Custom);
    let document = state.document.unwrap();
    assert!(
        !owner
            .click_model_from_gui(document, [[0., 0., 1.], [0., 0., -1.]])
            .unwrap()
    );
    let filter = state.selection_filter.unwrap();
    assert_eq!(filter.entries.len(), 12);
    assert!(
        !filter
            .entries
            .iter()
            .find(|entry| entry.kind == GuiSelectionKind::Face)
            .unwrap()
            .enabled
    );
    assert!(owner.move_selection_kind_from_gui(7, 0).unwrap());
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .selection_filter
            .unwrap()
            .entries[0]
            .kind,
        GuiSelectionKind::Face
    );
    assert!(owner.move_selection_kind_from_gui(0, 12).is_err());
    assert!(
        owner
            .set_selection_mode_from_gui(GuiSelectionMode::All)
            .unwrap()
    );
    assert!(
        owner
            .gui_command_state()
            .unwrap()
            .selection_filter
            .unwrap()
            .entries
            .iter()
            .all(|entry| entry.enabled)
    );
}

#[derive(Default)]
struct FilterActionWindow {
    delivered: bool,
}
impl oblikovati_head::HeadWindow for FilterActionWindow {
    fn gui_frame(
        &mut self,
        _: Option<&oblikovati_viewport::ViewportEvent>,
        _: &oblikovati_gui::GuiCommandState,
    ) -> Result<oblikovati_head::HeadGuiUpdate, String> {
        let actions = if std::mem::replace(&mut self.delivered, true) {
            Vec::new()
        } else {
            vec![oblikovati_gui::GuiShellAction::SetSelectionEnabled {
                kind: GuiSelectionKind::Face,
                enabled: false,
            }]
        };
        Ok(oblikovati_head::HeadGuiUpdate {
            actions,
            ..Default::default()
        })
    }
    fn submit_scene(&mut self, _: oblikovati_head::HeadSceneUpdate) -> Result<(), String> {
        Ok(())
    }
    fn events(&mut self, _: usize) -> Result<Vec<oblikovati_viewport::ViewportEvent>, String> {
        Ok(Vec::new())
    }
    fn present(&mut self) -> Result<oblikovati_head::HeadPresentation, String> {
        Ok(oblikovati_head::HeadPresentation::Completed)
    }
    fn wait(&mut self, _: Option<std::time::Duration>) -> Result<bool, String> {
        Ok(false)
    }
    fn finish(&mut self) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn gui_filter_action_reaches_the_document_owner() {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        TestWake,
        DesktopDispatchOptions::default(),
    );
    owner.create_part_document().unwrap();
    let mut window = FilterActionWindow::default();
    oblikovati_head::run_window_with_owner(
        &mut window,
        oblikovati_head::HeadOptions { frames: Some(1) },
        &mut owner,
    )
    .unwrap();
    let state = owner.gui_command_state().unwrap();
    assert_eq!(state.selection_mode, GuiSelectionMode::Custom);
    assert!(
        !state
            .selection_filter
            .unwrap()
            .entries
            .iter()
            .find(|entry| entry.kind == GuiSelectionKind::Face)
            .unwrap()
            .enabled
    );
}

#[test]
fn advanced_surfacing_p0_pick_filters_and_construction_planes_flow_through_owner() {
    use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacePickFilter};
    use oblikovati_session::selection::{SelectionKind, SurfacePickFilter};

    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        TestWake,
        DesktopDispatchOptions::default(),
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetPickFilter(
                GuiSurfacePickFilter::Cv
            ))
            .is_err()
    );

    owner.create_part_document().unwrap();
    // G1: Advanced Surfaces workspace is enabled by default on Part documents, and toggleable.
    assert!(
        owner
            .gui_command_state()
            .unwrap()
            .advanced_surfacing
            .workspace_enabled
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(
                false
            ))
            .unwrap()
    );
    assert!(
        !owner
            .gui_command_state()
            .unwrap()
            .advanced_surfacing
            .workspace_enabled
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(
                true
            ))
            .unwrap()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetPickFilter(
                GuiSurfacePickFilter::Cv
            ))
            .unwrap()
    );
    assert_eq!(owner.surface_pick_filter(), &SurfacePickFilter::Cv);
    assert!(
        owner
            .surface_pick_filter()
            .accepts(SelectionKind::ControlVertex)
    );
    assert!(!owner.surface_pick_filter().accepts(SelectionKind::Hull));

    assert!(
        owner
            .advanced_surfacing_action_from_gui(
                GuiAdvancedSurfacingAction::CreateConstructionPlane(
                    oblikovati_gui::GuiConstructionPlaneMode::World
                )
            )
            .unwrap()
    );
    let state = owner.gui_command_state().unwrap();
    assert!(state.advanced_surfacing.workspace_enabled);
    assert_eq!(
        state.advanced_surfacing.pick_filter,
        GuiSurfacePickFilter::Cv
    );
    assert_eq!(
        state
            .advanced_surfacing
            .active_construction_plane
            .as_deref(),
        Some("cplane#1")
    );

    // Promote active construction plane to a persisted WorkPlane feature on the active part document.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(
                GuiAdvancedSurfacingAction::PromoteConstructionPlane
            )
            .unwrap()
    );
    let doc_id = owner.documents().workspace().active_document().unwrap();
    let features = owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features();
    assert!(features.iter().any(|f| f.name() == "cplane#1"));

    // All remaining construction plane modes (View, Slice, ThreePoint, Geom) are reachable.
    for (idx, mode) in [
        oblikovati_gui::GuiConstructionPlaneMode::View,
        oblikovati_gui::GuiConstructionPlaneMode::Slice,
        oblikovati_gui::GuiConstructionPlaneMode::ThreePoint,
        oblikovati_gui::GuiConstructionPlaneMode::Geom,
    ]
    .into_iter()
    .enumerate()
    {
        assert!(
            owner
                .advanced_surfacing_action_from_gui(
                    GuiAdvancedSurfacingAction::CreateConstructionPlane(mode)
                )
                .unwrap()
        );
        let expected_name = format!("cplane#{}", idx + 2);
        assert_eq!(
            owner
                .gui_command_state()
                .unwrap()
                .advanced_surfacing
                .active_construction_plane
                .as_deref(),
            Some(expected_name.as_str())
        );
    }

    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleConstructionPlane)
            .unwrap()
    );
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .advanced_surfacing
            .active_construction_plane,
        None
    );
    // Promoting when no construction plane is active fails cleanly.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(
                GuiAdvancedSurfacingAction::PromoteConstructionPlane
            )
            .is_err()
    );

    // Live CV & Hull display toggles update both DesktopOwner and GuiAdvancedSurfacingState.
    assert_eq!(owner.surfacing_overlay_flags(), (false, false));
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleCvDisplay)
            .unwrap()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleHullDisplay)
            .unwrap()
    );
    assert_eq!(owner.surfacing_overlay_flags(), (true, true));
    let state = owner.gui_command_state().unwrap();
    assert!(state.advanced_surfacing.show_cvs);
    assert!(state.advanced_surfacing.show_hulls);
    assert_eq!(state.advanced_surfacing.layer_count, 1);

    // Full Symmetry panel controls: toggle, plane preset, suspend display, create symmetric geometry.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateSymmetricGeometry)
            .is_err()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSymmetry)
            .unwrap()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSymmetryPlane(
                oblikovati_gui::GuiSymmetryPlanePreset::Yz
            ))
            .unwrap()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(
                GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay
            )
            .unwrap()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateSymmetricGeometry)
            .unwrap()
    );
    let state = owner.gui_command_state().unwrap();
    assert!(state.advanced_surfacing.symmetry_active);
    assert!(state.advanced_surfacing.symmetry_display_suspended);
    assert_eq!(
        state.advanced_surfacing.symmetry_plane_name.as_deref(),
        Some("YZ plane")
    );
    assert_eq!(state.advanced_surfacing.symmetric_geometry_count, 1);

    // CenterPivot updates active pivot origin.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CenterPivot)
            .unwrap()
    );
    assert_eq!(owner.surfacing_pivot().origin, [0.0; 3]);

    // Primary surfacing tools stage real active tool state (not silent no-ops).
    for (action, expected_tool) in [
        (
            GuiAdvancedSurfacingAction::CreateSkin,
            oblikovati_gui::GuiSurfacingToolKind::Skin,
        ),
        (
            GuiAdvancedSurfacingAction::CreateRail,
            oblikovati_gui::GuiSurfacingToolKind::Rail,
        ),
        (
            GuiAdvancedSurfacingAction::CreateSquare,
            oblikovati_gui::GuiSurfacingToolKind::Square,
        ),
        (
            GuiAdvancedSurfacingAction::CreateSurfaceRevolve,
            oblikovati_gui::GuiSurfacingToolKind::SurfaceRevolve,
        ),
        (
            GuiAdvancedSurfacingAction::CreateSurfacePrimitive,
            oblikovati_gui::GuiSurfacingToolKind::SurfacePrimitive,
        ),
    ] {
        assert!(owner.advanced_surfacing_action_from_gui(action).unwrap());
        assert_eq!(owner.active_surfacing_tool(), Some(expected_tool));
        assert_eq!(
            owner
                .gui_command_state()
                .unwrap()
                .advanced_surfacing
                .active_surfacing_tool,
            Some(expected_tool)
        );
    }
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CancelSurfacingTool)
            .unwrap()
    );
    assert_eq!(owner.active_surfacing_tool(), None);

    // Typed GuiDiagnosticShaderMode maps 1:1 to live ViewportDiagnosticShader and GUI state.
    assert_eq!(owner.diagnostic_shader(), None);
    for (gui_mode, expected) in [
        (
            oblikovati_gui::GuiDiagnosticShaderMode::Zebra,
            oblikovati_model::surfacing::diagnostics::DiagnosticShaderMode::Zebra,
        ),
        (
            oblikovati_gui::GuiDiagnosticShaderMode::GaussianCurvature,
            oblikovati_model::surfacing::diagnostics::DiagnosticShaderMode::GaussianCurvature,
        ),
        (
            oblikovati_gui::GuiDiagnosticShaderMode::DraftAngle,
            oblikovati_model::surfacing::diagnostics::DiagnosticShaderMode::DraftAngle,
        ),
        (
            oblikovati_gui::GuiDiagnosticShaderMode::ClayAo,
            oblikovati_model::surfacing::diagnostics::DiagnosticShaderMode::ClayAo,
        ),
    ] {
        assert!(
            owner
                .advanced_surfacing_action_from_gui(
                    GuiAdvancedSurfacingAction::SetDiagnosticShader(Some(gui_mode))
                )
                .unwrap()
        );
        assert_eq!(owner.diagnostic_shader().map(|s| s.mode), Some(expected));
        assert_eq!(
            owner
                .gui_command_state()
                .unwrap()
                .advanced_surfacing
                .active_diagnostic_shader,
            Some(gui_mode)
        );
    }
    assert!(
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetDiagnosticShader(
                None
            ))
            .unwrap()
    );
    assert_eq!(owner.diagnostic_shader(), None);
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .advanced_surfacing
            .active_diagnostic_shader,
        None
    );
}
