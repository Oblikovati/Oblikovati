// SPDX-License-Identifier: GPL-2.0-only
//! Live Studio Workspace host (layers, scene, stages, PDM, bridges, locators, construction aids)
//! and real PartDocument surfacing transaction helpers on `DesktopOwner` (#4260, #4261).

use oblikovati_model::feature::FeatureId;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::{
    SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingOperation,
};
use oblikovati_model::surfacing::SymmetryLayerState;
use oblikovati_model::surfacing::construction::ConstructionAidRegistry;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::locators::LocatorRegistry;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::studio::{
    DisplayLayerManager, LayerWorkspaceState, PdmVaultSession, StageWorkspaceState,
    StudioBridgeSession, StudioSceneState, StudioShellState,
};

/// Unified live Studio workspace subsystems owned by `DesktopOwner`.
#[derive(Clone, Debug, Default)]
pub(in crate::owner) struct StudioWorkspaceHost {
    pub layer_workspace: LayerWorkspaceState,
    pub scene: StudioSceneState,
    pub stages: StageWorkspaceState,
    pub pdm: PdmVaultSession,
    pub bridges: StudioBridgeSession,
    pub locators: LocatorRegistry,
}

fn patch_to_surfacing_def(patch: NurbsSurfacePatch) -> Result<SurfacingFeatureDefinition, String> {
    let u_spans = patch
        .u_knots
        .len()
        .saturating_sub(2 * patch.u_degree + 1)
        .max(1);
    let v_spans = patch
        .v_knots
        .len()
        .saturating_sub(2 * patch.v_degree + 1)
        .max(1);
    let u_degree = patch.u_degree;
    let v_degree = patch.v_degree;
    SurfacingFeatureDefinition::new(SurfacingOperation::RebuildSurface {
        base_surface: patch,
        u_degree,
        v_degree,
        u_spans,
        v_spans,
        non_rational: false,
        max_deviation: None,
    })
}

