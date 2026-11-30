// SPDX-License-Identifier: GPL-2.0-only
//! Interactive assembly component placement session: preview, repeat placement, rotation, and cancellation.

use super::owner_copy_components_place::ray_plane_point;
use super::*;
use oblikovati_api::{types::Matrix, wire::PlaceOccurrenceArgs};
use oblikovati_gui::{GuiAssemblyPlacementAction, GuiAssemblyPlacementState};
use oblikovati_model::assembly_copy::next_numbered_occurrence_name;
use std::path::Path;

#[derive(Default)]
pub(in crate::owner) struct AssemblyPlacementSession {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) assembly: Option<u64>,
    pub(in crate::owner) path: Option<String>,
    pub(in crate::owner) source: Option<u64>,
    pub(in crate::owner) name_stem: String,
    pub(in crate::owner) associative: bool,
    pub(in crate::owner) placed_count: usize,
    pub(in crate::owner) use_imates: bool,
    pub(in crate::owner) rotation_deg: [i32; 3],
}

impl AssemblyPlacementSession {
    pub(in crate::owner) fn to_gui(
        &self,
        active_document: Option<u64>,
    ) -> Option<GuiAssemblyPlacementState> {
        if !self.active || self.assembly != active_document {
            return None;
        }
        Some(GuiAssemblyPlacementState {
            assembly: self.assembly?,
            name_stem: self.name_stem.clone(),
            placed_count: self.placed_count,
            use_imates: self.use_imates,
            rotation_deg: self.rotation_deg,
        })
    }

    fn reset(&mut self) {
        self.active = false;
        self.assembly = None;
        self.path = None;
        self.source = None;
        self.name_stem.clear();
        self.associative = false;
        self.placed_count = 0;
        self.use_imates = false;
        self.rotation_deg = [0, 0, 0];
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn assembly_placement_action_from_gui(
        &mut self,
        action: GuiAssemblyPlacementAction,
    ) -> Result<bool, String> {
        match action {
            GuiAssemblyPlacementAction::Start {
                assembly,
                path,
                source,
                name_stem,
                associative,
            } => {
                if self.files.workspace().active_document() != Some(assembly) {
                    return Err(format!("assembly {assembly}: expected the active assembly"));
                }
                let session = &mut self.create_features.assembly_placement;
                session.active = true;
                session.assembly = Some(assembly);
                session.path = path;
                session.source = source;
                session.name_stem = name_stem;
                session.associative = associative;
                session.placed_count = 0;
                session.use_imates = false;
                session.rotation_deg = [0, 0, 0];
                self.refresh_assembly_placement_preview()?;
                let stem = self.create_features.assembly_placement.name_stem.clone();
                self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
                    message: format!("Click to place {stem}"),
                });
                Ok(true)
            }
            GuiAssemblyPlacementAction::Rotate90 { axis } => {
                if !self.create_features.assembly_placement.active || axis >= 3 {
                    return Ok(false);
                }
                let deg = &mut self.create_features.assembly_placement.rotation_deg[axis as usize];
                *deg = (*deg + 90) % 360;
                self.refresh_assembly_placement_preview()?;
                Ok(true)
            }
            GuiAssemblyPlacementAction::ToggleUseIMates => {
                if !self.create_features.assembly_placement.active {
                    return Ok(false);
                }
                self.create_features.assembly_placement.use_imates =
                    !self.create_features.assembly_placement.use_imates;
                Ok(true)
            }
            GuiAssemblyPlacementAction::PlaceGroundedAtOrigin => {
                let Some(assembly) = self.create_features.assembly_placement.assembly else {
                    return Ok(false);
                };
                if !self.create_features.assembly_placement.active
                    || self.files.workspace().active_document() != Some(assembly)
                {
                    return Ok(false);
                }
                self.place_active_component(assembly, [0.0, 0.0, 0.0], Some(true))?;
                Ok(true)
            }
            GuiAssemblyPlacementAction::End => {
                self.create_features.assembly_placement.reset();
                self.set_component_preview(None)?;
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
            GuiAssemblyPlacementAction::FreeMove(free_move) => {
                self.assembly_free_move_action_from_gui(free_move)
            }
        }
    }

    pub(in crate::owner) fn commit_assembly_placement_click(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        let session = &self.create_features.assembly_placement;
        if !session.active || session.assembly != Some(document) {
            return Ok(None);
        }
        let target = ray_plane_point(line);
        self.place_active_component(document, target, None)?;
        Ok(Some(true))
    }

