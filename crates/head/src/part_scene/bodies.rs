// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::wire::BodyInfo;
use oblikovati_model::{assets::AssignmentReference, identity::DocumentGuid};
use oblikovati_session::DocumentSession;
pub(super) type EvaluatedDocument<'a, O> = (
    &'a DocumentSession<O>,
    DocumentGuid,
    &'a oblikovati_model::feature::part::PartFeatureEvaluation<
        NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
);

impl DesktopPartScenes {
    pub(super) fn evaluated_document<
        'a,
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &'a self,
        files: &'a FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<EvaluatedDocument<'a, O>, String> {
        let workspace = files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let evaluated = self.current(session)?;
        Ok((session, guid, evaluated))
    }

    pub(super) fn body_infos<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<Vec<BodyInfo>, String> {
        let (session, guid, evaluated) = self.evaluated_document(files, document)?;
        let mut solid_idx = 0usize;
        let mut surface_idx = 0usize;
        let mut wire_idx = 0usize;
        evaluated
            .ordered_body_outputs()
            .enumerate()
            .map(|(index, (feature_id, body))| {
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
                let info = native_body_info(
                    session,
                    guid,
                    index,
                    feature_id,
                    default_name,
                    body,
                    encoded,
                    &topology,
                )?;
                with_display_metadata(files, document, info)
            })
            .collect()
    }
}
/// What the browser's folder shows of one part body.
pub(crate) struct BodyRow {
    pub feature: oblikovati_model::feature::FeatureId,
    pub name: String,
    pub key: String,
    /// Where the API's body list counts it.
    pub index: i64,
    pub faces: usize,
    pub surface: bool,
    pub curve: bool,
}
impl DesktopPartScenes {
    /// Each solid and the feature that made it, for the browser's folder.
    /// Example: `scenes.body_rows(files, document)?` reads Extrude1 as `Solid1`.
    pub(crate) fn body_rows<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<Vec<BodyRow>, String> {
        let (session, guid, evaluated) = self.evaluated_document(files, document)?;
        let mut counts = [0usize; 3];
        let mut rows = Vec::new();
        for (feature, body) in evaluated.ordered_body_outputs() {
            let encoded = body.body_reference_key(session.history(), guid)?;
            let key = body_reference_text(encoded);
            let faces = body
                .topology_summary(session.history(), guid, encoded)?
                .faces;
            let feature_row = session
                .snapshot()
                .work_geometry
                .features()
                .iter()
                .find(|feat| feat.id() == feature);
            let is_curve_feature = feature_row.is_some_and(|feat| {
                matches!(
                    feat.definition(),
                    oblikovati_model::feature::part::PartFeatureDefinition::Surfacing(def)
                        if matches!(
                            def.operation(),
                            oblikovati_model::feature::surfacing_feature::SurfacingOperation::Curve3D { .. }
                        )
                )
            });
            let curve = faces == 0 || is_curve_feature;
            let surface = !curve && body.is_surface();
            let bucket = if curve {
                2
            } else if surface {
                1
            } else {
                0
            };
            let count = &mut counts[bucket];
            let index = *count;
            *count += 1;
            let (name, _) = files
                .body_display_metadata(document, &key)
                .map_err(|cause| cause.to_string())?;
            let repair_name = feature_row.and_then(|feat| match feat.definition() {
                oblikovati_model::feature::part::PartFeatureDefinition::RepairBodies(def) => {
                    Some(def.effective_body_name().to_owned())
                }
                _ => None,
            });
            let default_prefix = if curve {
                "Crv"
            } else if surface {
                "Srf"
            } else {
                "Solid"
            };
            rows.push(BodyRow {
                feature,
                faces,
                name: repair_name.unwrap_or_else(|| {
                    name.map_or_else(|| format!("{default_prefix}{}", index + 1), Into::into)
                }),
                key,
                index: api_count("body index", index)?,
                surface,
                curve,
            });
        }
        Ok(rows)
    }
    pub(crate) fn sketch_cut_positive_sides<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
    ) -> Vec<oblikovati_model::document_sketch::DocumentSketchId> {
        let mut positive = Vec::new();
        let workspace = files.workspace();
        let Ok(session) = workspace.session(document) else {
            return positive;
        };
        let Ok(identity) = workspace.identity(document) else {
            return positive;
        };
        let Ok(evaluated) = self.current(session) else {
            return positive;
        };
        let solids: Vec<_> = evaluated
            .ordered_body_outputs()
            .filter(|(_, body)| !body.is_surface())
            .collect();
        if solids.len() != 1 {
            return positive;
        }
        let body = solids[0].1;
        let Ok(centroid) = body.centroid(session.history(), identity.internal_name) else {
            return positive;
        };
        let datums = evaluated.datum_evaluation();
        let snapshot = session.snapshot();
        let Ok(frames) = snapshot.bind_sketch_frames(&datums) else {
            return positive;
        };
        for sketch in snapshot.sketches.sketches() {
            let Ok(plane) = frames.resolve(sketch.id()) else {
                continue;
            };
            let origin = plane.recipe().origin;
            let normal = plane.normal();
            let signed = (centroid[0] - origin[0]) * normal[0]
                + (centroid[1] - origin[1]) * normal[1]
                + (centroid[2] - origin[2]) * normal[2];
            if signed > 1e-6 {
                positive.push(sketch.id());
            }
        }
        positive
    }
}
#[allow(clippy::too_many_arguments)]
fn native_body_info<O: TransactionObserver>(
    session: &DocumentSession<O>,
    guid: DocumentGuid,
    index: usize,
    feature_id: oblikovati_model::feature::FeatureId,
    default_name: String,
    body: &NamedSolid,
    encoded: &[u8],
    topology: &oblikovati_martensite::PrismTopologySummary,
) -> Result<BodyInfo, String> {
    let history = session.history();
    let key = body_reference_text(encoded);
    let reference = AssignmentReference::new(&key, vec![])?;
    let snapshot = session.snapshot();
    let material_id = snapshot
        .assets
        .assignments
        .effective_material_id(&reference)
        .unwrap_or_default()
        .into();
    let feature_name = snapshot
        .work_geometry
        .get(feature_id)
        .map(|feat| feat.name().to_owned())
        .unwrap_or_default();
    let face_keys: Vec<String> = body
        .face_reference_keys(history, guid)
        .unwrap_or_default()
        .into_iter()
        .filter(|k| {
            oblikovati_model::identity::ReferenceEnvelope::decode(k).is_ok_and(|e| e.kind == 1)
        })
        .map(|k| body_reference_text(&k))
        .collect();
    let edge_keys: Vec<String> = body
        .subentity_reference_keys(history, guid)
        .unwrap_or_default()
        .into_iter()
        .filter(|k| {
            oblikovati_model::identity::ReferenceEnvelope::decode(k).is_ok_and(|e| e.kind == 2)
        })
        .map(|k| body_reference_text(&k))
        .collect();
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
    let mut info = topology_info(topology)?;
    info.solid = solid;
    info.index = api_count("body index", index)?;
    info.name = default_name;
    info.visible = session.body_visible(&key);
    info.key = key;
    info.material_id = material_id;
    info.feature_id = feature_id.0;
    info.feature_name = feature_name;
    info.kind = kind.into();
    info.face_keys = (!face_keys.is_empty()).then_some(face_keys);
    info.edge_keys = (!edge_keys.is_empty()).then_some(edge_keys);
    Ok(info)
}
fn topology_info(
    topology: &oblikovati_martensite::PrismTopologySummary,
) -> Result<BodyInfo, String> {
    Ok(BodyInfo {
        solid: topology.solid,
        visible: true,
        faces: api_count("faces", topology.faces)?,
        edges: api_count("edges", topology.edges)?,
        vertices: api_count("vertices", topology.vertices)?,
        shells: api_count("shells", topology.shells)?,
        wires: api_count("wires", topology.wires)?,
        ..Default::default()
    })
}
fn api_count(label: &str, count: usize) -> Result<i64, String> {
    i64::try_from(count).map_err(|_| {
        format!("body {label} {count}: expected a nonnegative signed 64-bit API count")
    })
}

