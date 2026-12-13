// SPDX-License-Identifier: GPL-2.0-only
//! SubD-to-NURBS conversion handler (`freeform.convertToNurbs`) (`Oblikovati.API v0.169.0`, #4258, #4261).

use super::{freeform_api::FreeformCageState, freeform_cage::build_get_cage_result};
use crate::{
    PartTopologyAccess, PartUpdateAccess,
    feature_lifecycle::surfacing_detail::{
        FeatureDetailContext, build_rich_detail, collect_outputs,
    },
};
use oblikovati_api::{
    Error,
    wire::{FreeformConvertToNurbsArgs, FreeformConvertToNurbsResult},
};
use oblikovati_model::{
    feature::{
        FeatureId,
        freeform::FreeformDefinition,
        non_parametric_base::{
            BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
            BsplinePoint3, BsplineSurfaceModel, NonParametricBaseDefinition,
            NonParametricBaseOutputType,
        },
        part::PartFeatureDefinition,
    },
    history::DocumentSnapshot,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

pub(super) fn convert_to_nurbs<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    cages: &BTreeMap<(u64, u64), FreeformCageState>,
    doc_id: u64,
    args: FreeformConvertToNurbsArgs,
) -> Result<FreeformConvertToNurbsResult, Error> {
    let (freeform_def, source_name) = {
        let snapshot = files
            .workspace()
            .session(doc_id)
            .map_err(|cause| Error(cause.to_string()))?
            .snapshot();
        let feat = snapshot
            .work_geometry
            .get(FeatureId(args.id))
            .map_err(|_| {
                Error(format!(
                    "freeform.convertToNurbs: no feature with id {}",
                    args.id
                ))
            })?;
        let PartFeatureDefinition::Freeform(def) = feat.definition() else {
            return Err(Error(format!(
                "freeform.convertToNurbs: feature {} is a {}, not a freeform body",
                args.id,
                feat.definition().kind()
            )));
        };
        (def.as_ref().clone(), feat.name().to_string())
    };

    let (body_model, superseded_key) = {
        let owner = require_owner(part_update, part_topology, doc_id)?;
        owner.ensure_part(files, doc_id).map_err(Error)?;
        let workspace = files.workspace();
        let session = workspace
            .session(doc_id)
            .map_err(|cause| Error(cause.to_string()))?;
        let guid = workspace
            .identity(doc_id)
            .map_err(|cause| Error(cause.to_string()))?
            .internal_name;
        let history = session.history();
        let evaluation = owner.current_part(files, doc_id).map_err(Error)?;
        let existing = evaluation
            .ordered_body_outputs()
            .find(|(fid, _)| *fid == FeatureId(args.id));
        let superseded = existing
            .and_then(|(_, body)| body.body_reference_key(history, guid).map(hex_encode).ok());
        let cage_state = cages.get(&(doc_id, args.id));
        let has_cage_edits = cage_state.is_some_and(|st| {
            !st.vertex_offsets.is_empty() || !st.edge_creases.is_empty() || st.level > 0
        });
        let model = if !has_cage_edits
            && let Some((_, body)) = existing
            && let Ok(mut exported) = body.body_to_definition(history, guid, true)
            && {
                exported.solid = false;
                oblikovati_martensite::TransientBrepRegistry::new()
                    .create_from_model_definition(&exported)
                    .is_ok()
            } {
            exported
        } else {
            cage_to_nurbs_body(&freeform_def, cage_state)
        };
        (model, superseded)
    };

    let mut surface_model = body_model;
    surface_model.solid = false;
    let base_def =
        NonParametricBaseDefinition::new(surface_model, NonParametricBaseOutputType::Surface)
            .map_err(Error)?;
    let requested_name = args.name.trim().to_string();
    let replace = args.replace;
    let source_fid = FeatureId(args.id);

    let edit_fn = |snapshot: &mut DocumentSnapshot,
                   ids: &mut oblikovati_model::history::RecipeReservations<'_>|
     -> Result<FeatureId, Error> {
        let name = if requested_name.is_empty() {
            next_nurbs_name(snapshot, &source_name)
        } else {
            requested_name.clone()
        };
        let fid = snapshot
            .create_non_parametric_base(&name, base_def.clone(), ids)
            .map_err(|cause| Error(cause.to_string()))?;
        if replace {
            snapshot
                .set_feature_suppressed(source_fid, true)
                .map_err(|cause| Error(cause.to_string()))?;
        }
        Ok(fid)
    };

    let new_fid = if let Some(owner) = part_topology.as_deref_mut() {
        let (fid, _) = crate::checkpoint_replay::edit_with_owner(
            files,
            owner,
            doc_id,
            "Convert Freeform to NURBS",
            edit_fn,
        )?;
        fid
    } else {
        files
            .commands(doc_id)
            .map_err(|cause| Error(cause.to_string()))?
            .run("Convert Freeform to NURBS", edit_fn)
            .map_err(|cause| Error(cause.to_string()))?
    };

    let owner = require_owner(part_update, part_topology, doc_id)?;
    owner.ensure_part(files, doc_id).map_err(Error)?;

    let workspace = files.workspace();
    let session = workspace
        .session(doc_id)
        .map_err(|cause| Error(cause.to_string()))?;
    let guid = workspace
        .identity(doc_id)
        .map_err(|cause| Error(cause.to_string()))?
        .internal_name;
    let snapshot = session.snapshot();
    let evaluation = owner.current_part(files, doc_id).ok();
    let index = snapshot
        .work_geometry
        .features()
        .iter()
        .position(|f| f.id() == new_fid)
        .ok_or_else(|| {
            Error(format!(
                "freeform.convertToNurbs: feature {} missing",
                new_fid.0
            ))
        })?;
    let feat = snapshot
        .work_geometry
        .get(new_fid)
        .map_err(|cause| Error(cause.to_string()))?;
    let ctx = FeatureDetailContext {
        snapshot,
        history: session.history(),
        guid,
        evaluation,
    };
    let mut outputs = evaluation
        .and_then(|eval| collect_outputs(eval, new_fid, session.history(), guid))
        .unwrap_or_default();
    if replace
        && let Some(old_key) = superseded_key
        && !old_key.is_empty()
    {
        outputs.superseded_body_keys = Some(vec![old_key]);
    }
    let mut detail = build_rich_detail(feat, index as i64, &[], &ctx, None);
    detail.outputs = Some(Box::new(outputs.clone()));
    Ok(FreeformConvertToNurbsResult {
        feature: detail,
        outputs,
    })
}

