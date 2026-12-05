// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end tests for M49 Step 8A interactive surfacing tool sessions, parameter edits,
//! Part feature commit, Model Browser visibility, scene surface body regeneration, and Undo/Redo.

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiShellAction, GuiSurfacingToolKind};
use oblikovati_head::{
    DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadGuiUpdate, HeadOptions,
    HeadPresentation, HeadSceneUpdate, HeadWindow, HeadWork, run_window_with_owner,
};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_session::files::FileWorkspace;

#[derive(Clone)]
struct SurfacingTestWake;
impl DispatchWakeup for SurfacingTestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

struct ActionBatchWindow {
    batches: Vec<Vec<GuiShellAction>>,
    cursor: usize,
    last_scene_mesh_count: usize,
}

impl ActionBatchWindow {
    fn new(batches: Vec<Vec<GuiShellAction>>) -> Self {
        Self {
            batches,
            cursor: 0,
            last_scene_mesh_count: 0,
        }
    }
}

impl HeadWindow for ActionBatchWindow {
    fn gui_frame(
        &mut self,
        _: Option<&oblikovati_viewport::ViewportEvent>,
        _: &oblikovati_gui::GuiCommandState,
    ) -> Result<HeadGuiUpdate, String> {
        let actions = if self.cursor < self.batches.len() {
            let batch = self.batches[self.cursor].clone();
            self.cursor += 1;
            batch
        } else {
            Vec::new()
        };
        Ok(HeadGuiUpdate {
            actions,
            ..Default::default()
        })
    }

    fn submit_scene(&mut self, scene: HeadSceneUpdate) -> Result<(), String> {
        self.last_scene_mesh_count = scene.scene.triangles.len();
        Ok(())
    }

    fn events(&mut self, _: usize) -> Result<Vec<oblikovati_viewport::ViewportEvent>, String> {
        Ok(Vec::new())
    }

    fn present(&mut self) -> Result<HeadPresentation, String> {
        Ok(HeadPresentation::Completed)
    }

    fn wait(&mut self, _: Option<std::time::Duration>) -> Result<bool, String> {
        Ok(false)
    }

    fn show_command_notice(
        &mut self,
        _: oblikovati_head::DesktopCommandNotice,
    ) -> Result<(), String> {
        Ok(())
    }

    fn finish(&mut self) -> Result<(), String> {
        Ok(())
    }
}

type TestOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    SurfacingTestWake,
>;

fn new_part_owner() -> TestOwner {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        SurfacingTestWake,
        DesktopDispatchOptions::default(),
    );
    owner.create_part_document().unwrap();
    owner
}

fn surfacing_feature_names(owner: &TestOwner) -> Vec<String> {
    let doc_id = owner.documents().workspace().active_document().unwrap();
    owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .filter(|f| matches!(f.definition(), PartFeatureDefinition::Surfacing(_)))
        .map(|f| f.name().to_string())
        .collect()
}

fn dispatch_shell_actions(owner: &mut TestOwner, actions: Vec<GuiShellAction>) -> usize {
    let mut window = ActionBatchWindow::new(vec![actions]);
    run_window_with_owner(&mut window, HeadOptions { frames: Some(2) }, owner).unwrap();
    window.last_scene_mesh_count
}

