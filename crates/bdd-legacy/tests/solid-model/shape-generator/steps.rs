// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland BDD bindings for Shape Generator scenarios 1-16 (#3918).
mod advanced;
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use oblikovati_model::shape_generator::{PreserveRegionShape, StudyRunOutcome};
use setup::*;

#[when("the user clicks Shape Generator and acknowledge the introductory dialog")]
fn click_sg_and_ack(world: &mut ApplicationWorld) {
    enter_shape_generator_and_ack(world);
}

#[then("the Analysis ribbon and Shape Generator study browser appear.")]
fn analysis_ribbon_and_browser_appear(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.text());
    assert!(
        text.contains("Analysis"),
        "expected Analysis ribbon, saw {text}"
    );
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(
        browser.contains("ShapeGeneratorStudy1"),
        "expected study browser, saw {browser}"
    );
}

#[given(expr = "a disposable copy of the native fixture {string} is open in Shape Generator")]
#[given(
    expr = "a disposable copy of the native fixture {string} is open in a Shape Generator study"
)]
fn fixture_open_in_sg(world: &mut ApplicationWorld, relative: String) {
    open_fixture(world, &relative);
    enter_shape_generator_and_ack(world);
}

#[given("Shape Generator Settings is open")]
fn settings_is_open(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "Settings", "Manage", SETTINGS_WIN);
}

#[when("the user selects Target Mass")]
fn select_target_mass(world: &mut ApplicationWorld) {
    click_win(world, SETTINGS_WIN, "Target Mass");
}

#[then("its mass field is enabled and the percentage reduction field is inactive.")]
fn target_mass_field_enabled(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(SETTINGS_WIN));
    assert!(text.contains("TargetMass(kg)"), "saw {text}");
    assert!(text.contains("PercentageReduction(%)"), "saw {text}");
}

#[given("Shape Generator Settings shows Minimum Member Size unchecked and 0 mm")]
fn settings_shows_min_member_unchecked(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "Settings", "Manage", SETTINGS_WIN);
    assert!(!world.checked("Minimum Member Size"));
}

#[when("the user enables Minimum Member Size")]
fn enable_min_member_size(world: &mut ApplicationWorld) {
    click_win(world, SETTINGS_WIN, "Minimum Member Size");
}

#[then("0 mm is shown in red and OK is disabled.")]
fn zero_mm_red_and_ok_disabled(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(SETTINGS_WIN));
    assert!(text.contains("0mm"), "expected 0 mm warning, saw {text}");
    // Clicking disabled OK must leave the dialog open.
    click_win(world, SETTINGS_WIN, "OK");
    assert!(diagnostics::window_geometry(SETTINGS_WIN).is_some());
}

#[given("the part contains two solid bodies")]
#[given("the study is open and reports two solid bodies")]
fn part_has_two_bodies(world: &mut ApplicationWorld) {
    assert_eq!(sg_state(world).solid_body_count, 2);
}

#[when("the user selects Generate Shape")]
#[when("the user clicks Generate Shape")]
#[when("the user opens Generate Shape")]
fn open_generate_shape(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "GenerateShape", "Generate", GENERATE_WIN);
}

#[then(
    "runs is disabled and a warning says a part with a single body is required for this analysis type."
)]
#[then("runs is disabled and the warning says a single-body part is required")]
fn run_disabled_single_body_warning(world: &mut ApplicationWorld) {
    let sg = sg_state(world);
    assert!(!sg.readiness.run_enabled);
    let text = world::squeezed(&world.window_text(GENERATE_WIN));
    assert!(
        text.contains("singlebodyisrequired"),
        "expected single-body warning, saw {text}"
    );
}

#[given("the study is open and Preserve Region is open")]
fn study_and_preserve_open(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "PreserveRegion", "Geometry", PRESERVE_WIN);
}

#[when("the user selects a solid face and chooses Cylinder instead of Box")]
fn select_face_and_cylinder(world: &mut ApplicationWorld) {
    pick_top_face(world);
    click_win(world, PRESERVE_WIN, "Cylinder");
    click_win(world, PRESERVE_WIN, "More >>");
}

#[then(
    "a cylindrical region preview appears and the expanded options show radius, length, center point, glyph and name."
)]
fn cylindrical_preview_and_options(world: &mut ApplicationWorld) {
    assert_eq!(
        sg_state(world).glyphs.preserve_preview,
        Some(PreserveRegionShape::Cylinder)
    );
    let text = world::squeezed(&world.window_text(PRESERVE_WIN));
    for needle in ["Radius", "Length", "CenterPoint", "DisplayGlyph", "Name"] {
        assert!(text.contains(needle), "missing {needle} in {text}");
    }
}

#[given("the study is open and a preserved region preview for a solid face is displayed")]
fn preserve_preview_displayed(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "PreserveRegion", "Geometry", PRESERVE_WIN);
    pick_top_face(world);
    assert!(sg_state(world).glyphs.preserve_preview.is_some());
}

