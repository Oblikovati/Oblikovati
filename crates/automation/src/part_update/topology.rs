// SPDX-License-Identifier: GPL-2.0-only
//! Headless `PartTopologyAccess` implementation for `PartReplayService` (#4253, #4261).
use super::*;
use crate::reference_bytes::hex_encode;
use crate::{PartTopologyAccess, TopologyEntityKind};
use oblikovati_api::wire::{
    BodyInfo, BodyTopology, FeatureHealth, MassPropertiesResult, ModelHealthResult,
    ReferenceKeysResult, TopologyRef,
};
use oblikovati_martensite::{AnalyticBodyProperties, PrismSurfaceKind};
use oblikovati_model::{
    assets::AssignmentReference,
    feature::FeatureId,
    identity::{DocumentGuid, ReferenceEnvelope},
};
use oblikovati_session::DocumentSession;

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> PartTopologyAccess<O, W, F>
    for PartReplayService
{
    fn assembly_view_producer(&mut self) -> Result<String, String> {
        Err("headless PartReplayService: assembly view rendering is unavailable".into())
    }

    fn assembly_view(
        &mut self,
        _files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<
        (
            Vec<oblikovati_persistence::package::SavedAssemblyTriangle>,
            f64,
            f64,
        ),
        String,
    > {
        Err(format!(
            "headless PartReplayService document {document}: assembly view rendering is unavailable"
        ))
    }

    fn list_bodies(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<Vec<BodyInfo>, String> {
        self.ensure_current(files, document)?;
        let (session, guid, evaluation) = self.read_current_session(files, document)?;
        let mut solid_idx = 0usize;
        let mut surface_idx = 0usize;
        let mut wire_idx = 0usize;
        let mut out = Vec::new();
        for (index, (feature_id, body)) in evaluation.ordered_body_outputs().enumerate() {
            let encoded = body.body_reference_key(session.history(), guid)?;
            let topology = body.topology_summary(session.history(), guid, encoded)?;
            let default_name = if topology.faces == 0 {
                wire_idx += 1;
                format!("Crv{wire_idx}")
            } else if body.is_surface() {
                surface_idx += 1;
                format!("Srf{surface_idx}")
            } else {
                solid_idx += 1;
                format!("Solid{solid_idx}")
            };
            let info = build_body_info(
                files,
                session,
                BodyInfoSource {
                    guid,
                    document,
                    index,
                    feature_id,
                    default_name,
                    body,
                    encoded,
                    topology: &topology,
                },
            )?;
            out.push(info);
        }
        Ok(out)
    }

    fn reference_keys(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<ReferenceKeysResult, String> {
        let (session, guid, evaluation) = self.load_current_session(files, document)?;
        let bodies = evaluation
            .ordered_bodies()
            .map(|body| body_topology(session, guid, body))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ReferenceKeysResult {
            bodies: Some(bodies),
        })
    }

    fn physical_properties(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        index: Option<i64>,
        density: f64,
    ) -> Result<MassPropertiesResult, String> {
        let (session, guid, evaluation) = self.load_current_session(files, document)?;
        let bodies: Vec<_> = evaluation
            .ordered_bodies()
            .filter(|body| !body.is_surface())
            .collect();
        if let Some(index) = index {
            let body = selected_body(&bodies, index)?;
            let key = body.body_reference_key(session.history(), guid)?;
            return converted_properties(
                body.physical_properties(session.history(), guid, key)?,
                density,
            );
        }
        match oblikovati_martensite::named_solid_part_properties(session.history(), guid, bodies)? {
            Some(properties) => converted_properties(properties, density),
            None => Ok(empty_properties(density)),
        }
    }

    fn face_area(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        index: i64,
        key: &[u8],
    ) -> Result<f64, String> {
        self.measure_body(files, document, index, |body, history, guid| {
            body.face_area(history, guid, key)
        })
    }

    fn edge_length(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        index: i64,
        key: &[u8],
    ) -> Result<f64, String> {
        self.measure_body(files, document, index, |body, history, guid| {
            body.edge_length(history, guid, key)
        })
    }

    fn model_health(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<ModelHealthResult, String> {
        self.ensure_current(files, document)?;
        let session = files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let evaluation = self.current_part(files, document)?;
        let snapshot = session.snapshot();
        let mut unhealthy = Vec::new();
        for record in evaluation.health() {
            let feature = snapshot
                .work_geometry
                .get(record.feature)
                .map_err(|cause| cause.to_string())?;
            match &record.status {
                FeatureEvaluationStatus::Healthy => {}
                FeatureEvaluationStatus::Suppressed => unhealthy.push(FeatureHealth {
                    name: feature.name().into(),
                    status: "suppressed".into(),
                    reason: String::new(),
                }),
                status => unhealthy.push(FeatureHealth {
                    name: feature.name().into(),
                    status: "sick".into(),
                    reason: format!("{status:?}"),
                }),
            }
        }
        let sick_count = i64::try_from(unhealthy.iter().filter(|h| h.status == "sick").count())
            .map_err(|cause| cause.to_string())?;
        Ok(ModelHealthResult {
            overall: if sick_count == 0 { "ok" } else { "sick" }.into(),
            sick_count,
            unhealthy: (!unhealthy.is_empty()).then_some(unhealthy),
        })
    }

    fn verify(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        key: &[u8],
        kind: TopologyEntityKind,
    ) -> Result<(), String> {
        let envelope = ReferenceEnvelope::decode(key).map_err(|cause| cause.to_string())?;
        let (session, guid, evaluation) = self.load_current_session(files, document)?;
        let feature = FeatureId(envelope.context);
        evaluation.inspect_body_reference(feature, key, |body| match kind {
            TopologyEntityKind::Body => body
                .topology_summary(session.history(), guid, key)
                .map(|_| ()),
            TopologyEntityKind::Face => body.face_area(session.history(), guid, key).map(|_| ()),
        })
    }
}

type CurrentPartSession<'a, O> = (
    &'a DocumentSession<O>,
    DocumentGuid,
    &'a oblikovati_model::feature::part::PartFeatureEvaluation<
        NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
);

impl PartReplayService {
    fn read_current_session<'a, O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &'a self,
        files: &'a FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<CurrentPartSession<'a, O>, String> {
        let workspace = files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let evaluation = self.current_part(files, document)?;
        Ok((session, guid, evaluation))
    }

    fn load_current_session<'a, O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &'a mut self,
        files: &'a mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<CurrentPartSession<'a, O>, String> {
        self.ensure_current(files, document)?;
        self.read_current_session(files, document)
    }

    fn measure_body<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        index: i64,
        measure: impl FnOnce(
            &NamedSolid,
            &oblikovati_model::history::DocumentEditHistory,
            DocumentGuid,
        ) -> Result<f64, String>,
    ) -> Result<f64, String> {
        let (session, guid, evaluation) = self.load_current_session(files, document)?;
        let bodies: Vec<_> = evaluation.ordered_bodies().collect();
        let body = selected_body(&bodies, index)?;
        measure(body, session.history(), guid)
    }
}

struct BodyInfoSource<'a> {
    guid: DocumentGuid,
    document: u64,
    index: usize,
    feature_id: FeatureId,
    default_name: String,
    body: &'a NamedSolid,
    encoded: &'a [u8],
    topology: &'a oblikovati_martensite::PrismTopologySummary,
}

