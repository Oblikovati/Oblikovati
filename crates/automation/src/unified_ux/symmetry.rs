// SPDX-License-Identifier: GPL-2.0-only
//! Work-Plane-bound Symmetric Modeling wire handlers (`symmetry.set`, `symmetry.get`,
//! `symmetry.realize`) backed by Part Work Planes and associative `Mirror` (+ optional
//! `Stitch`) features (`Oblikovati.API v0.169.0`, #4255, #4258).

use super::{
    collections::CollectionsStore,
    symmetry_helpers::{
        build_feature_detail, build_feature_outputs, commit_part_edit, default_state,
        feature_body_raw_keys, normalize_plane_ref, parse_continuity, require_part_owner,
        resolve_plane, resolve_stitch_tolerance_mm, resolve_target_keys, select_mirror_targets,
    },
};
use crate::{
    PartTopologyAccess, PartUpdateAccess, decode, encode,
    mirror::{MirrorInputs, build_mirror_definition},
    stitch::{StitchInputs, prepare_stitch_definition},
};
use oblikovati_api::{
    Error,
    wire::{
        METHOD_SYMMETRY_GET, METHOD_SYMMETRY_REALIZE, METHOD_SYMMETRY_SET, SymmetryGetArgs,
        SymmetryRealizeArgs, SymmetryRealizeResult, SymmetrySetArgs, SymmetryState,
    },
};
use oblikovati_model::feature::mirror::{MirrorComputeMethod, MirrorMode, MirrorSolidOperation};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

/// All `symmetry.*` wire methods.
pub const SYMMETRY_METHODS: [&str; 3] = [
    METHOD_SYMMETRY_SET,
    METHOD_SYMMETRY_GET,
    METHOD_SYMMETRY_REALIZE,
];

/// Per-document Work-Plane-bound symmetric modeling state retained on `FileHost`.
#[derive(Default)]
pub(crate) struct SymmetryStore {
    by_doc: BTreeMap<u64, SymmetryState>,
}