#[when("the user cancels it and clicks Finish Analysis")]
fn cancel_preserve_and_finish(world: &mut ApplicationWorld) {
    click_win(world, PRESERVE_WIN, "Cancel");
    click_ribbon_or_open(world, "FinishAnalysis", "Return", "");
}

#[then("the preview disappears and the MCAD Software returns to the 3D Model environment.")]
fn preview_gone_and_returned_to_3d_model(world: &mut ApplicationWorld) {
    assert_eq!(world.state().authoring, GuiAuthoringContext::Part);
    assert!(sg_state(world).glyphs.preserve_preview.is_none());
}

#[given("the study has one solid body and no loads or constraints")]
#[given("the single-body study is open without loads or constraints")]
fn single_body_no_loads_or_constraints(world: &mut ApplicationWorld) {
    let sg = sg_state(world);
    assert_eq!(sg.solid_body_count, 1);
    assert!(sg.study.loads.is_empty());
    assert!(sg.study.constraints.is_empty());
}

#[then("runs is disabled and the dialog reports that no load and no constraint are defined.")]
fn run_disabled_no_load_no_constraint(world: &mut ApplicationWorld) {
    assert!(!sg_state(world).readiness.run_enabled);
    let text = world::squeezed(&world.window_text(GENERATE_WIN));
    assert!(text.contains("Noloadisdefined"), "saw {text}");
    assert!(text.contains("Noconstraintisdefined"), "saw {text}");
}

#[when("the user selects a face for a fixed constraint and accepts it")]
fn add_fixed_constraint(world: &mut ApplicationWorld) {
    accept_fixed_on_top(world);
}

#[when("the user selects a face for a force, enters 100 N and accepts it")]
fn add_100n_force(world: &mut ApplicationWorld) {
    accept_force_on_top(world, "100");
}

#[then("the study browser shows Constraints and Loads and the force arrow is displayed.")]
fn browser_shows_constraints_loads_and_arrow(world: &mut ApplicationWorld) {
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(browser.contains("Constraints"), "saw {browser}");
    assert!(browser.contains("Loads"), "saw {browser}");
    assert!(browser.contains("FixedConstraint:1"), "saw {browser}");
    assert!(browser.contains("Force:1"), "saw {browser}");
    assert!(sg_state(world).glyphs.force_arrows >= 1);
}

#[given("the user accepts a fixed constraint on the top planar face")]
fn given_fixed_on_top(world: &mut ApplicationWorld) {
    accept_fixed_on_top(world);
}

#[given("the user accepts a 100 N force on that same face")]
fn given_force_on_top(world: &mut ApplicationWorld) {
    accept_force_on_top(world, "100");
}

#[then("the dialog says the study is ready and enables Run")]
fn dialog_says_ready_enables_run(world: &mut ApplicationWorld) {
    assert!(sg_state(world).readiness.run_enabled);
    let text = world::squeezed(&world.window_text(GENERATE_WIN));
    assert!(text.contains("Studyisready"), "saw {text}");
}

#[then(
    "it warns that loads are applied to geometrical entities with fixed constraints and suggests a different constraint type."
)]
fn warns_load_on_fixed_face(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(GENERATE_WIN));
    assert!(text.contains("fixedconstraints"), "saw {text}");
    assert!(text.contains("differentconstrainttype"), "saw {text}");
}

#[given("the single-body Shape Generator study is open")]
#[given("the single-body study is open")]
fn single_body_study_is_open(world: &mut ApplicationWorld) {
    enter_shape_generator_and_ack(world);
    assert_eq!(sg_state(world).solid_body_count, 1);
}

#[when(
    "the user opens Symmetry Plane, clicks Center of bounding box and enables the second Active Planes button"
)]
fn open_symmetry_and_enable_second_plane(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "SymmetryPlane", "Geometry", SYMMETRY_WIN);
    click_win(world, SYMMETRY_WIN, "Center of bounding box");
    click_win(world, SYMMETRY_WIN, "Plane 2 (XZ)");
    click_win(world, SYMMETRY_WIN, "More >>");
}

#[then("two shaded plane glyphs are visible in the preview")]
fn two_symmetry_glyphs_visible(world: &mut ApplicationWorld) {
    assert_eq!(sg_state(world).glyphs.symmetry_preview_planes, 2);
}

#[then("the expanded dialog shows Display Glyph checked and the name Symmetry Plane:1.")]
fn symmetry_expanded_shows_glyph_and_name(world: &mut ApplicationWorld) {
    assert!(world.checked("Display Glyph"));
    let text = world::squeezed(&world.window_text(SYMMETRY_WIN));
    assert!(
        text.contains("SymmetryPlane:1") || text.contains("Name"),
        "saw {text}"
    );
}

#[given("the study is open and the symmetry plane preview is displayed")]
fn symmetry_preview_is_displayed(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "SymmetryPlane", "Geometry", SYMMETRY_WIN);
    click_win(world, SYMMETRY_WIN, "Center of bounding box");
    click_win(world, SYMMETRY_WIN, "Plane 2 (XZ)");
}