fn build_body_info<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    session: &DocumentSession<O>,
    src: BodyInfoSource<'_>,
) -> Result<BodyInfo, String> {
    let key = hex_encode(src.encoded);
    let reference = AssignmentReference::new(&key, vec![])?;
    let (material_id, feature_name) = body_snapshot_metadata(session, &reference, src.feature_id);
    let (custom_name, style) = files
        .body_display_metadata(src.document, &key)
        .map_err(|cause| cause.to_string())?;
    let (solid, kind) = classify_body_kind(src.body, src.topology);
    let mut info = empty_body_info(&src, key, solid, kind)?;
    info.visible = session.body_visible(&info.key);
    info.name = custom_name.map(Into::into).unwrap_or(src.default_name);
    info.style = style.unwrap_or_default().into();
    info.material_id = material_id;
    info.feature_name = feature_name;
    info.face_keys = encode_ref_keys(src.body.face_reference_keys(session.history(), src.guid), 1);
    info.edge_keys = encode_ref_keys(
        src.body
            .subentity_reference_keys(session.history(), src.guid),
        2,
    );
    Ok(info)
}

fn empty_body_info(
    src: &BodyInfoSource<'_>,
    key: String,
    solid: bool,
    kind: &'static str,
) -> Result<BodyInfo, String> {
    let t = src.topology;
    Ok(BodyInfo {
        index: api_count("body index", src.index)?,
        solid,
        faces: api_count("faces", t.faces)?,
        edges: api_count("edges", t.edges)?,
        vertices: api_count("vertices", t.vertices)?,
        shells: api_count("shells", t.shells)?,
        wires: api_count("wires", t.wires)?,
        key,
        feature_id: src.feature_id.0,
        kind: kind.into(),
        ..Default::default()
    })
}

fn body_snapshot_metadata<O: TransactionObserver>(
    session: &DocumentSession<O>,
    reference: &AssignmentReference,
    feature_id: FeatureId,
) -> (String, String) {
    let snapshot = session.snapshot();
    let material_id = snapshot
        .assets
        .assignments
        .effective_material_id(reference)
        .unwrap_or_default()
        .into();
    let feature_name = snapshot
        .work_geometry
        .get(feature_id)
        .map(|f| f.name().to_owned())
        .unwrap_or_default();
    (material_id, feature_name)
}

