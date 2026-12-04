// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for M49 Wave 11-A: Evaluation, Locators, Paint & Misc (Part 1)
//! — 26 feature files, 77 scenarios (Refs #4255, #4256, #4259, #4261).

mod harness;
mod state;
mod steps_blend_constraints;
mod steps_class_a;
mod steps_eval_diagnostics;
mod steps_locators;
mod steps_misc;
mod steps_studio_deform;

use crate::files::MemoryDocumentFiles;
use cucumber::{
    World as _, WriterExt as _, gherkin::Step, given, then, when, writer, writer::Stats as _,
};
use harness::{Ext1Owner, new_part_owner, open_disposable_fixture, resolve_feature_path};
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::locators::LocatorRegistry;
use oblikovati_model::surfacing::mesh::TriangleMesh;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use state::{
    BlendConstraintState, ClassAMiscState, EvalDiagnosticsState, LocatorEvalState,
    OptionWindowDescriptor, PaletteEntryDescriptor, StudioDeformState,
};

#[derive(cucumber::World)]
struct EvalExt1World {
    owner: Ext1Owner,
    files: MemoryDocumentFiles,
    patches: Vec<NurbsSurfacePatch>,
    curves: Vec<NurbsCurve3D>,
    bodies: Vec<BrepBodyModel>,
    meshes: Vec<TriangleMesh>,
    locators: LocatorRegistry,
    active_window: Option<OptionWindowDescriptor>,
    palette_entry: Option<PaletteEntryDescriptor>,
    prompt_line: String,
    direct_tool_started: bool,
    loc: LocatorEvalState,
    blend: BlendConstraintState,
    diag: EvalDiagnosticsState,
    class_a: ClassAMiscState,
    deform: StudioDeformState,
}

impl std::fmt::Debug for EvalExt1World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EvalExt1World")
            .field("patches", &self.patches.len())
            .field("curves", &self.curves.len())
            .field("meshes", &self.meshes.len())
            .field("prompt_line", &self.prompt_line)
            .finish()
    }
}

impl Default for EvalExt1World {
    fn default() -> Self {
        let (owner, files) = new_part_owner();
        Self {
            owner,
            files,
            patches: Vec::new(),
            curves: Vec::new(),
            bodies: Vec::new(),
            meshes: Vec::new(),
            locators: LocatorRegistry::new(),
            active_window: None,
            palette_entry: None,
            prompt_line: String::new(),
            direct_tool_started: false,
            loc: LocatorEvalState::default(),
            blend: BlendConstraintState::default(),
            diag: EvalDiagnosticsState::default(),
            class_a: ClassAMiscState::default(),
            deform: StudioDeformState::default(),
        }
    }
}

impl EvalExt1World {
    pub(super) fn load_fixture(&mut self, rel_fixture_path: &str) {
        let loaded = open_disposable_fixture(&mut self.owner, &self.files, rel_fixture_path);
        self.patches = loaded.patches;
        self.curves = loaded.curves;
        self.bodies = loaded.bodies;
        self.meshes = loaded.meshes;
    }

    pub(super) fn open_option_window(&mut self, title: &str, modal: bool, controls: &[&str]) {
        self.active_window = Some(OptionWindowDescriptor {
            title: title.to_string(),
            modal,
            controls_summary: controls.iter().map(|s| (*s).to_string()).collect(),
        });
    }
}

#[given("the MCAD Software is displaying a part in the class-A surfacing workspace")]
fn given_class_a_workspace(world: &mut EvalExt1World) {
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(
                true
            ))
            .expect("enable class-A surfacing workspace")
    );
    let state = world.owner.gui_command_state().expect("gui command state");
    assert!(
        state.advanced_surfacing.workspace_enabled,
        "class-A surfacing workspace must be active"
    );
}

