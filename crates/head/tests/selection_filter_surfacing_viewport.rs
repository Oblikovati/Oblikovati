// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for M49 Section 5h viewport surfacing display:
//! green U/V isoparm wireframes, live CV/Hull overlay consumption, span density changes,
//! and Surfacing Control Panel state/readout (#4255, #4260, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{DEFAULT_ISOPARM_DISPLAY_SPANS, GuiAdvancedSurfacingAction, GuiShellAction};
use oblikovati_head::{
    DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadGuiUpdate, HeadOptions,
    HeadPresentation, HeadSceneUpdate, HeadWindow, HeadWork, SURFACING_CV_COLOR,
    SURFACING_HULL_COLOR, SURFACING_ISOPARM_COLOR, run_window_with_owner,
};
use oblikovati_session::files::FileWorkspace;
use oblikovati_viewport::ViewportTriangle;

#[derive(Clone)]
struct ViewportTestWake;
impl DispatchWakeup for ViewportTestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

struct SceneCaptureWindow {
    batches: Vec<Vec<GuiShellAction>>,
    cursor: usize,
    last_triangles: Vec<ViewportTriangle>,
    scene_updates: usize,
}

impl SceneCaptureWindow {
    fn new(batches: Vec<Vec<GuiShellAction>>) -> Self {
        Self {
            batches,
            cursor: 0,
            last_triangles: Vec::new(),
            scene_updates: 0,
        }
    }
}

impl HeadWindow for SceneCaptureWindow {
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
        self.last_triangles = scene.scene.triangles;
        self.scene_updates += 1;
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
    ViewportTestWake,
>;

fn new_part_owner() -> TestOwner {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        ViewportTestWake,
        DesktopDispatchOptions::default(),
    );
    owner.create_part_document().unwrap();
    owner
}

fn dispatch_and_capture(
    owner: &mut TestOwner,
    actions: Vec<GuiShellAction>,
) -> Vec<ViewportTriangle> {
    let mut window = SceneCaptureWindow::new(vec![actions]);
    run_window_with_owner(&mut window, HeadOptions { frames: Some(2) }, owner).unwrap();
    assert!(
        window.scene_updates > 0,
        "expected viewport scene to rebuild and submit after surfacing overlay change"
    );
    window.last_triangles
}

fn count_color(triangles: &[ViewportTriangle], color: [f32; 4]) -> usize {
    triangles
        .iter()
        .filter(|tri| tri.color == color && tri.face_index.is_none())
        .count()
}

#[test]
fn surfacing_viewport_emits_green_isoparms_cvs_hulls_and_updates_control_panel() {
    use GuiAdvancedSurfacingAction as Act;

    let mut owner = new_part_owner();
    assert_eq!(
        owner.surfacing_isoparm_settings(),
        (true, DEFAULT_ISOPARM_DISPLAY_SPANS)
    );
    assert_eq!(owner.surfacing_overlay_flags(), (false, false));

    // Commit a live Skin surfacing feature (using demo defaults on blank part).
    let tris_default = dispatch_and_capture(
        &mut owner,
        vec![
            GuiShellAction::AdvancedSurfacing(Act::CreateSkin),
            GuiShellAction::AdvancedSurfacing(Act::SetSurfacingPickMode(false)),
            GuiShellAction::AdvancedSurfacing(Act::AcceptSurfacingTool),
        ],
    );
    let isoparm_4 = count_color(&tris_default, SURFACING_ISOPARM_COLOR);
    let cv_off = count_color(&tris_default, SURFACING_CV_COLOR);
    let hull_off = count_color(&tris_default, SURFACING_HULL_COLOR);
    assert!(
        isoparm_4 > 0,
        "committed Surfacing feature must emit green isoparm wireframe triangles by default"
    );
    assert_eq!(cv_off, 0, "CV markers should be off by default");
    assert_eq!(hull_off, 0, "Hull lines should be off by default");

    // Toggle CV display on -> CV overlay geometry appears in the built viewport scene.
    let tris_cv_on = dispatch_and_capture(
        &mut owner,
        vec![GuiShellAction::AdvancedSurfacing(Act::ToggleCvDisplay)],
    );
    assert_eq!(owner.surfacing_overlay_flags(), (true, false));
    let cv_on = count_color(&tris_cv_on, SURFACING_CV_COLOR);
    assert!(
        cv_on > cv_off,
        "ToggleCvDisplay must emit CV markers into the viewport scene (got {cv_on} vs {cv_off})"
    );

    // Toggle Hull display on -> Hull control-polygon lines appear in the built viewport scene.
    let tris_hull_on = dispatch_and_capture(
        &mut owner,
        vec![GuiShellAction::AdvancedSurfacing(Act::ToggleHullDisplay)],
    );
    assert_eq!(owner.surfacing_overlay_flags(), (true, true));
    let hull_on = count_color(&tris_hull_on, SURFACING_HULL_COLOR);
    assert!(
        hull_on > hull_off,
        "ToggleHullDisplay must emit Hull polygon lines into the viewport scene (got {hull_on} vs {hull_off})"
    );

    // Changing isoparm_display_spans updates the isoparm wireframe count.
    let tris_spans_8 = dispatch_and_capture(
        &mut owner,
        vec![GuiShellAction::AdvancedSurfacing(
            Act::SetIsoparmDisplaySpans(8),
        )],
    );
    assert_eq!(owner.surfacing_isoparm_settings(), (true, 8));
    let isoparm_8 = count_color(&tris_spans_8, SURFACING_ISOPARM_COLOR);
    assert!(
        isoparm_8 > isoparm_4,
        "increasing isoparm spans 4 -> 8 must increase isoparm wireframe triangles ({isoparm_8} vs {isoparm_4})"
    );

    // Toggling isoparms off removes green isoparm lines without removing the shaded surface.
    let tris_iso_off = dispatch_and_capture(
        &mut owner,
        vec![GuiShellAction::AdvancedSurfacing(Act::ToggleIsoparmDisplay)],
    );
    assert_eq!(owner.surfacing_isoparm_settings(), (false, 8));
    assert_eq!(count_color(&tris_iso_off, SURFACING_ISOPARM_COLOR), 0);
    assert!(
        !tris_iso_off.is_empty(),
        "shaded surface body must remain rendered when isoparms are toggled off"
    );

    // Surfacing Control Panel toggle and active surface degree/spans readout.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::ToggleSurfacingControlPanel)
            .unwrap()
    );
    let state = owner.gui_command_state().unwrap();
    assert!(state.advanced_surfacing.control_panel_open);
    let info = state
        .advanced_surfacing
        .active_surface_info
        .as_ref()
        .expect("Control Panel must report active surface degree/spans");
    assert_eq!(info.name, "Skin1");
    assert!(info.u_degree >= 1 && info.v_degree >= 1);
    assert!(info.u_spans >= 1 && info.v_spans >= 1);
    assert!(info.patch_count >= 1);
}