#[test]
fn interactive_surfacing_tools_commit_real_features_with_browser_body_and_undo_redo() {
    use GuiAdvancedSurfacingAction as Act;
    type ToolCase<'a> = (Act, GuiSurfacingToolKind, &'a [(&'a str, f64)], &'a str);

    let cases: &[ToolCase<'_>] = &[
        (
            Act::CreateSkin,
            GuiSurfacingToolKind::Skin,
            &[("width", 6.0), ("crown", 0.5)],
            "Skin1",
        ),
        (
            Act::CreateRail,
            GuiSurfacingToolKind::Rail,
            &[("width", 5.0), ("height", 2.5)],
            "Rail1",
        ),
        (
            Act::CreateSquare,
            GuiSurfacingToolKind::Square,
            &[("width", 5.0), ("crown", 0.4)],
            "Square1",
        ),
        (
            Act::CreateSurfaceRevolve,
            GuiSurfacingToolKind::SurfaceRevolve,
            &[("radius", 3.0), ("angle_deg", 120.0)],
            "Revolve1",
        ),
        (
            Act::CreateSurfacePrimitive,
            GuiSurfacingToolKind::SurfacePrimitive,
            &[("primitive_kind", 2.0), ("radius", 2.5)],
            "SurfacePrimitive1",
        ),
        (
            Act::CreateSurfaceFillet,
            GuiSurfacingToolKind::SurfaceFillet,
            &[("radius", 1.25), ("u_samples", 7.0)],
            "SurfaceFillet1",
        ),
        (
            Act::CreateTrimSurface,
            GuiSurfacingToolKind::TrimSurface,
            &[("u_min", 0.15), ("u_max", 0.85)],
            "TrimSurface1",
        ),
        (
            Act::CreateUntrimSurface,
            GuiSurfacingToolKind::UntrimSurface,
            &[("width", 5.0)],
            "UntrimSurface1",
        ),
        (
            Act::CreateExtendSurface,
            GuiSurfacingToolKind::ExtendSurface,
            &[("distance", 3.0), ("mode", 1.0)],
            "ExtendSurface1",
        ),
        (
            Act::CreateAlignSurface,
            GuiSurfacingToolKind::AlignSurface,
            &[("gap", 0.3), ("continuity", 2.0)],
            "AlignSurface1",
        ),
        (
            Act::CreateRebuildSurface,
            GuiSurfacingToolKind::RebuildSurface,
            &[("u_spans", 3.0), ("v_spans", 3.0)],
            "RebuildSurface1",
        ),
        (
            Act::CreateFairSurface,
            GuiSurfacingToolKind::FairSurface,
            &[("smoothing_factor", 0.6), ("iterations", 8.0)],
            "FairSurface1",
        ),
        (
            Act::CreateSubdSurface,
            GuiSurfacingToolKind::SubdSurface,
            &[
                ("width", 5.0),
                ("subdiv_levels", 2.0),
                ("crease_sharpness", 0.5),
            ],
            "SubdSurface1",
        ),
    ];

    for (open_action, expected_tool, param_edits, expected_name) in cases {
        let mut owner = new_part_owner();

        // 1. Open tool via GuiShellAction::AdvancedSurfacing(...)
        dispatch_shell_actions(
            &mut owner,
            vec![GuiShellAction::AdvancedSurfacing(open_action.clone())],
        );
        assert_eq!(
            owner.active_surfacing_tool(),
            Some(*expected_tool),
            "{expected_name}: tool should be active after open"
        );

        // 2. Edit parameters interactively and verify state snapshot reflects them
        let edit_actions: Vec<GuiShellAction> = param_edits
            .iter()
            .map(|(key, value)| {
                GuiShellAction::AdvancedSurfacing(Act::SetSurfacingToolParam {
                    key: (*key).to_string(),
                    value: *value,
                })
            })
            .collect();
        dispatch_shell_actions(&mut owner, edit_actions);
        let state = owner.gui_command_state().unwrap();
        for (key, value) in *param_edits {
            assert_eq!(
                state
                    .advanced_surfacing
                    .active_tool_params
                    .get(*key)
                    .copied(),
                Some(*value),
                "{expected_name}: param '{key}' should be updated"
            );
        }

        // 3. Opt into demo defaults on this blank part and Accept -> commits PartFeatureDefinition::Surfacing
        let mesh_count = dispatch_shell_actions(
            &mut owner,
            vec![
                GuiShellAction::AdvancedSurfacing(Act::SetSurfacingPickMode(false)),
                GuiShellAction::AdvancedSurfacing(Act::AcceptSurfacingTool),
            ],
        );
        assert_eq!(
            owner.active_surfacing_tool(),
            None,
            "{expected_name}: active tool should clear after Accept"
        );
        assert!(
            mesh_count > 0,
            "{expected_name}: committed surfacing feature must regenerate a rendered surface body"
        );
        assert_eq!(
            surfacing_feature_names(&owner),
            vec![(*expected_name).to_string()],
            "{expected_name}: Part document must contain the committed Surfacing feature"
        );
        let browser = owner.gui_command_state().unwrap().browser.unwrap();
        assert!(
            browser.features.iter().any(|f| f.name == *expected_name),
            "{expected_name}: Model Browser must list the new surfacing feature"
        );

        // 4. Undo removes the committed surfacing feature; Redo restores it
        dispatch_shell_actions(&mut owner, vec![GuiShellAction::Undo]);
        assert!(
            surfacing_feature_names(&owner).is_empty(),
            "{expected_name}: Undo must remove the surfacing feature"
        );
        let browser_after_undo = owner.gui_command_state().unwrap().browser.unwrap();
        assert!(
            !browser_after_undo
                .features
                .iter()
                .any(|f| f.name == *expected_name),
            "{expected_name}: Undo must remove the feature from the Model Browser"
        );

        dispatch_shell_actions(&mut owner, vec![GuiShellAction::Redo]);
        assert_eq!(
            surfacing_feature_names(&owner),
            vec![(*expected_name).to_string()],
            "{expected_name}: Redo must restore the surfacing feature"
        );
        let browser_after_redo = owner.gui_command_state().unwrap().browser.unwrap();
        assert!(
            browser_after_redo
                .features
                .iter()
                .any(|f| f.name == *expected_name),
            "{expected_name}: Redo must restore the feature in the Model Browser"
        );
    }
}

#[test]
fn surfacing_tool_rejects_accept_without_session_and_invalid_parameters() {
    use GuiAdvancedSurfacingAction as Act;

    let mut owner = new_part_owner();

    // Accept without active tool session fails cleanly.
    let err = owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .unwrap_err();
    assert!(
        err.contains("no active surfacing tool session"),
        "got: {err}"
    );

    // Setting a parameter without active tool session fails cleanly.
    let err = owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
            key: "radius".into(),
            value: 1.0,
        })
        .unwrap_err();
    assert!(
        err.contains("no active surfacing tool session"),
        "got: {err}"
    );

    // Open SurfaceFillet, reject unknown key and non-finite value.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::CreateSurfaceFillet)
            .unwrap()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
                key: "nonexistent".into(),
                value: 1.0,
            })
            .is_err()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
                key: "radius".into(),
                value: f64::NAN,
            })
            .is_err()
    );

    // Set negative radius (in demo-defaults mode) -> Accept fails with clear error and commits nothing.
    let _ = owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingPickMode(false))
        .unwrap();
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
                key: "radius".into(),
                value: -2.0,
            })
            .unwrap()
    );
    let err = owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .unwrap_err();
    assert!(err.contains("must be > 0"), "got: {err}");
    assert_eq!(
        owner.active_surfacing_tool(),
        Some(GuiSurfacingToolKind::SurfaceFillet)
    );
    assert!(surfacing_feature_names(&owner).is_empty());
}

#[path = "selection_filter_surfacing_ext.rs"]
mod ext;