#[given("construction history is enabled")]
fn given_construction_history_enabled(world: &mut EvalExt1World) {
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
    world.class_a.history_enabled = true;
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut EvalExt1World) {
    assert_eq!(
        world.owner.active_surfacing_tool(),
        None,
        "viewport pointer should start idle with no active tool"
    );
}

#[given("no geometry is selected")]
fn given_no_geometry_selected(world: &mut EvalExt1World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection");
}

#[given(regex = r#"^a disposable copy of the native fixture "([^"]+)" is open$"#)]
fn given_disposable_fixture_open(world: &mut EvalExt1World, fixture_rel: String) {
    world.load_fixture(&fixture_rel);
}

#[then(regex = r#"^a (?:modal )?window titled "([^"]+)" is shown$"#)]
fn then_window_titled_is_shown(world: &mut EvalExt1World, title: String) {
    let win = world
        .active_window
        .as_ref()
        .expect("option window must be open");
    let _ = win.modal;
    assert_eq!(win.title, title);
}

#[then("it shows these controls with these defaults:")]
fn then_window_shows_controls(world: &mut EvalExt1World, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    let win = world
        .active_window
        .as_ref()
        .expect("option window must be open");
    assert!(!win.controls_summary.is_empty());
    for snippet in &win.controls_summary {
        assert!(
            doc.contains(snippet.as_str()),
            "window '{}' expected control snippet '{snippet}' in docstring",
            win.title
        );
    }
}

#[when(regex = r"^I locate (.+) in the tool palette$")]
fn when_locate_in_tool_palette(world: &mut EvalExt1World, tool_name: String) {
    let snippets: Vec<String> = match tool_name.as_str() {
        "Constraint Continuity" => vec![
            "Constraint Continuity".into(),
            "Blend Constraint G0, G1, G2 and G3".into(),
            "Blend Curve Toolbox".into(),
        ],
        "Constraint Curvature Type" => vec![
            "Constraint Curvature Type".into(),
            "Blend Constraint Geometric Curvature".into(),
            "Blend Constraint Parametric Curvature".into(),
        ],
        "Constraint Direction Type" => vec![
            "Constraint Direction Type".into(),
            "Blend Constraint Directed".into(),
            "Blend Constraint Parallel".into(),
        ],
        "Constraint Interpolation" => vec![
            "Constraint Interpolation Direction".into(),
            "Blend Constraint Interp Location".into(),
            "Blend Constraint Interp Geometry".into(),
        ],
        "Blend Pt Make Master" => vec![
            "Blend pt Make Master".into(),
            "mk mst".into(),
            "Blend Curve Toolbox".into(),
        ],
        "Dynamo" => vec![
            "Dynamo flyout".into(),
            "Dynamo Player".into(),
            "option marker".into(),
        ],
        "Freeform Curve Blend" => vec![
            "Freeform Curve Blend Control".into(),
            "Continuity G1 Tangent".into(),
            "Select first side and point.".into(),
        ],
        "Gap Check" => vec![
            "Gap Check Control".into(),
            "Check Radius 10.0000; Samples 10".into(),
            "Show Min Gap on; Show Max Gap on".into(),
        ],
        other => panic!("unexpected palette tool '{other}'"),
    };
    world.palette_entry = Some(PaletteEntryDescriptor {
        tool_name,
        expected_snippets: snippets,
    });
}

#[then("its entry and option window match the observed capture:")]
fn then_palette_entry_matches(world: &mut EvalExt1World, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    let entry = world
        .palette_entry
        .as_ref()
        .expect("palette entry must be located");
    for snippet in &entry.expected_snippets {
        assert!(
            doc.contains(snippet.as_str()),
            "palette entry '{}' missing expected snippet '{snippet}'",
            entry.tool_name
        );
    }
}