fn encode_ref_keys(keys: Result<Vec<Vec<u8>>, String>, kind: u32) -> Option<Vec<String>> {
    let encoded: Vec<String> = keys
        .unwrap_or_default()
        .into_iter()
        .filter(|k| ReferenceEnvelope::decode(k).is_ok_and(|e| e.kind == kind))
        .map(|k| hex_encode(&k))
        .collect();
    (!encoded.is_empty()).then_some(encoded)
}

fn classify_body_kind(
    body: &NamedSolid,
    topology: &oblikovati_martensite::PrismTopologySummary,
) -> (bool, &'static str) {
    let solid = !body.is_surface() && topology.solid;
    let kind = if topology.faces == 0 {
        "wire"
    } else if solid {
        "solid"
    } else if !body.is_surface() && topology.shells > 1 {
        "composite"
    } else {
        "surface"
    };
    (solid, kind)
}

fn body_topology<O: TransactionObserver>(
    session: &DocumentSession<O>,
    guid: DocumentGuid,
    body: &NamedSolid,
) -> Result<BodyTopology, String> {
    let history = session.history();
    let mut faces = Vec::new();
    let mut edges = Vec::new();
    let mut vertices = Vec::new();
    for key in body.face_reference_keys(history, guid)? {
        if ReferenceEnvelope::decode(&key)
            .map_err(|cause| cause.to_string())?
            .kind
            != 1
        {
            continue;
        }
        let face = body.face_topology(history, guid, &key)?;
        faces.push(TopologyRef {
            key: hex_encode(&key),
            point: Some(face.point.to_vec()),
            kind: surface_name(face.surface).into(),
        });
    }
    for key in body.subentity_reference_keys(history, guid)? {
        let kind = ReferenceEnvelope::decode(&key)
            .map_err(|cause| cause.to_string())?
            .kind;
        let point = body.subentity_point(history, guid, &key)?;
        let target = match kind {
            2 => &mut edges,
            3 => &mut vertices,
            _ => {
                return Err(format!(
                    "topology key kind {kind}: expected edge 2 or vertex 3"
                ));
            }
        };
        target.push(TopologyRef {
            key: hex_encode(&key),
            point: Some(point.to_vec()),
            kind: String::new(),
        });
    }
    Ok(BodyTopology {
        faces: Some(faces),
        edges: Some(edges),
        vertices: Some(vertices),
    })
}

fn surface_name(kind: PrismSurfaceKind) -> &'static str {
    match kind {
        PrismSurfaceKind::Plane => "plane",
        PrismSurfaceKind::Cylinder => "cylinder",
        PrismSurfaceKind::Cone => "cone",
        PrismSurfaceKind::Sphere => "sphere",
        PrismSurfaceKind::Torus => "torus",
        PrismSurfaceKind::Spline => "spline",
    }
}

fn converted_properties(
    properties: AnalyticBodyProperties,
    density: f64,
) -> Result<MassPropertiesResult, String> {
    let [cx, cy, cz] = properties.geometry.centroid.map(|c| c * 10.0);
    let tensor = properties
        .inertia
        .map(|row| row.map(|value| value * density * 100.0));
    Ok(MassPropertiesResult {
        volume_mm3: properties.geometry.volume * 1000.0,
        surface_area_mm2: properties.area * 100.0,
        mass_g: properties.geometry.volume * density,
        density_g_cm3: density,
        centroid_x_mm: cx,
        centroid_y_mm: cy,
        centroid_z_mm: cz,
        inertia_xx_gmm2: tensor[0][0],
        inertia_yy_gmm2: tensor[1][1],
        inertia_zz_gmm2: tensor[2][2],
        inertia_xy_gmm2: tensor[0][1],
        inertia_yz_gmm2: tensor[1][2],
        inertia_zx_gmm2: tensor[2][0],
        principal_moments_gmm2: properties
            .principal_moments
            .map(|value| value * density * 100.0),
        principal_axes: properties.principal_axes,
    })
}

fn empty_properties(density: f64) -> MassPropertiesResult {
    MassPropertiesResult {
        density_g_cm3: density,
        principal_axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        ..Default::default()
    }
}

fn selected_body<'a>(bodies: &[&'a NamedSolid], index: i64) -> Result<&'a NamedSolid, String> {
    usize::try_from(index)
        .ok()
        .and_then(|i| bodies.get(i))
        .copied()
        .ok_or_else(|| format!("body index {index}: expected 0 <= index < {}", bodies.len()))
}

pub(super) fn api_count(label: &str, count: usize) -> Result<i64, String> {
    i64::try_from(count).map_err(|_| {
        format!("body {label} {count}: expected a nonnegative signed 64-bit API count")
    })
}