fn with_display_metadata<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    document: u64,
    mut info: BodyInfo,
) -> Result<BodyInfo, String> {
    let (name, style) = files
        .body_display_metadata(document, &info.key)
        .map_err(|cause| cause.to_string())?;
    if let Some(name) = name {
        info.name = name.into();
    }
    info.style = style.unwrap_or_default().into();
    Ok(info)
}

pub(super) fn body_reference_text(encoded: &[u8]) -> String {
    encoded.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::DOCUMENT_PART;
    use oblikovati_model::{
        feature::surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
        history::DocumentSnapshot,
        identity::{GuidSource, IdentityRegistration, IdentityTransitionError},
        surfacing::NurbsCurve3D,
    };
    use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
    use oblikovati_session::files::FileWorkspace;
    use std::path::Path;

    struct SilentObserver;
    impl TransactionObserver for SilentObserver {
        fn before(
            &mut self,
            _: &oblikovati_api::wire::TransactionEventPayload,
            _: &DocumentSnapshot,
        ) -> Result<(), String> {
            Ok(())
        }
        fn after(
            &mut self,
            _: &oblikovati_api::wire::TransactionEventPayload,
            _: &DocumentSnapshot,
        ) {
        }
        fn changed(&mut self, _: u64, _: u64) {}
    }
    impl WorkspaceObserver for SilentObserver {
        fn interest_client_present(&self, _: &str) -> bool {
            false
        }
        fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
        fn created(&mut self, _: u64, _: IdentityRegistration) {}
        fn opened(&mut self, _: u64, _: IdentityRegistration) {}
        fn activated(&mut self, _: u64) {}
        fn closed(&mut self, _: u64, _: Option<u64>) {}
        fn saved(&mut self, _: u64) {}
        fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
        fn before_open(&mut self, _: &Path) -> Result<(), String> {
            Ok(())
        }
        fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
            Ok(())
        }
        fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
            Ok(())
        }
    }

    struct SeqGuids(u64);
    impl GuidSource for SeqGuids {
        fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
            self.0 += 1;
            Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
                .parse()
                .expect("guid"))
        }
    }

    #[test]
    fn g7_body_infos_includes_surface_bodies_in_unified_index_space() {
        let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
        let mut guids = SeqGuids(0);
        let raw = format!("schemaVersion: 2\ndocumentType: {}\n", DOCUMENT_PART.0);
        let pkg = DocumentPackage::decode(raw.as_bytes()).expect("package");
        let doc = files
            .create(
                Path::new("/fixtures/g7_surface.opd"),
                pkg,
                SilentObserver,
                "test",
                &mut guids,
            )
            .expect("create")
            .session_id;
        let c0 = NurbsCurve3D::line([0.0, 0.0, 0.0], [4.0, 0.0, 0.0]);
        let c1 = NurbsCurve3D::line([0.0, 4.0, 0.0], [4.0, 4.0, 0.0]);
        let def = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
            sections: vec![c0, c1],
            options: None,
        })
        .expect("skin def");
        files
            .commands(doc)
            .expect("commands")
            .run("Add Skin Surface", |snapshot, ids| -> Result<(), String> {
                snapshot
                    .create_surfacing_feature("Skin1", def, ids)
                    .map_err(|e| e.to_string())?;
                Ok(())
            })
            .expect("add skin");
        let mut scenes = DesktopPartScenes::default();
        scenes.ensure_current(&mut files, doc).expect("evaluate");
        let infos = scenes.body_infos(&files, doc).expect("body_infos");
        assert_eq!(infos.len(), 1, "surface body must not be filtered out");
        assert_eq!(infos[0].index, 0);
        assert_eq!(infos[0].name, "Srf1");
        assert!(!infos[0].solid);
        assert!(infos[0].faces >= 1);
    }
}