impl_desktop_owner! {
    /// Mutable access to the active Studio shell state (layers, bookmarks, material, lighting).
    pub fn studio_shell_mut(&mut self) -> &mut StudioShellState {
        &mut self.surfacing_studio.studio_shell
    }

    /// Mutable access to the active symmetry modeling state on this desktop owner.
    pub fn surfacing_symmetry_mut(&mut self) -> &mut SymmetryLayerState {
        &mut self.surfacing_studio.symmetry
    }

    /// Inspect the live Studio layer workspace (folders, selection, undo-assign, color/visibility state).
    pub fn surfacing_layer_workspace(&self) -> &LayerWorkspaceState {
        &self.surfacing_studio.workspace.layer_workspace
    }

    /// Mutable access to the live Studio layer workspace and its backing `DisplayLayerManager`.
    pub fn surfacing_layers_and_workspace_mut(
        &mut self,
    ) -> (&mut DisplayLayerManager, &mut LayerWorkspaceState) {
        (
            &mut self.surfacing_studio.studio_shell.layers,
            &mut self.surfacing_studio.workspace.layer_workspace,
        )
    }

    /// Inspect the live Studio scene workspace (surfaces, curves, groups, clipboard, checkpoints, refs).
    pub fn surfacing_scene(&self) -> &StudioSceneState {
        &self.surfacing_studio.workspace.scene
    }

    /// Mutable access to the live Studio scene workspace.
    pub fn surfacing_scene_mut(&mut self) -> &mut StudioSceneState {
        &mut self.surfacing_studio.workspace.scene
    }

    /// Mutable access to the live Studio scene workspace and display layer manager together.
    pub fn surfacing_scene_and_layers_mut(
        &mut self,
    ) -> (&mut StudioSceneState, &mut DisplayLayerManager) {
        (
            &mut self.surfacing_studio.workspace.scene,
            &mut self.surfacing_studio.studio_shell.layers,
        )
    }

    /// Inspect the live multi-stage file/stage-set workspace.
    pub fn surfacing_stages(&self) -> &StageWorkspaceState {
        &self.surfacing_studio.workspace.stages
    }

    /// Mutable access to the live multi-stage file/stage-set workspace.
    pub fn surfacing_stages_mut(&mut self) -> &mut StageWorkspaceState {
        &mut self.surfacing_studio.workspace.stages
    }

    /// Inspect the live PDM vault session state.
    pub fn surfacing_pdm(&self) -> &PdmVaultSession {
        &self.surfacing_studio.workspace.pdm
    }

    /// Mutable access to the live PDM vault session state.
    pub fn surfacing_pdm_mut(&mut self) -> &mut PdmVaultSession {
        &mut self.surfacing_studio.workspace.pdm
    }

    /// Inspect the live external bridge, print, shared-view, and image-viewer session state.
    pub fn surfacing_bridges(&self) -> &StudioBridgeSession {
        &self.surfacing_studio.workspace.bridges
    }

    /// Mutable access to the live external bridge, print, shared-view, and image-viewer session state.
    pub fn surfacing_bridges_mut(&mut self) -> &mut StudioBridgeSession {
        &mut self.surfacing_studio.workspace.bridges
    }

    /// Inspect the live surfacing locator registry.
    pub fn surfacing_locators(&self) -> &LocatorRegistry {
        &self.surfacing_studio.workspace.locators
    }

    /// Mutable access to the live surfacing locator registry.
    pub fn surfacing_locators_mut(&mut self) -> &mut LocatorRegistry {
        &mut self.surfacing_studio.workspace.locators
    }

    /// Inspect the live construction-aid registry owned by this desktop owner.
    pub fn construction_aids(&self) -> &ConstructionAidRegistry {
        &self.construction_aids
    }

    /// Commit a NURBS surface patch as a real `Surfacing` feature in the active part document.
    pub fn commit_surfacing_patch(
        &mut self,
        label: &str,
        name: &str,
        patch: NurbsSurfacePatch,
    ) -> Result<FeatureId, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "commit surfacing patch: no active document".to_string())?;
        let def = patch_to_surfacing_def(patch)?;
        let feat_name = name.to_string();
        let id = self
            .files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run(label, |snapshot, ids| {
                snapshot
                    .create_surfacing_feature(&feat_name, def, ids)
                    .map_err(|e| oblikovati_api::Error(e.to_string()))
            })
            .map_err(|e| e.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(id)
    }

    /// Commit a batch of named NURBS surface patches in a single undoable part transaction.
    pub fn commit_surfacing_patch_batch(
        &mut self,
        label: &str,
        items: Vec<(String, NurbsSurfacePatch)>,
    ) -> Result<Vec<FeatureId>, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "commit surfacing batch: no active document".to_string())?;
        let mut defs = Vec::with_capacity(items.len());
        for (name, patch) in items {
            defs.push((name, patch_to_surfacing_def(patch)?));
        }
        let ids = self
            .files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run(label, |snapshot, ids| {
                let mut created = Vec::with_capacity(defs.len());
                for (name, def) in defs {
                    let id = snapshot
                        .create_surfacing_feature(&name, def, ids)
                        .map_err(|e| oblikovati_api::Error(e.to_string()))?;
                    created.push(id);
                }
                Ok::<_, oblikovati_api::Error>(created)
            })
            .map_err(|e| e.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(ids)
    }

    /// Replace an existing surfacing feature's patch in a single undoable transaction.
    pub fn replace_surfacing_patch(
        &mut self,
        label: &str,
        id: FeatureId,
        patch: NurbsSurfacePatch,
    ) -> Result<(), String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "replace surfacing patch: no active document".to_string())?;
        let def = patch_to_surfacing_def(patch)?;
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run(label, |snapshot, _| {
                snapshot
                    .edit_surfacing_feature(id, def)
                    .map_err(|e| oblikovati_api::Error(e.to_string()))
            })
            .map_err(|e| e.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }

    /// Suppress or unsuppress a feature in the active part document within an undoable transaction.
    pub fn set_surfacing_feature_suppressed(
        &mut self,
        label: &str,
        id: FeatureId,
        suppressed: bool,
    ) -> Result<(), String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "suppress surfacing feature: no active document".to_string())?;
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run(label, |snapshot, _| {
                snapshot
                    .work_geometry
                    .set_suppressed(id, suppressed)
                    .map_err(|e| oblikovati_api::Error(e.to_string()))
            })
            .map_err(|e| e.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }

    /// Commit a 3D NURBS curve as a real `Surfacing` feature in the active part document.
    pub fn commit_surfacing_curve(
        &mut self,
        label: &str,
        name: &str,
        curve: NurbsCurve3D,
    ) -> Result<FeatureId, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "commit surfacing curve: no active document".to_string())?;
        let def = SurfacingFeatureDefinition::new(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::CvCurve,
            curve,
        })?;
        let feat_name = name.to_string();
        let id = self
            .files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run(label, |snapshot, ids| {
                snapshot
                    .create_surfacing_feature(&feat_name, def, ids)
                    .map_err(|e| oblikovati_api::Error(e.to_string()))
            })
            .map_err(|e| e.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(id)
    }

    /// Find an active (unsuppressed) surfacing feature by name and build its live `NurbsSurfacePatch`.
    pub fn surfacing_patch_by_name(&self, name: &str) -> Option<(FeatureId, NurbsSurfacePatch)> {
        let doc = self.files.workspace().active_document()?;
        let session = self.files.workspace().session(doc).ok()?;
        for feat in session.snapshot().work_geometry.features().iter().rev() {
            if feat.suppressed() || feat.name() != name {
                continue;
            }
            if let PartFeatureDefinition::Surfacing(def) = feat.definition()
                && let Ok(patch) = def.operation().build_patch()
            {
                return Some((feat.id(), patch));
            }
        }
        None
    }
}