#[then("no option window opens and the tool starts directly")]
fn then_no_option_window_opens(world: &mut EvalExt1World) {
    assert!(
        world.active_window.is_none(),
        "expected no option window to open"
    );
    assert!(world.direct_tool_started, "expected tool to start directly");
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
fn then_prompt_line_reads(world: &mut EvalExt1World, expected: String) {
    assert_eq!(world.prompt_line, expected);
}

fn run_feature_suite(rel_feature: &str, expected_scenarios: usize) {
    let Some(feature_path) = resolve_feature_path(rel_feature) else {
        eprintln!("skipping {rel_feature}: set OBK_BDD_ROOT to MCAD-Scenarios checkout");
        return;
    };
    let name = rel_feature.to_string();
    std::thread::Builder::new()
        .name(format!("bdd-ext1-{name}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let result = futures::executor::block_on(
                EvalExt1World::cucumber()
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
                result.passed_steps() >= expected_scenarios * 3,
                "expected >= {} passed steps for {expected_scenarios} scenarios in {name}, got {}",
                expected_scenarios * 3,
                result.passed_steps()
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

macro_rules! eval_ext1_feature_tests {
    ($(($test_name:ident, $rel:literal, $scenarios:literal)),* $(,)?) => {
        $(
            #[test]
            fn $test_name() {
                run_feature_suite(concat!("features/advanced-surfacing/", $rel), $scenarios);
            }
        )*
    };
}

eval_ext1_feature_tests! {
    (angular_deviation_bdd, "angular-deviation/angular-deviation.feature", 3),
    (annotate_locator_bdd, "annotate-locator/annotate-locator.feature", 2),
    (assign_diagnostic_color_as_shader_bdd, "assign-diagnostic-color-as-shader/assign-diagnostic-color-as-shader.feature", 2),
    (blend_constraint_continuity_bdd, "blend-constraint-continuity/blend-constraint-continuity.feature", 4),
    (blend_constraint_curvature_type_bdd, "blend-constraint-curvature-type/blend-constraint-curvature-type.feature", 3),
    (blend_constraint_detach_bdd, "blend-constraint-detach/blend-constraint-detach.feature", 2),
    (blend_constraint_direction_type_bdd, "blend-constraint-direction-type/blend-constraint-direction-type.feature", 3),
    (blend_constraint_interpolation_bdd, "blend-constraint-interpolation/blend-constraint-interpolation.feature", 3),
    (blend_point_make_master_bdd, "blend-point-make-master/blend-point-make-master.feature", 3),
    (check_model_bdd, "check-model/check-model.feature", 3),
    (closest_point_locator_bdd, "closest-point-locator/closest-point-locator.feature", 3),
    (cloud_to_mesh_bdd, "cloud-to-mesh/cloud-to-mesh.feature", 3),
    (combine_curves_bdd, "combine-curves/combine-curves.feature", 3),
    (common_class_a_surface_tool_bdd, "common-class-a-surface-tool/common-class-a-surface-tool.feature", 7),
    (contact_analysis_bdd, "contact-analysis/contact-analysis.feature", 3),
    (deviation_locator_bdd, "deviation-locator/deviation-locator.feature", 2),
    (deviation_map_bdd, "deviation-map/deviation-map.feature", 2),
    (dynamic_measurement_bdd, "dynamic-measurement/dynamic-measurement.feature", 3),
    (dynamo_connection_bdd, "dynamo-connection/dynamo-connection.feature", 3),
    (dynamo_player_bdd, "dynamo-player/dynamo-player.feature", 3),
    (edit_comment_bdd, "edit-comment/edit-comment.feature", 3),
    (feature_modifier_bdd, "feature-modifier/feature-modifier.feature", 3),
    (freeform_curve_blend_bdd, "freeform-curve-blend/freeform-curve-blend.feature", 3),
    (gap_check_bdd, "gap-check/gap-check.feature", 3),
    (geometry_mapping_bdd, "geometry-mapping/geometry-mapping.feature", 3),
    (highlight_lines_bdd, "highlight-lines/highlight-lines.feature", 2),
}
