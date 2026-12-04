// SPDX-License-Identifier: GPL-2.0-only
//! Shared Oblikovati automation/session/fixture harness and geometry builders for
//! M49 Wave 10-C Surfaces, Fillets, Blends, Flanges & Shells BDD scenarios
//! (#4251, #4252, #4253, #4254, #4261).

use oblikovati_api::{client::Caller, wire::*};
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
    surfacing::{
        NurbsCurve3D,
        primary_surfaces::{NurbsSurfacePatch, primitive_cube_bicubic, primitive_plane},
    },
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::{Serialize, de::DeserializeOwned};
use std::f64::consts::TAU;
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
                if let Ok(curve) =
                    NurbsCurve3D::from_explicit(bs.degree as usize, cps, weights, bs.knots.clone())
                {
                    curves.push(curve);
                }
            }
        }
        for face in &body.faces {
            if let Some(ref bs) = face.surface.bspline
                && let Ok(patch) = NurbsSurfacePatch::from_bspline_surface_model(bs)
            {
                patches.push(patch);
            }
        }
    }
    (curves, patches)
}

pub(super) fn make_flat_patch(origin: [f64; 3], width: f64, height: f64) -> NurbsSurfacePatch {
    primitive_plane(origin, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], width, height)
        .expect("flat planar patch")
}

pub(super) fn make_bicubic_patch(
    origin: [f64; 3],
    width: f64,
    height: f64,
    z_bump: f64,
) -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        let u = iu as f64 / 3.0;
        for (iv, pt) in row.iter_mut().enumerate() {
            let v = iv as f64 / 3.0;
            let bump = if (1..=2).contains(&iu) && (1..=2).contains(&iv) {
                z_bump
            } else {
                0.0
            };
            *pt = [
                origin[0] + u * width,
                origin[1] + v * height,
                origin[2] + bump,
            ];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("bicubic patch")
}

pub(super) fn make_box_patches(center: [f64; 3], size: f64) -> Vec<NurbsSurfacePatch> {
    primitive_cube_bicubic(center, size).expect("bicubic cube patches")
}

pub(super) fn make_circle_curve(center: [f64; 3], radius: f64, samples: usize) -> NurbsCurve3D {
    let n = samples.max(8);
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let theta = TAU * (i as f64) / (n as f64);
        pts.push([
            center[0] + radius * theta.cos(),
            center[1] + radius * theta.sin(),
            center[2],
        ]);
    }
    NurbsCurve3D::interpolate_edit_points(3, &pts).expect("closed circle curve")
}

pub(super) fn make_square_curve(center: [f64; 3], half: f64) -> NurbsCurve3D {
    let [cx, cy, cz] = center;
    let pts = vec![
        [cx - half, cy - half, cz],
        [cx + half, cy - half, cz],
        [cx + half, cy + half, cz],
        [cx - half, cy + half, cz],
        [cx - half, cy - half, cz],
    ];
    let knots = vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0];
    NurbsCurve3D::from_explicit(1, pts, None, knots).expect("closed square polyline")
}

pub(super) fn make_line_curve(a: [f64; 3], b: [f64; 3]) -> NurbsCurve3D {
    let pts = vec![
        a,
        [
            a[0] + (b[0] - a[0]) / 3.0,
            a[1] + (b[1] - a[1]) / 3.0,
            a[2] + (b[2] - a[2]) / 3.0,
        ],
        [
            a[0] + 2.0 * (b[0] - a[0]) / 3.0,
            a[1] + 2.0 * (b[1] - a[1]) / 3.0,
            a[2] + 2.0 * (b[2] - a[2]) / 3.0,
        ],
        b,
    ];
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsCurve3D::from_explicit(3, pts, None, knots).expect("cubic line curve")
}

pub(super) fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub(super) fn patch_bbox(patch: &NurbsSurfacePatch) -> ([f64; 3], [f64; 3]) {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for i in 0..=8 {
        let u = i as f64 / 8.0;
        for j in 0..=8 {
            let v = j as f64 / 8.0;
            let p = patch.eval(u, v);
            for k in 0..3 {
                min[k] = min[k].min(p[k]);
                max[k] = max[k].max(p[k]);
            }
        }
    }
    (min, max)
}

use crate::files::{MemoryDocumentFiles as HeadMemFiles, OwnerThreadGuids};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiAdvancedSurfacingState, GuiSurfacingToolKind};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;

#[derive(Clone)]
pub(super) struct SurfacesExtWake;
impl DispatchWakeup for SurfacesExtWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type SurfacesExtDesktopOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    HeadMemFiles,
    OwnerThreadGuids,
    DesktopObservations,
    SurfacesExtWake,
>;

pub(super) fn new_desktop_owner() -> SurfacesExtDesktopOwner {
    let obs = DesktopObservations::default();
    let ws = FileWorkspace::new(obs.clone(), HeadMemFiles::default());
    DesktopOwner::new(
        ws,
        OwnerThreadGuids::default(),
        obs,
        "test".into(),
        SurfacesExtWake,
        DesktopDispatchOptions::default(),
    )
}

pub(super) fn ensure_owner_part(owner: &mut SurfacesExtDesktopOwner) {
    if owner.documents().workspace().active_document().is_none() {
        owner.create_part_document().expect("create owner part");
    }
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(true))
        .expect("enable class-A workspace");
}

pub(super) fn owner_surfacing_state(
    owner: &mut SurfacesExtDesktopOwner,
) -> GuiAdvancedSurfacingState {
    owner
        .gui_command_state()
        .expect("gui_command_state")
        .advanced_surfacing
}

pub(super) fn owner_start_tool(
    owner: &mut SurfacesExtDesktopOwner,
    open_action: GuiAdvancedSurfacingAction,
    expected: GuiSurfacingToolKind,
) {
    ensure_owner_part(owner);
    owner
        .advanced_surfacing_action_from_gui(open_action)
        .expect("open surfacing tool via GUI action");
    assert_eq!(
        owner_surfacing_state(owner).active_surfacing_tool,
        Some(expected)
    );
}

pub(super) fn owner_commit_tool(
    owner: &mut SurfacesExtDesktopOwner,
    open_action: GuiAdvancedSurfacingAction,
    params: &[(&str, f64)],
) -> String {
    ensure_owner_part(owner);
    owner
        .advanced_surfacing_action_from_gui(open_action)
        .expect("open surfacing tool");
    for &(key, value) in params {
        owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                key: key.to_string(),
                value,
            })
            .expect("set surfacing tool param");
    }
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSurfacingPickMode(false))
        .expect("disable pick mode");
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::AcceptSurfacingTool)
        .expect("accept surfacing tool");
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
        .rev()
        .find(|f| matches!(f.definition(), PartFeatureDefinition::Surfacing(_)))
        .map(|f| f.name().to_string())
        .expect("committed surfacing feature")
}

pub(super) fn owner_surfacing_ops(
    owner: &SurfacesExtDesktopOwner,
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
