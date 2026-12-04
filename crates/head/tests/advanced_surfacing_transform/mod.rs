// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for ALL 23 Transform, Pivot, Symmetry & Deform features
//! (70 scenarios — M49 Wave 10-E; Refs #4249, #4259, #4261).

mod harness;
mod options;
mod steps_arrays;
mod steps_basic_transforms;
mod steps_deform_rigs;
mod steps_pivot_place;
mod steps_proportional;
mod steps_scale_zero;
mod steps_symmetry_fillet;

use crate::files::MemoryDocumentFiles;
use cucumber::{World as _, WriterExt as _, given, writer, writer::Stats as _};
use harness::{TransformOwner, new_part_owner, open_disposable_fixture, resolve_feature_path};
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use oblikovati_model::feature::non_parametric_base::{BrepBodyModel, BsplineCurveModel};
use oblikovati_model::surfacing::ContinuityOrder;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::cv_edit::{CvMoveMode, ProportionalFalloff};
use oblikovati_model::surfacing::locators::LocatorRegistry;
use oblikovati_model::surfacing::pivot::ObjectPivot;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::symmetry::SymmetryPlane;
use options::{DirectStartToolState, ToolOptionPanelSpec};
use steps_arrays::ArrayInstance;

#[derive(cucumber::World)]
struct TransformSymDeformWorld {
    owner: TransformOwner,
    pub files: MemoryDocumentFiles,
    pub patches: Vec<NurbsSurfacePatch>,
    pub curves: Vec<NurbsCurve3D>,
    pub bodies: Vec<BrepBodyModel>,

    // Option windows & direct-start tools
    pub active_panel: Option<ToolOptionPanelSpec>,
    pub direct_tool: Option<DirectStartToolState>,
    pub open_floating_toolboxes: Vec<String>,

    // Core transform / pivot / curve / CV state
    pub original_body: Option<BrepBodyModel>,
    pub active_body: Option<BrepBodyModel>,
    pub original_curve: Option<BsplineCurveModel>,
    pub active_curve: Option<BsplineCurveModel>,
    pub pivot: ObjectPivot,
    pub picked_cvs: Vec<(usize, usize)>,
    pub point_pos_mm: [f64; 3],
    pub current_translation: [f64; 3],
    pub current_rotation_deg: [f64; 3],
    pub current_scale: [f64; 3],
    pub drag_start_mm: f64,
    pub manipulator_reported_angle_deg: Option<f64>,
    pub last_error: Option<String>,

    // Place tool & Transform Curve state
    pub place_source_pts: [[f64; 3]; 3],
    pub place_target_pts: [[f64; 3]; 3],
    pub place_result_pts: [[f64; 3]; 3],
    pub profile_curve: Option<NurbsCurve3D>,
    pub transformed_profile: Option<NurbsCurve3D>,
    pub rail_a_pt: [f64; 3],
    pub rail_b_pt: [f64; 3],

    // Move Locator state
    pub locators: LocatorRegistry,
    pub locator_id: Option<String>,
    pub locator_label_offset_cm: [f64; 3],

    // Array state
    pub array_instances: Vec<ArrayInstance>,
    pub radial_count: usize,
    pub radial_sweep_deg: f64,
    pub path_curve: Option<NurbsCurve3D>,
    pub target_panel: Option<NurbsSurfacePatch>,
    pub trim_hole_uv: Option<([f64; 2], f64)>,

    // Proportional CV, Symmetry & Symmetric Fillet state
    pub cv_move_mode: CvMoveMode,
    pub prop_falloff: ProportionalFalloff,
    pub prop_radius_cm: f64,
    pub primary_cv: (usize, usize),
    pub cv_row_z_before: Vec<f64>,
    pub cv_row_z: Vec<f64>,
    pub sym_plane: SymmetryPlane,
    pub sym_project_for_position: bool,
    pub fillet_patch: Option<NurbsSurfacePatch>,
    pub fillet_side1_order: ContinuityOrder,
    pub fillet_side2_order: ContinuityOrder,