    fn place_active_component(
        &mut self,
        assembly: u64,
        target: [f64; 3],
        grounded: Option<bool>,
    ) -> Result<(), String> {
        let path = self.create_features.assembly_placement.path.clone();
        let source = self.create_features.assembly_placement.source;
        let name_stem = self.create_features.assembly_placement.name_stem.clone();
        let rotation_deg = self.create_features.assembly_placement.rotation_deg;
        let transform = placement_matrix(target, rotation_deg);
        let existing = self.assembly_occurrence_names(assembly)?;
        let existing_refs: Vec<&str> = existing.iter().map(String::as_str).collect();
        let occ_name = next_numbered_occurrence_name(&existing_refs, &name_stem);

        if let Some(file_path) = path {
            self.document_host()
                .place_component_file_with_grounded(
                    Path::new(&file_path),
                    &occ_name,
                    transform,
                    grounded,
                )
                .map_err(|cause| cause.to_string())?;
        } else if let Some(source_doc) = source {
            oblikovati_api::client::Client::new(self.document_host())
                .assembly()
                .place(&PlaceOccurrenceArgs {
                    document: source_doc,
                    name: occ_name,
                    transform,
                })
                .map_err(|cause| cause.to_string())?;
        } else {
            return Err("assembly placement: expected a component file or document".into());
        }

        self.create_features.assembly_placement.placed_count += 1;
        if let Ok(session) = self.files.workspace().session(assembly)
            && let Some(rows) = &session.snapshot().assembly
            && let Some(last_ordinal) = rows.len().checked_sub(1)
        {
            self.selected_occurrence = Some((
                assembly,
                vec![(assembly, session.generation(), last_ordinal)],
            ));
        }
        self.refresh_assembly_placement_preview()?;
        self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
            message: format!("Click to place {name_stem} (Right-click for options)"),
        });
        self.part_scenes.invalidate_presentation();
        Ok(())
    }

    fn refresh_assembly_placement_preview(&mut self) -> Result<(), String> {
        let Some(assembly) = self.create_features.assembly_placement.assembly else {
            return Ok(());
        };
        let path = self.create_features.assembly_placement.path.clone();
        let source = self.create_features.assembly_placement.source;
        if let Some(file_path) = path {
            self.set_component_file_preview(assembly, &file_path)?;
        } else if let Some(source_doc) = source {
            self.set_component_preview(Some((assembly, source_doc)))?;
        }
        Ok(())
    }

    fn assembly_occurrence_names(&self, document: u64) -> Result<Vec<String>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        Ok(session
            .snapshot()
            .assembly
            .iter()
            .flatten()
            .map(|row| row.name.clone())
            .collect())
    }
}

fn placement_matrix(target: [f64; 3], rotation_deg: [i32; 3]) -> Matrix {
    let rx = f64::from(rotation_deg[0]).to_radians();
    let ry = f64::from(rotation_deg[1]).to_radians();
    let rz = f64::from(rotation_deg[2]).to_radians();
    let (sx, cx) = rx.sin_cos();
    let (sy, cy) = ry.sin_cos();
    let (sz, cz) = rz.sin_cos();
    let r00 = cz * cy;
    let r01 = cz * sy * sx - sz * cx;
    let r02 = cz * sy * cx + sz * sx;
    let r10 = sz * cy;
    let r11 = sz * sy * sx + cz * cx;
    let r12 = sz * sy * cx - cz * sx;
    let r20 = -sy;
    let r21 = cy * sx;
    let r22 = cy * cx;
    Matrix {
        cells: [
            r00, r01, r02, target[0], r10, r11, r12, target[1], r20, r21, r22, target[2], 0.0, 0.0,
            0.0, 1.0,
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_matrix_identity_at_origin() {
        let m = placement_matrix([0.0, 0.0, 0.0], [0, 0, 0]);
        assert!((m.cells[0] - 1.0).abs() < 1e-12);
        assert!((m.cells[5] - 1.0).abs() < 1e-12);
        assert!((m.cells[10] - 1.0).abs() < 1e-12);
        assert!((m.cells[15] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn placement_matrix_rotates_90_degrees_around_z() {
        let m = placement_matrix([1.5, -2.0, 0.0], [0, 0, 90]);
        assert!(m.cells[0].abs() < 1e-12);
        assert!((m.cells[1] + 1.0).abs() < 1e-12);
        assert!((m.cells[4] - 1.0).abs() < 1e-12);
        assert!(m.cells[5].abs() < 1e-12);
        assert!((m.cells[3] - 1.5).abs() < 1e-12);
        assert!((m.cells[7] + 2.0).abs() < 1e-12);
    }
}
