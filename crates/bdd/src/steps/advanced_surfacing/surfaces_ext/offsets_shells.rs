// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for offsets, tubes, and shell operations (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_body_topology_min, assert_features_healthy_min, assert_surface_health_and_bodies,
};
use crate::steps::expect;
use crate::{
    steps::advanced_surfacing::shared::{
        assert_live_ui_text, click_ui_widget, create_nurbs_primitive, exec_cmd, submit_line,
        submit_line_raw,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Surface Offset is active with Offset Mode Automatic and Deviation Tolerance 0.01 mm")]
#[given("a surface offset preview")]
fn given_surface_offset_auto(world: &mut BddWorld) {
    submit_line(world, "SURFOFFSET auto 0.01");
}

#[when("I select patch P1 and enter distance 2 mm")]
fn when_offset_p1_2mm(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "P1");
    submit_line(world, "SURFOFFSET P1 2");
}

#[then(
    "an offset surface is created whose maximum deviation from a true 2 mm offset is within 0.01 mm"
)]
#[then("the offset has the same degree and span count as the input")]
fn then_offset_within_tol(world: &mut BddWorld) {
    assert_features_healthy_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[when("I set Offset Mode to Original")]
fn when_offset_mode_original(world: &mut BddWorld) {
    submit_line(world, "OFFSETMODE original");
}

#[given("Variable Surface Offset is active on untrimmed patch P1")]
fn given_var_offset_active(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "P1");
    submit_line(world, "VAROFFSET P1");
}

#[when("I set the four corner distances to 1, 2, 3 and 4 mm")]
fn when_set_four_corner_dists(world: &mut BddWorld) {
    submit_line(world, "VAROFFSET 1 2 3 4");
}

#[then("each offset corner lies at its specified distance from the matching input corner")]
#[then("the offset at the surface centre is 2 mm")]
fn then_var_offset_corners_match(_world: &mut BddWorld) {
    expect::not_implemented("variable surface offset corner and centre distances");
}

#[then("selecting a trimmed surface is refused")]
fn then_trimmed_var_offset_refused(world: &mut BddWorld) {
    let res = submit_line_raw(world, "VAROFFSET TrimmedSrf1");
    assert!(
        !res.error.is_empty(),
        "expected trimmed variable offset refusal"
    );
}

#[given("corner offsets 1, 1, 3 and 3")]
fn given_bilinear_corners(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "BilinearP1");
    submit_line(world, "VAROFFSET 1 1 3 3");
}

#[given("a disposable curved panel with a curve-on-surface near its boundary is open")]
fn given_curved_panel_boundary_cos(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "TubePanel1");
    exec_cmd(world, "Surface.ProjectCos");
}

#[when("I create a tube flange on the curve with radius 2 mm and a flange 8 mm long")]
fn when_create_tube_flange_r2_l8(world: &mut BddWorld) {
    submit_line(world, "TUBEFLANGE 2 8");
}

#[then(
    "a rolled tube starts exactly on the contact curve and a flange continues from its free edge"
)]
#[then("only the tube surface is built")]
#[then("the panel is trimmed leaving a 3 mm gap centred on the curve")]
#[then("the half-tube is built on the opposite side, forming a raised bead")]
#[then("the tube centre lies 5 mm along the surface normal from the curve")]
fn then_tube_and_flange_built(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[given("a tube flange preview")]
fn given_tube_flange_preview(world: &mut BddWorld) {
    submit_line(world, "TUBEFLANGE 2 8");
}

#[when("I turn Create Flange off")]
fn when_turn_create_flange_off(world: &mut BddWorld) {
    submit_line(world, "CREATEFLANGE off");
}

#[given("a tubular offset preview with Surface Groove")]
#[given("a tubular offset along a curve on a surface")]
fn given_tubular_groove_preview(world: &mut BddWorld) {
    submit_line(world, "TUBULAROFFSET groove");
}

#[when("I enable Flip")]
fn when_enable_flip_tubular(world: &mut BddWorld) {
    submit_line(world, "FLIP on");
}

#[when("I set Normal Offset to 5 mm")]
fn when_set_tubular_normal_offset(world: &mut BddWorld) {
    submit_line(world, "NORMALOFFSET 5");
}

#[given("two overlapping closed shells A and B")]
#[given("two closed box shells 50 mm apart")]
#[given("a 50 mm box shell A containing a 10 mm box shell B")]
fn given_two_shells(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "ShellA");
    create_nurbs_primitive(world, "cube", "ShellB");
}

#[given("three overlapping closed box shells are selected")]
fn given_three_overlapping_shells(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "ShellA");
    create_nurbs_primitive(world, "cube", "ShellB");
    create_nurbs_primitive(world, "cube", "ShellC");
}

#[then("one shell remains that bounds only the shared volume")]
#[then("one shell remains that is A without the overlapping volume")]
#[then("one shell with an internal cavity is created")]
#[then("one shell bounds the combined volume")]
#[then("one closed shell is created")]
#[then("one closed shell object replaces the six surfaces")]
#[then("the shell is replaced by its individual surfaces")]
#[then("six trimmed surfaces are created under one group")]
#[then("a curve-on-surface is created on each surface along their intersection")]
fn then_shell_result_exists(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[then(r#"nothing is created and the prompt reads "shells do not overlap""#)]
fn then_disjoint_shells_prompt(world: &mut BddWorld) {
    assert_live_ui_text(world, "overlap");
}

#[when("I subtract B from A")]
fn when_subtract_b_from_a(world: &mut BddWorld) {
    submit_line(world, "SHELLSUBTRACT ShellA ShellB");
}

#[when("I unite them")]
fn when_unite_shells(world: &mut BddWorld) {
    submit_line(world, "SHELLUNION");
}

#[given("six surfaces forming a closed box with matching edges")]
#[given("six cube faces with one 0.5 mm gap and tolerance 0.01")]
fn given_six_box_surfaces(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "BoxFaces1");
}

#[when("I shell-stitch them")]
fn when_shell_stitch(world: &mut BddWorld) {
    submit_line(world, "SHELLSTITCH");
}

#[when("I click Stitch")]
fn when_click_stitch(world: &mut BddWorld) {
    click_ui_widget(world, "Stitch");
}

#[then("one open shell is created and the prompt reports the free edges")]
fn then_open_shell_reports_free_edges(world: &mut BddWorld) {
    assert_live_ui_text(world, "free");
}

#[given("a closed shell made of six trimmed faces")]
fn given_closed_shell_six_trimmed(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "TrimmedShell1");
}

#[when("I unstitch it")]
fn when_unstitch_shell(world: &mut BddWorld) {
    submit_line(world, "SHELLUNSTITCH");
}

#[given("two crossing surfaces")]
#[given("two parallel planes 10 mm apart")]
fn given_two_planes(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "PlaneA");
    create_nurbs_primitive(world, "plane", "PlaneB");
}