    // Deformation rigs state
    pub badge_bottom: Option<NurbsSurfacePatch>,
    pub badge_top: Option<NurbsSurfacePatch>,
    pub conformed_bottom: Option<NurbsSurfacePatch>,
    pub conformed_top: Option<NurbsSurfacePatch>,
    pub rig_exists: bool,
    pub twist_original: Option<NurbsSurfacePatch>,
    pub twist_current: Option<NurbsSurfacePatch>,
    pub twist_uniform_deg: f64,
}

impl std::fmt::Debug for TransformSymDeformWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TransformSymDeformWorld")
            .field("patches", &self.patches.len())
            .field("bodies", &self.bodies.len())
            .field("array_instances", &self.array_instances.len())
            .field("rig_exists", &self.rig_exists)
            .finish()
    }
}

impl Default for TransformSymDeformWorld {
    fn default() -> Self {
        let (owner, files) = new_part_owner();
        Self {
            owner,
            files,
            patches: Vec::new(),
            curves: Vec::new(),
            bodies: Vec::new(),
            active_panel: None,
            direct_tool: None,
            open_floating_toolboxes: Vec::new(),
            original_body: None,
            active_body: None,
            original_curve: None,
            active_curve: None,
            pivot: ObjectPivot::default(),
            picked_cvs: Vec::new(),
            point_pos_mm: [0.0; 3],
            current_translation: [0.0; 3],
            current_rotation_deg: [0.0; 3],
            current_scale: [1.0; 3],
            drag_start_mm: 10.0,
            manipulator_reported_angle_deg: None,
            last_error: None,
            place_source_pts: [[0.0; 3]; 3],
            place_target_pts: [[0.0; 3]; 3],
            place_result_pts: [[0.0; 3]; 3],
            profile_curve: None,
            transformed_profile: None,
            rail_a_pt: [0.0; 3],
            rail_b_pt: [0.0; 3],
            locators: LocatorRegistry::new(),
            locator_id: None,
            locator_label_offset_cm: [0.0; 3],
            array_instances: Vec::new(),
            radial_count: 0,
            radial_sweep_deg: 360.0,
            path_curve: None,
            target_panel: None,
            trim_hole_uv: None,
            cv_move_mode: CvMoveMode::Xyz,
            prop_falloff: ProportionalFalloff::Linear,
            prop_radius_cm: 3.0,
            primary_cv: (0, 0),
            cv_row_z_before: Vec::new(),
            cv_row_z: Vec::new(),
            sym_plane: SymmetryPlane::world_xz(),
            sym_project_for_position: true,
            fillet_patch: None,
            fillet_side1_order: ContinuityOrder::G1Tangent,
            fillet_side2_order: ContinuityOrder::G1Tangent,
            badge_bottom: None,
            badge_top: None,
            conformed_bottom: None,
            conformed_top: None,
            rig_exists: false,
            twist_original: None,
            twist_current: None,
            twist_uniform_deg: 0.0,
        }
    }
}

impl TransformSymDeformWorld {
    pub(super) fn load_fixture(&mut self, rel_fixture_path: &str) {
        let loaded = open_disposable_fixture(&mut self.owner, &self.files, rel_fixture_path);
        self.patches = loaded.patches;
        self.curves = loaded.curves;
        self.bodies = loaded.bodies;
    }
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_class_a_workspace(world: &mut TransformSymDeformWorld) {
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(
                true
            ))
            .expect("enable class-A surfacing workspace")
    );
    let state = world.owner.gui_command_state().expect("gui command state");
    assert!(state.advanced_surfacing.workspace_enabled);
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut TransformSymDeformWorld) {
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
    let _history_len = session.snapshot().work_geometry.features().len();
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut TransformSymDeformWorld) {
    assert_eq!(world.owner.active_surfacing_tool(), None);
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut TransformSymDeformWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection");
}

