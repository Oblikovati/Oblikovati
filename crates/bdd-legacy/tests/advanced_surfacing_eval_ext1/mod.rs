// SPDX-License-Identifier: GPL-2.0-only
//! Native Cucumber BDD bindings for M49 Wave 11-A: Evaluation, Locators, Paint & Misc (Part 1)
//! — 26 feature files, 77 scenarios (Refs #4255, #4256, #4259, #4261).

mod harness;
mod state;
mod steps_blend_constraints;
mod steps_class_a;
mod steps_class_a_unified;
mod steps_class_a_unified_edit;
mod steps_eval_diagnostics;
mod steps_locators;
mod steps_misc;
mod steps_studio_deform;

use crate::files::MemoryDocumentFiles;
use cucumber::{
    World as _, WriterExt as _, gherkin::Step, given, then, when, writer, writer::Stats as _,
};
use harness::{Ext1Owner, new_part_owner, open_disposable_fixture, resolve_feature_path};
use oblikovati_gui::{
    GuiAdvancedSurfacingAction, SurfacingOptionWindowSpec, surfacing_option_window,
};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::locators::LocatorRegistry;
use oblikovati_model::surfacing::mesh::TriangleMesh;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use state::{
    BlendConstraintState, ClassAMiscState, EvalDiagnosticsState, LocatorEvalState,
    StudioDeformState, UnifiedClassAState,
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
    active_window: Option<&'static SurfacingOptionWindowSpec>,
    palette_entry: Option<&'static SurfacingOptionWindowSpec>,
    prompt_line: String,
    direct_tool_started: bool,
    loc: LocatorEvalState,
    blend: BlendConstraintState,
    diag: EvalDiagnosticsState,
    class_a: ClassAMiscState,
    deform: StudioDeformState,
    unified: UnifiedClassAState,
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
            unified: UnifiedClassAState::default(),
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

    pub(super) fn open_gui_option_window(&mut self, tool_name: &str) {
        let spec = surfacing_option_window(tool_name)
            .unwrap_or_else(|| panic!("unknown GUI option window tool '{tool_name}'"));
        self.active_window = Some(spec);
    }
}

#[given("a part document is open")]
fn given_part_document_open(world: &mut EvalExt1World) {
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
    let _ = session.snapshot().work_geometry.features().len();
    let _ = world.owner.gui_command_state().expect("gui command state");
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

fn assert_unified_controls_docstring(spec: &SurfacingOptionWindowSpec, doc: &str) {
    assert!(
        !doc.contains("Create History"),
        "unified Properties panel docstring for '{}' must not expose Create History",
        spec.tool_name
    );
    assert!(
        !doc.contains("Use Demo Defaults"),
        "unified Properties panel docstring for '{}' must not expose Use Demo Defaults",
        spec.tool_name
    );
    for snippet in spec.controls {
        if snippet.starts_with("Buttons: Reset, Cancel, Go")
            || snippet.starts_with("Buttons: Reset, Update, Undo All, Next")
        {
            assert!(
                doc.contains("Actions: OK, Apply and create new, Cancel, Reset")
                    || doc.contains(snippet),
                "GUI panel '{}' missing unified Actions footer or '{snippet}' in docstring",
                spec.title.unwrap_or(spec.tool_name)
            );
            continue;
        }
        for part in snippet.split(';') {
            let clause = part.trim();
            if clause.is_empty() || clause.contains("Create History") {
                continue;
            }
            assert!(
                doc.contains(clause),
                "GUI panel '{}' expected control clause '{clause}' in docstring:\n{doc}",
                spec.title.unwrap_or(spec.tool_name)
            );
        }
    }
}

#[then(regex = r#"^the dockable Properties panel for "([^"]+)" is shown$"#)]
fn then_window_titled_is_shown(world: &mut EvalExt1World, title: String) {
    let win = world
        .active_window
        .expect("GUI Properties panel must be open");
    let _ = win.modal;
    assert_eq!(win.title, Some(title.as_str()));
}

#[then("it shows these controls with these defaults:")]
fn then_window_shows_controls(world: &mut EvalExt1World, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    let win = world
        .active_window
        .expect("GUI Properties panel must be open");
    assert!(!win.controls.is_empty());
    assert_unified_controls_docstring(win, doc);
}

#[when(regex = r"^I start (.+) from the ribbon$")]
fn when_start_from_ribbon(world: &mut EvalExt1World, tool_name: String) {
    let spec = surfacing_option_window(&tool_name)
        .unwrap_or_else(|| panic!("unexpected GUI ribbon tool '{tool_name}'"));
    world.palette_entry = Some(spec);
}

#[then("its ribbon entry and dockable Properties panel expose the captured settings:")]
fn then_ribbon_entry_matches(world: &mut EvalExt1World, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    let entry = world
        .palette_entry
        .expect("GUI ribbon entry must be started");
    assert_unified_controls_docstring(entry, doc);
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
    (common_class_a_surface_tool_bdd, "common-class-a-surface-tool/common-class-a-surface-tool.feature", 11),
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
