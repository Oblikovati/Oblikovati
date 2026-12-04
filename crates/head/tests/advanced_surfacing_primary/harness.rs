// SPDX-License-Identifier: GPL-2.0-only
//! Shared Oblikovati automation/session/fixture harness for Primary Surfaces BDD scenarios
//! (Milestone M49 Step 8B, #4251, #4261).

use oblikovati_api::{client::Caller, json::JsonValue, wire::*};
use oblikovati_automation::{
    DocumentObserverFactory, ExtrudeRegionAccess, FileHost, decode_wire_arguments,
    encode_wire_reply,
};
use oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
    certified_sketch_regions_with_datums, certified_sketch_regions_with_policy,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId, part::PartFeatureDefinition, sketch_prism::SketchPrismSelection,
        work_geometry::WorkGeometryEvaluation,
    },
    history::{DocumentSnapshot, SnapshotReplay},
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
    surfacing::{NurbsCurve3D, primary_surfaces::NurbsSurfacePatch},
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::{Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct SilentObserver;

impl TransactionObserver for SilentObserver {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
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

#[derive(Default)]
pub(super) struct SilentFactory;

impl DocumentObserverFactory for SilentFactory {
    type Observer = SilentObserver;
    fn create(&mut self) -> Result<Self::Observer, String> {
        Ok(SilentObserver)
    }
}

pub(super) struct TestGuids(pub u64);

impl GuidSource for TestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

#[derive(Clone, Copy)]
pub(super) struct TestExtrudeAccess(pub PrismResolutionPolicy);

impl ExtrudeRegionAccess for TestExtrudeAccess {
    fn region(
        &self,
        snapshot: &DocumentSnapshot,
        sketch: DocumentSketchId,
        index: usize,
    ) -> Result<SketchPrismSelection, String> {
        let regions = certified_sketch_regions_with_policy(snapshot, sketch, self.0)
            .map_err(|cause| cause.to_string())?;
        Ok(regions
            .get(index)
            .ok_or_else(|| format!("profile {index} out of range"))?
            .selection())
    }

    fn region_with_datums(
        &self,
        snapshot: &DocumentSnapshot,
        sketch: DocumentSketchId,
        index: usize,
        datums: &WorkGeometryEvaluation,
    ) -> Result<SketchPrismSelection, String> {
        let regions = certified_sketch_regions_with_datums(snapshot, sketch, self.0, datums)
            .map_err(|cause| cause.to_string())?;
        Ok(regions
            .get(index)
            .ok_or_else(|| format!("profile {index} out of range"))?
            .selection())
    }

    fn validate(
        &self,
        candidate: &DocumentSnapshot,
        document: DocumentGuid,
        feature: FeatureId,
    ) -> Result<usize, String> {
        let replay = SnapshotReplay::new(candidate).map_err(|cause| cause.to_string())?;
        let mut backend =
            CertifiedNamedSolidEvaluator::with_policy(replay.history(), document, self.0);
        let result = backend
            .evaluate_private_candidate(candidate)
            .map_err(|cause| cause.to_string())?;
        if result.body(feature).is_none() {
            return Err("expected certified body".into());
        }
        Ok(result.ordered_bodies().count())
    }

    fn replay_policy(&self) -> Option<PrismResolutionPolicy> {
        Some(self.0)
    }
}

pub(super) type TestFiles = FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>;
pub(super) type TestHost<'a> = FileHost<'a, SilentObserver, SilentObserver, MemoryDocumentFiles>;

pub(super) fn default_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1e-9,
            sew: 1e-4,
            angular: 1e-9,
            display_chordal: 1e-3,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
        reference_size: 1.0,
        minimum_size: 1e-9,
    }
}

pub(super) fn wire_call<A: Serialize, R: DeserializeOwned + Default>(
    host: &TestHost<'_>,
    method: &str,
    args: &A,
) -> Result<R, oblikovati_api::Error> {
    let encoded = encode_wire_reply(args).map_err(|err| oblikovati_api::Error(err.to_string()))?;
    let reply = host.call(method, &encoded)?;
    decode_wire_arguments(method, &reply)
}

pub(super) fn create_doc(host: &TestHost<'_>, doc_type: &str, name: &str) -> u64 {
    let created: DocumentInfo = wire_call(
        host,
        METHOD_DOCUMENTS_CREATE,
        &CreateDocumentArgs {
            type_: doc_type.into(),
            name: name.into(),
            sub_type: String::new(),
        },
    )
    .expect("create document");
    created.id
}

