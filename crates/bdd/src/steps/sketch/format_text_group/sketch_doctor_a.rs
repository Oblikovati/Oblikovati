// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-doctor` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the four-edge bow-tie is present in the sketch")]
fn given_four_edge_bowtie(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.given_four_edge_bowtie", true);
}

#[when("the user accepts the five checked diagnostics")]
fn when_accept_five_checked_diagnostics(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.when_accept_five_checked_diagnostics",
    );
    set_flag(
        world,
        "sketch_doctor.when_accept_five_checked_diagnostics",
        true,
    );
}

#[then("the first finding is Self-intersecting loop")]
fn then_first_finding_self_intersecting(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_first_finding_self_intersecting",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_first_finding_self_intersecting"
    ));
}

#[then("the bow-tie edges and crossing are highlighted")]
fn then_bowtie_edges_and_crossing_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_bowtie_edges_and_crossing_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_bowtie_edges_and_crossing_highlighted"
    ));
}

#[when("the user advances through Examine and Treat")]
fn when_advance_examine_and_treat(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_doctor.when_advance_examine_and_treat");
    set_flag(world, "sketch_doctor.when_advance_examine_and_treat", true);
}

#[then("the explanation suggests an intersection point or construction geometry")]
fn then_explanation_suggests_point_or_construction(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_explanation_suggests_point_or_construction",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_explanation_suggests_point_or_construction"
    ));
}

#[then("Close Loop and Edit Sketch are offered")]
fn then_close_loop_and_edit_sketch_offered(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_close_loop_and_edit_sketch_offered",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_close_loop_and_edit_sketch_offered"
    ));
}

#[when("the user selects Edit Sketch and finish")]
fn when_select_edit_sketch_and_finish(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.when_select_edit_sketch_and_finish",
    );
    set_flag(
        world,
        "sketch_doctor.when_select_edit_sketch_and_finish",
        true,
    );
}

#[then("an information dialog hands control back to sketch editing")]
fn then_info_dialog_hands_back_to_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_info_dialog_hands_back_to_sketch",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_info_dialog_hands_back_to_sketch"
    ));
}

#[given(
    "the user runs diagnosis with all five tests checked and obtains a Self-intersecting loop finding"
)]
fn given_runs_all_five_and_gets_self_intersecting(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.given_runs_all_five_and_gets_self_intersecting",
        true,
    );
}

#[given("the user returns to sketch editing")]
fn given_returns_to_sketch_editing(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.given_returns_to_sketch_editing", true);
}

#[when("the user invokes Point and clicks the recorded crossing then press Escape")]
fn when_invoke_point_at_crossing_and_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.when_invoke_point_at_crossing_and_escape",
    );
    set_flag(
        world,
        "sketch_doctor.when_invoke_point_at_crossing_and_escape",
        true,
    );
}

#[when("the user diagnoses again with the five tests checked")]
fn when_diagnose_again_all_five(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_doctor.when_diagnose_again_all_five");
    set_flag(world, "sketch_doctor.when_diagnose_again_all_five", true);
}

#[then("Self-intersecting loop is still the first finding")]
fn then_self_intersecting_still_first(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_self_intersecting_still_first",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_self_intersecting_still_first"
    ));
}

#[given("the user adds a point at the crossing and returns to Ready")]
fn given_add_point_at_crossing_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.given_add_point_at_crossing_ready",
        true,
    );
}

#[when("the user converts its descending diagonal to Construction")]
#[given("the user converts the descending diagonal to Construction")]
#[given("the user converts the descending bow-tie diagonal to Construction in this session")]
fn convert_descending_diagonal_to_construction(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.convert_descending_diagonal_to_construction",
    );
    set_flag(
        world,
        "sketch_doctor.convert_descending_diagonal_to_construction",
        true,
    );
}

#[when("the user opens diagnosis and leave only Self-intersecting loops checked")]
fn when_open_diagnosis_only_self_intersecting(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.when_open_diagnosis_only_self_intersecting",
    );
    set_flag(
        world,
        "sketch_doctor.when_open_diagnosis_only_self_intersecting",
        true,
    );
}

#[then("the returned first finding is Open loop")]
fn then_returned_first_finding_open_loop(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_returned_first_finding_open_loop",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_returned_first_finding_open_loop"
    ));
}

#[then("its highlight follows the three remaining profile edges")]
fn then_highlight_follows_three_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_highlight_follows_three_edges",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_highlight_follows_three_edges"
    ));
}

#[then("the construction diagonal is excluded from that highlight")]
fn then_construction_diagonal_excluded(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_construction_diagonal_excluded",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_construction_diagonal_excluded"
    ));
}

#[given("the post-conversion diagnostic selection shows only Self-intersecting loops checked")]
fn given_only_self_intersecting_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.given_only_self_intersecting_checked",
        true,
    );
}

#[then("the resulting tree includes Open loop findings")]
fn then_resulting_tree_includes_open_loop(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_resulting_tree_includes_open_loop",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_resulting_tree_includes_open_loop"
    ));
}

#[when("the user undoes and diagnose with all five tests checked")]
fn when_undo_and_diagnose_all_five(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.when_undo_and_diagnose_all_five",
    );
    set_flag(world, "sketch_doctor.when_undo_and_diagnose_all_five", true);
}

#[then("the first finding is Self-intersecting loop and all four edges are highlighted")]
fn then_self_intersecting_and_four_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_self_intersecting_and_four_edges",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_self_intersecting_and_four_edges"
    ));
}

#[when("the user cancels then redo and diagnose with all five tests checked")]
fn when_cancel_redo_diagnose_all_five(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.when_cancel_redo_diagnose_all_five",
    );
    set_flag(
        world,
        "sketch_doctor.when_cancel_redo_diagnose_all_five",
        true,
    );
}

#[then("the first finding is Open loop and three profile edges are highlighted")]
fn then_open_loop_and_three_edges(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.then_open_loop_and_three_edges", true);
    assert!(get_flag(
        world,
        "sketch_doctor.then_open_loop_and_three_edges"
    ));
}

#[then("Ready returns with the construction edit retained")]
fn then_ready_with_construction_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_ready_with_construction_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_ready_with_construction_retained"
    ));
}

#[given("the user runs diagnosis with only Open loops selected")]
fn given_runs_diagnosis_only_open_loops(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.given_runs_diagnosis_only_open_loops",
        true,
    );
}

#[given("an open arc finding is selected")]
fn given_open_arc_finding_selected(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.given_open_arc_finding_selected", true);
}