impl SymmetryStore {
    pub(crate) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
        part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
        collections: &CollectionsStore,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        match method {
            METHOD_SYMMETRY_GET => self.handle_get(files, request),
            METHOD_SYMMETRY_SET => {
                self.handle_set(files, part_update, part_topology, collections, request)
            }
            METHOD_SYMMETRY_REALIZE => {
                self.handle_realize(files, part_update, part_topology, collections, request)
            }
            _ => Err(Error(format!("symmetry: unsupported method {method:?}"))),
        }
    }

    fn handle_get<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SymmetryGetArgs = if request.is_empty() || request == b"{}" {
            SymmetryGetArgs::default()
        } else {
            decode(METHOD_SYMMETRY_GET, request)?
        };
        let doc_id = if args.document > 0 {
            args.document
        } else {
            crate::part_owner::active_part(files)?
        };
        files
            .workspace()
            .session(doc_id)
            .map_err(|cause| Error(cause.to_string()))?;
        let state = self
            .by_doc
            .get(&doc_id)
            .cloned()
            .unwrap_or_else(default_state);
        encode(&state)
    }

    fn handle_set<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
        part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
        collections: &CollectionsStore,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SymmetrySetArgs = decode(METHOD_SYMMETRY_SET, request)?;
        let doc_id = crate::part_owner::active_part(files)?;
        let plane_ref = normalize_plane_ref(&args.work_plane_ref);
        let _ = resolve_plane(files, part_update, part_topology, doc_id, &plane_ref)?;
        let continuity = parse_continuity(&args.centerline_continuity)?;
        let collection_id = args.collection_id.trim().to_string();
        if !collection_id.is_empty() && !collections.contains_collection(doc_id, &collection_id) {
            return Err(Error(format!(
                "symmetry.set collectionId {collection_id:?}: collection not found"
            )));
        }
        let target_body_keys: Vec<String> = args
            .target_body_keys
            .unwrap_or_default()
            .into_iter()
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
            .collect();
        let state = SymmetryState {
            enabled: args.enabled,
            work_plane_ref: plane_ref,
            target_body_keys: (!target_body_keys.is_empty()).then_some(target_body_keys),
            collection_id,
            centerline_continuity: continuity.into(),
            show_zebra: args.show_zebra,
        };
        self.by_doc.insert(doc_id, state.clone());
        encode(&state)
    }

    fn handle_realize<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
        part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
        collections: &CollectionsStore,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: SymmetryRealizeArgs = if request.is_empty() || request == b"{}" {
            SymmetryRealizeArgs::default()
        } else {
            decode(METHOD_SYMMETRY_REALIZE, request)?
        };
        let doc_id = crate::part_owner::active_part(files)?;
        let active = self
            .by_doc
            .get(&doc_id)
            .cloned()
            .unwrap_or_else(default_state);

        let plane_str = if !args.work_plane_ref.trim().is_empty() {
            normalize_plane_ref(&args.work_plane_ref)
        } else {
            normalize_plane_ref(&active.work_plane_ref)
        };
        let (origin, normal, plane_ref) =
            resolve_plane(files, part_update, part_topology, doc_id, &plane_str)?;

        let requested_keys = resolve_target_keys(&args, &active, collections, doc_id)?;
        let targets = {
            let owner = require_part_owner(part_update, part_topology, doc_id)?;
            owner.ensure_part(files, doc_id).map_err(Error)?;
            select_mirror_targets(files, owner, doc_id, &requested_keys)?
        };
        let source_surface_keys = targets.source_surfaces;

        let inputs = MirrorInputs {
            mode: MirrorMode::Solid,
            sources: Vec::new(),
            target_body: Some(targets.primary_key),
            origin,
            normal,
            plane_ref: Some(plane_ref),
            remove_original: false,
            solid_operation: MirrorSolidOperation::NewSolid,
            compute_method: MirrorComputeMethod::Identical,
            included_surfaces: targets.extra_surfaces,
        };
        let mirror_def = build_mirror_definition(&inputs)?;
        let requested_name = args.name.trim().to_string();

        let mirror_id = commit_part_edit(
            files,
            part_topology,
            doc_id,
            "Realize Symmetry Mirror",
            |snapshot, ids| {
                let name = if requested_name.is_empty() {
                    crate::fillet::next_name(snapshot, "Mirror")?
                } else {
                    requested_name.clone()
                };
                snapshot
                    .create_mirrored_features(&name, mirror_def.clone(), ids)
                    .map_err(|cause| Error(cause.to_string()))
            },
        )?;
        let (mirror_feature, mirror_outputs) = {
            let owner = require_part_owner(part_update, part_topology, doc_id)?;
            owner.ensure_part(files, doc_id).map_err(Error)?;
            (
                build_feature_detail(files, owner, doc_id, mirror_id)?,
                build_feature_outputs(files, owner, doc_id, mirror_id)?,
            )
        };

        let (stitch_feature, final_outputs) = if args.stitch {
            let tol_mm = resolve_stitch_tolerance_mm(files, doc_id, &args.stitch_tolerance)?;
            let mut stitch_surfaces = source_surface_keys;
            let mirrored_keys = {
                let owner = require_part_owner(part_update, part_topology, doc_id)?;
                feature_body_raw_keys(files, owner, doc_id, mirror_id)?
            };
            stitch_surfaces.extend(mirrored_keys);
            if stitch_surfaces.len() < 2 {
                return Err(Error(
                    "symmetry.realize stitch: expected at least two surfaces (source + mirrored)"
                        .into(),
                ));
            }
            let stitch_inputs = StitchInputs {
                surfaces: stitch_surfaces,
                maintain_as_surface: true,
                maximum_tolerance_mm: tol_mm,
                show_edge_conditions: false,
                show_near_tangent: false,
            };
            let stitch_id = commit_part_edit(
                files,
                part_topology,
                doc_id,
                "Realize Symmetry Stitch",
                |snapshot, ids| {
                    let prepared = prepare_stitch_definition(snapshot, &stitch_inputs)?;
                    prepared.create(snapshot, ids)
                },
            )?;
            let owner = require_part_owner(part_update, part_topology, doc_id)?;
            owner.ensure_part(files, doc_id).map_err(Error)?;
            let stitch_detail = build_feature_detail(files, owner, doc_id, stitch_id)?;
            let stitch_out = build_feature_outputs(files, owner, doc_id, stitch_id)?;
            (Some(Box::new(stitch_detail)), stitch_out)
        } else {
            (None, mirror_outputs)
        };

        encode(&SymmetryRealizeResult {
            mirror_feature,
            stitch_feature,
            outputs: final_outputs,
        })
    }
}