pub(super) fn add_feature(host: &TestHost<'_>, kind: &str, args: serde_json::Value) {
    let encoded = serde_json::to_string(&args).unwrap();
    let _: serde_json::Value = wire_call(
        host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: kind.into(),
            args: JsonValue::parse(&encoded).unwrap(),
        },
    )
    .unwrap_or_else(|e| panic!("features.add({kind}) failed: {e}"));
}

pub(super) fn assert_healthy(host: &TestHost<'_>) {
    let health: ModelHealthResult =
        wire_call(host, METHOD_ANALYSIS_MODEL_HEALTH, &ModelHealthArgs {}).unwrap();
    assert_eq!(health.overall, "ok", "unhealthy: {:?}", health.unhealthy);
    assert_eq!(health.sick_count, 0);
}

pub(super) fn bdd_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("OBK_BDD_ROOT") {
        let path = PathBuf::from(root);
        assert!(
            path.is_dir(),
            "OBK_BDD_ROOT is set, but {} is not a directory",
            path.display()
        );
        return Some(path);
    }
    let fallback = PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios");
    fallback.is_dir().then_some(fallback)
}

/// Extract all `NurbsCurve3D` edges and `NurbsSurfacePatch` faces from the `NonParametricBase`
/// features of an opened fixture snapshot.
pub(super) fn extract_fixture_geometry(
    snapshot: &DocumentSnapshot,
) -> (Vec<NurbsCurve3D>, Vec<NurbsSurfacePatch>) {
    let mut curves = Vec::new();
    let mut patches = Vec::new();
    for feat in snapshot.work_geometry.features() {
        let PartFeatureDefinition::NonParametricBase(base) = feat.definition() else {
            continue;
        };
        let body = base.body_definition();
        for edge in &body.edges {
            if let Some(ref bs) = edge.curve.bspline {
                let cps: Vec<[f64; 3]> = bs.poles.iter().map(|p| [p.x, p.y, p.z]).collect();
                let weights = bs.weights.clone().filter(|w| !w.is_empty());
                let curve =
                    NurbsCurve3D::from_explicit(bs.degree as usize, cps, weights, bs.knots.clone())
                        .expect("valid bspline curve in fixture");
                curves.push(curve);
            }
        }
        for face in &body.faces {
            if let Some(ref bs) = face.surface.bspline {
                let patch = NurbsSurfacePatch::from_bspline_surface_model(bs)
                    .expect("valid bspline surface in fixture");
                patches.push(patch);
            }
        }
    }
    (curves, patches)
}

pub(super) fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub(super) fn assert_pt_near(actual: [f64; 3], expected: [f64; 3], tol: f64, label: &str) {
    let d = dist3(actual, expected);
    assert!(
        d <= tol,
        "{label}: expected {expected:?} ± {tol}, got {actual:?} (dist {d:.3e})"
    );
}

/// Elevate a `NurbsSurfacePatch` to at least `(min_u_deg, min_v_deg)` via exact Greville
/// interpolation on its existing parameter domain (used when elevating a cubic patch to
/// quintic for G2 alignment).
pub(super) fn elevate_patch_degree(
    patch: &NurbsSurfacePatch,
    target_u_deg: usize,
    target_v_deg: usize,
) -> NurbsSurfacePatch {
    let u_deg = patch.u_degree.max(target_u_deg);
    let v_deg = patch.v_degree.max(target_v_deg);
    if u_deg == patch.u_degree && v_deg == patch.v_degree {
        return patch.clone();
    }
    let nu = (u_deg + 1).max(patch.poles_u());
    let nv = (v_deg + 1).max(patch.poles_v());
    let u_knots = clamped_uniform_knots(nu, u_deg);
    let v_knots = clamped_uniform_knots(nv, v_deg);
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let xi: Vec<f64> = (0..nu).map(|i| i as f64 / (nu - 1) as f64).collect();
    let eta: Vec<f64> = (0..nv).map(|j| j as f64 / (nv - 1) as f64).collect();
    let mut samples = vec![vec![[0.0; 3]; nv]; nu];
    for (i, &u) in xi.iter().enumerate() {
        for (j, &v) in eta.iter().enumerate() {
            samples[i][j] = patch.eval(u0 + u * (u1 - u0), v0 + v * (v1 - v0));
        }
    }
    // Interpolate along U then V via NurbsCurve3D::interpolate_edit_points.
    let mut u_solved = vec![vec![[0.0; 3]; nv]; nu];
    for j in 0..nv {
        let col: Vec<[f64; 3]> = (0..nu).map(|i| samples[i][j]).collect();
        let c = NurbsCurve3D::interpolate_edit_points(u_deg, &col).expect("interp U");
        for (row, &cp) in u_solved.iter_mut().zip(&c.control_points) {
            row[j] = cp;
        }
    }
    let mut grid = vec![vec![[0.0; 3]; nv]; nu];
    let mut final_u_knots = u_knots;
    let mut final_v_knots = v_knots;
    if let Ok(c0) = NurbsCurve3D::interpolate_edit_points(
        u_deg,
        &(0..nu).map(|i| samples[i][0]).collect::<Vec<_>>(),
    ) {
        final_u_knots = c0.knots;
    }
    for i in 0..nu {
        let c = NurbsCurve3D::interpolate_edit_points(v_deg, &u_solved[i]).expect("interp V");
        final_v_knots = c.knots;
        grid[i] = c.control_points;
    }
    NurbsSurfacePatch::new(u_deg, v_deg, final_u_knots, final_v_knots, grid, None)
        .expect("elevated patch")
}