fn run_feature_suite(rel_feature: &str, expected_scenarios: usize) {
    let Some(feature_path) = resolve_feature_path(rel_feature) else {
        eprintln!("skipping {rel_feature}: set OBK_BDD_ROOT to MCAD-Scenarios checkout");
        return;
    };
    let name = rel_feature.to_string();
    std::thread::Builder::new()
        .name(format!("bdd-{name}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let result = futures::executor::block_on(
                TransformSymDeformWorld::cucumber()
                    .max_concurrent_scenarios(1)
                    .with_writer(writer::Basic::stdout().summarized().normalized())
                    .with_default_cli()
                    .fail_on_skipped_with(|_, _, _| true)
                    .run(feature_path),
            );
            assert_eq!(
                result.failed_steps(),
                0,
                "expected 0 failed steps in {name}"
            );
            assert_eq!(
                result.skipped_steps(),
                0,
                "expected 0 skipped steps in {name}"
            );
            assert!(
                result.passed_steps() >= expected_scenarios * 5,
                "expected >= {} passed steps in {name}, got {}",
                expected_scenarios * 5,
                result.passed_steps()
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

macro_rules! bdd_feature_test {
    ($fn_name:ident, $rel:literal, $scenarios:literal) => {
        #[test]
        fn $fn_name() {
            run_feature_suite(concat!("features/advanced-surfacing/", $rel), $scenarios);
        }
    };
}

bdd_feature_test!(array_objects_bdd, "array-objects/array-objects.feature", 3);
bdd_feature_test!(center_pivot_bdd, "center-pivot/center-pivot.feature", 3);
bdd_feature_test!(conform_rig_bdd, "conform-rig/conform-rig.feature", 3);
bdd_feature_test!(
    cv_proportional_modification_bdd,
    "cv-proportional-modification/cv-proportional-modification.feature",
    3
);
bdd_feature_test!(move_locator_bdd, "move-locator/move-locator.feature", 3);
bdd_feature_test!(
    move_transform_bdd,
    "move-transform/move-transform.feature",
    5
);
bdd_feature_test!(path_array_bdd, "path-array/path-array.feature", 3);
bdd_feature_test!(place_tool_bdd, "place-tool/place-tool.feature", 3);
bdd_feature_test!(
    rotate_transform_bdd,
    "rotate-transform/rotate-transform.feature",
    3
);
bdd_feature_test!(
    rotational_scale_bdd,
    "rotational-scale/rotational-scale.feature",
    3
);
bdd_feature_test!(
    scale_non_proportional_bdd,
    "scale-non-proportional/scale-non-proportional.feature",
    3
);
bdd_feature_test!(scale_uniform_bdd, "scale-uniform/scale-uniform.feature", 2);
bdd_feature_test!(
    set_local_axes_bdd,
    "set-local-axes/set-local-axes.feature",
    3
);
bdd_feature_test!(set_pivot_bdd, "set-pivot/set-pivot.feature", 3);
bdd_feature_test!(
    soft_proportional_modification_bdd,
    "soft-proportional-modification/soft-proportional-modification.feature",
    3
);
bdd_feature_test!(surface_array_bdd, "surface-array/surface-array.feature", 3);
bdd_feature_test!(
    symmetric_fillet_bdd,
    "symmetric-fillet/symmetric-fillet.feature",
    3
);
bdd_feature_test!(
    symmetry_plane_align_bdd,
    "symmetry-plane-align/symmetry-plane-align.feature",
    3
);
bdd_feature_test!(
    transform_curve_bdd,
    "transform-curve/transform-curve.feature",
    3
);
bdd_feature_test!(
    transformer_rig_bdd,
    "transformer-rig/transformer-rig.feature",
    3
);
bdd_feature_test!(twist_rig_bdd, "twist-rig/twist-rig.feature", 3);
bdd_feature_test!(
    universal_transform_bdd,
    "universal-transform/universal-transform.feature",
    3
);
bdd_feature_test!(
    zero_transforms_bdd,
    "zero-transforms/zero-transforms.feature",
    3
);