fn require_owner<'a, O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    part_update: &'a mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &'a mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    doc_id: u64,
) -> Result<&'a mut dyn PartUpdateAccess<O, W, F>, Error> {
    match part_update.as_deref_mut() {
        Some(owner) => Ok(owner),
        None => part_topology
            .as_deref_mut()
            .map(|o| o as &mut dyn PartUpdateAccess<O, W, F>)
            .ok_or_else(|| {
                Error(format!(
                    "freeform.convertToNurbs document {doc_id}: expected an injected part replay owner"
                ))
            }),
    }
}

fn next_nurbs_name(snapshot: &DocumentSnapshot, source_name: &str) -> String {
    let base = format!("{source_name} NURBS");
    if snapshot
        .work_geometry
        .features()
        .iter()
        .all(|f| f.name() != base)
    {
        return base;
    }
    for i in 2usize.. {
        let candidate = format!("{source_name} NURBS{i}");
        if snapshot
            .work_geometry
            .features()
            .iter()
            .all(|f| f.name() != candidate)
        {
            return candidate;
        }
    }
    "FreeformNurbs1".to_string()
}

fn cage_to_nurbs_body(
    def: &FreeformDefinition,
    state: Option<&FreeformCageState>,
) -> BrepBodyModel {
    let cage = build_get_cage_result(0, def, state);
    let verts = cage.vertices.unwrap_or_default();
    let cage_faces = cage.faces.unwrap_or_default();
    let mut model_faces: Vec<BrepFaceModel> = Vec::new();
    for cf in &cage_faces {
        let idx_list = cf.vertices.as_deref().unwrap_or_default();
        if idx_list.len() < 3 {
            continue;
        }
        let p0 = verts.get(idx_list[0] as usize).copied().unwrap_or([0.0; 3]);
        let p1 = verts
            .get(idx_list[1] as usize)
            .copied()
            .unwrap_or([1.0, 0.0, 0.0]);
        let p2 = verts
            .get(idx_list[2] as usize)
            .copied()
            .unwrap_or([1.0, 1.0, 0.0]);
        let p3 = idx_list
            .get(3)
            .and_then(|&i| verts.get(i as usize).copied())
            .unwrap_or(p2);
        let bspline = BsplineSurfaceModel {
            degree_u: 1,
            degree_v: 1,
            poles_u: 2,
            poles_v: 2,
            poles: vec![
                BsplinePoint3 {
                    x: p0[0],
                    y: p0[1],
                    z: p0[2],
                },
                BsplinePoint3 {
                    x: p3[0],
                    y: p3[1],
                    z: p3[2],
                },
                BsplinePoint3 {
                    x: p1[0],
                    y: p1[1],
                    z: p1[2],
                },
                BsplinePoint3 {
                    x: p2[0],
                    y: p2[1],
                    z: p2[2],
                },
            ],
            weights: None,
            knots_u: vec![0.0, 0.0, 1.0, 1.0],
            knots_v: vec![0.0, 0.0, 1.0, 1.0],
            periodic_u: false,
            periodic_v: false,
        };
        model_faces.push(BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(bspline),
                ..Default::default()
            },
            param_reversed: false,
            loops: Vec::new(),
            curves_on_surface: Vec::new(),
            associative_id: 0,
        });
    }
    let face_indices: Vec<i32> = (0..model_faces.len() as i32).collect();
    BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces: model_faces,
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel {
                faces: face_indices,
            }],
            wires: Vec::new(),
        }],
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}