fn clamped_uniform_knots(n: usize, p: usize) -> Vec<f64> {
    let mut knots = vec![0.0; p + 1];
    let internal = n.saturating_sub(p + 1);
    for i in 1..=internal {
        knots.push(i as f64 / (internal + 1) as f64);
    }
    knots.extend(std::iter::repeat_n(1.0, p + 1));
    knots
}

use crate::files::{MemoryDocumentFiles as HeadMemFiles, OwnerThreadGuids};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiAdvancedSurfacingState, GuiSurfacingToolKind};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;

#[derive(Clone)]
pub(super) struct PrimaryWake;

impl DispatchWakeup for PrimaryWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type PrimaryDesktopOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    HeadMemFiles,
    OwnerThreadGuids,
    DesktopObservations,
    PrimaryWake,
>;

pub(super) fn new_desktop_owner() -> PrimaryDesktopOwner {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), HeadMemFiles::default());
    DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        PrimaryWake,
        DesktopDispatchOptions::default(),
    )
}

pub(super) fn ensure_owner_part(owner: &mut PrimaryDesktopOwner) {
    if owner.documents().workspace().active_document().is_none() {
        owner
            .create_part_document()
            .expect("create owner part document");
    }
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(true))
        .expect("enable class-A workspace on owner");
}

pub(super) fn owner_surfacing_state(owner: &mut PrimaryDesktopOwner) -> GuiAdvancedSurfacingState {
    owner
        .gui_command_state()
        .expect("gui_command_state")
        .advanced_surfacing
}

pub(super) fn owner_start_tool(
    owner: &mut PrimaryDesktopOwner,
    open_action: GuiAdvancedSurfacingAction,
    expected: GuiSurfacingToolKind,
) {
    ensure_owner_part(owner);
    owner
        .advanced_surfacing_action_from_gui(open_action)
        .expect("open surfacing tool via GUI action");
    let state = owner_surfacing_state(owner);
    assert_eq!(
        state.active_surfacing_tool,
        Some(expected),
        "expected active tool {expected:?}"
    );
}

pub(super) fn owner_commit_tool(
    owner: &mut PrimaryDesktopOwner,
    open_action: Option<GuiAdvancedSurfacingAction>,
    params: &[(&str, f64)],
) -> Result<String, String> {
    ensure_owner_part(owner);
    if let Some(action) = open_action {
        owner.advanced_surfacing_action_from_gui(action)?;
    }
    for &(key, value) in params {
        owner.advanced_surfacing_action_from_gui(
            GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                key: key.to_string(),
                value,
            },
        )?;
    }
    owner.advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSurfacingPickMode(
        false,
    ))?;
    owner.advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::AcceptSurfacingTool)?;
    let doc_id = owner.documents().workspace().active_document().unwrap();
    let name = owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .rev()
        .find(|f| matches!(f.definition(), PartFeatureDefinition::Surfacing(_)))
        .map(|f| f.name().to_string())
        .ok_or_else(|| "no committed surfacing feature found".to_string())?;
    Ok(name)
}

pub(super) fn owner_surfacing_ops(
    owner: &PrimaryDesktopOwner,
) -> Vec<(String, SurfacingOperation)> {
    let Some(doc_id) = owner.documents().workspace().active_document() else {
        return Vec::new();
    };
    owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .filter_map(|f| match f.definition() {
            PartFeatureDefinition::Surfacing(def) => {
                Some((f.name().to_string(), def.operation().clone()))
            }
            _ => None,
        })
        .collect()
}