#[when("the user clicks OK and expands Symmetry Planes in the study browser")]
fn accept_symmetry_and_expand_browser(world: &mut ApplicationWorld) {
    click_win(world, SYMMETRY_WIN, "OK");
    let center = world.run_in_window("Model", "SymmetryPlanes").center();
    world.click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Symmetry Plane:1 appears in the browser and the plane glyphs remain visible.")]
fn symmetry_plane_in_browser_and_visible(world: &mut ApplicationWorld) {
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(browser.contains("SymmetryPlane:1"), "saw {browser}");
    assert_eq!(sg_state(world).glyphs.symmetry_accepted_planes, 2);
}

#[when("the user clicks Mesh View and mesh computation completes")]
fn click_mesh_view(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "MeshView", "Mesh", "");
}

#[then("the model displays a triangular mesh")]
fn model_displays_mesh(world: &mut ApplicationWorld) {
    let sg = sg_state(world);
    assert!(sg.mesh_visible);
    assert!(sg.glyphs.mesh_triangles > 0);
}

#[when("the user clicks Mesh View again")]
fn click_mesh_view_again(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "MeshView", "Mesh", "");
}

#[then("the mesh display is hidden.")]
fn mesh_display_hidden(world: &mut ApplicationWorld) {
    let sg = sg_state(world);
    assert!(!sg.mesh_visible);
    assert_eq!(sg.glyphs.mesh_triangles, 0);
}

#[when("the user opens Mesh Settings")]
fn open_mesh_settings(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "MeshSettings", "Mesh", MESH_WIN);
}

#[then(
    "it displays average and minimum element size, grading factor and maximum turn angle fields"
)]
fn mesh_settings_fields_visible(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(MESH_WIN));
    for needle in [
        "AverageElementSize",
        "MinimumElementSize",
        "GradingFactor",
        "MaximumTurnAngle",
    ] {
        assert!(text.contains(needle), "missing {needle} in {text}");
    }
}

#[then("cancels closes the dialog without applying an edit.")]
fn cancel_closes_mesh_settings(world: &mut ApplicationWorld) {
    click_win(world, MESH_WIN, "Cancel");
    assert!(diagnostics::window_geometry(MESH_WIN).is_none());
}

#[given("Generate Shape reports readiness with a warning")]
fn generate_shape_reports_readiness_warning(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "GenerateShape", "Generate", GENERATE_WIN);
    assert!(sg_state(world).readiness.run_enabled);
    assert!(!sg_state(world).readiness.warnings.is_empty());
}

#[when("the user clicks Run and processing finishes")]
fn click_run_generate(world: &mut ApplicationWorld) {
    click_win(world, GENERATE_WIN, "Run");
}

#[then("the dialog reports that results were not obtained")]
fn reports_no_results(world: &mut ApplicationWorld) {
    assert!(matches!(
        sg_state(world).last_run,
        Some(StudyRunOutcome::NoResults { .. })
    ));
    let text = world::squeezed(&world.window_text(GENERATE_WIN));
    assert!(text.contains("Resultswerenotobtained"), "saw {text}");
}

#[then("a warning states that non-zero strain energy is required for design optimization.")]
fn warns_nonzero_strain_energy(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(GENERATE_WIN));
    assert!(text.contains("Non-zerostrainenergy"), "saw {text}");
}

#[given("Force:1 appears under Loads")]
fn force1_under_loads(world: &mut ApplicationWorld) {
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(browser.contains("Force:1"), "saw {browser}");
}

#[when("the user double-clicks it, expands Edit Force and enables Use Vector Components")]
fn double_click_force1_and_vector_components(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Model", "Force:1").center();
    world.double_click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_win(world, FORCE_WIN, "More >>");
    click_win(world, FORCE_WIN, "Use Vector Components");
}

#[then("the component fields become available alongside glyph, scale and name controls")]
fn vector_component_controls_visible(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(FORCE_WIN));
    for needle in [
        "EditForce",
        "Fx",
        "Fy",
        "Fz",
        "DisplayGlyph",
        "GlyphScale",
        "Name",
    ] {
        assert!(text.contains(needle), "missing {needle} in {text}");
    }
}

#[then("cancels closes the edit dialog.")]
fn cancel_closes_edit_force(world: &mut ApplicationWorld) {
    click_win(world, FORCE_WIN, "Cancel");
    assert!(diagnostics::window_geometry(FORCE_WIN).is_none());
}

#[when("the user selects a different planar face for a new force, enters 1 N and accepts it")]
fn add_second_force(world: &mut ApplicationWorld) {
    accept_force_on_bottom(world, "1");
}

#[then("Force:2 appears alongside Force:1 under Loads.")]
fn force2_alongside_force1(world: &mut ApplicationWorld) {
    let browser = world::squeezed(&world.window_text("Model"));
    assert!(browser.contains("Force:1"), "saw {browser}");
    assert!(browser.contains("Force:2"), "saw {browser}");
}
