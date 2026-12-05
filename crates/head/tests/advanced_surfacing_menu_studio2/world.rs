// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World backed directly by `DesktopOwner` and real
//! `oblikovati_model::surfacing::studio` state for M49 Wave 11-D Studio Menu
//! (Part 2) BDD scenarios (Refs #4260, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use cucumber::given;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_session::files::FileWorkspace;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default)]
pub(super) struct MenuStudio2Wake;

impl DispatchWakeup for MenuStudio2Wake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type MenuStudioOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    MenuStudio2Wake,
>;

#[derive(cucumber::World)]
pub(super) struct MenuStudio2World {
    pub owner: MenuStudioOwner,
    pub _files: MemoryDocumentFiles,
    pub surfaces: BTreeMap<String, NurbsSurfacePatch>,
    pub curves: BTreeMap<String, NurbsCurve3D>,
    pub picked_surfaces: Vec<String>,
    pub picked_objects: BTreeSet<String>,
}

impl std::fmt::Debug for MenuStudio2World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ws = self.owner.studio_workspace();
        f.debug_struct("MenuStudio2World")
            .field("surfaces", &self.surfaces.len())
            .field("curves", &self.curves.len())
            .field("active_environment", &ws.visualization.active_environment)
            .field(
                "active_workspace_layout",
                &ws.windows.active_workspace_layout,
            )
            .finish()
    }
}

impl Default for MenuStudio2World {
    fn default() -> Self {
        let (owner, files) = new_part_owner();
        Self {
            owner,
            _files: files,
            surfaces: BTreeMap::new(),
            curves: BTreeMap::new(),
            picked_surfaces: Vec::new(),
            picked_objects: BTreeSet::new(),
        }
    }
}

pub(super) fn new_part_owner() -> (MenuStudioOwner, MemoryDocumentFiles) {
    let observations = DesktopObservations::default();
    let files = MemoryDocumentFiles::default();
    let workspace = FileWorkspace::new(observations.clone(), files.clone());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        MenuStudio2Wake,
        DesktopDispatchOptions::default(),
    );
    owner
        .create_part_document()
        .expect("create active part document");
    (owner, files)
}

pub(super) fn default_bicubic_patch(z_crown: f64) -> NurbsSurfacePatch {
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let mut row = Vec::with_capacity(4);
        for iv in 0..4 {
            let x = (iu as f64) * 5.0;
            let y = (iv as f64) * 5.0;
            let z = if (1..=2).contains(&iu) && (1..=2).contains(&iv) {
                z_crown
            } else {
                0.0
            };
            row.push([x, y, z]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("valid bicubic patch")
}

pub(super) fn default_curve(y_offset: f64, z_offset: f64) -> NurbsCurve3D {
    NurbsCurve3D::interpolate_edit_points(
        3,
        &[
            [0.0, y_offset, z_offset],
            [5.0, y_offset + 0.5, z_offset + 0.3],
            [10.0, y_offset + 0.5, z_offset + 0.3],
            [15.0, y_offset, z_offset],
        ],
    )
    .expect("valid cubic NURBS curve")
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_class_a_workspace(world: &mut MenuStudio2World) {
    let _ = world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(true))
        .expect("enable class-A surfacing workspace");
    let state = world.owner.gui_command_state().expect("gui command state");
    assert!(state.advanced_surfacing.workspace_enabled);
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut MenuStudio2World) {
    let doc_id = world
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active part document");
    let session = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .expect("active part session");
    let _ = session.snapshot().work_geometry.features().len();
    world
        .owner
        .studio_workspace_mut()
        .windows
        .history_suspended = false;
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut MenuStudio2World) {
    assert_eq!(world.owner.active_surfacing_tool(), None);
}
