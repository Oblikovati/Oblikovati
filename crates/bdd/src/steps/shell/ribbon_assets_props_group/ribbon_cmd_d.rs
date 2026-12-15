// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_d` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "Sketch2 contains both stacked fractions, numbered paragraphs, and mixed property/model Text"
)]
#[given(
    "the user edits the paragraph Text, replaces its content with a and b on separate lines, applies numeric numbering to both paragraphs and accepts the edit"
)]
fn build_expanded_text_part(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "build_expanded_text_part");
}

#[when("the user finishes the sketch and save Part6")]
#[when("the user finishes the sketch and saves the disposable document")]
fn save_expanded_part6(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "save_expanded_part6");
}

#[when("the user closes and reopen the saved document in the same application session")]
#[when("the user closes and reopens that document in the same application session")]
fn reopen_expanded_part(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "reopen_expanded_part");
}

#[when("the user chooses Edit Sketch for Sketch2")]
fn edit_reopened_sketch_two(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "edit_reopened_sketch_two");
}

#[then("both stacked fractions remain")]
fn both_fractions_remain(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "both_fractions_remain");
}

#[then("the two numbered paragraphs retain a and b with prefixes 1. and 2.")]
fn numbered_paragraphs_remain(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "numbered_paragraphs_remain");
}

#[then("the mixed field resolves to the current document filename and 10.00")]
fn mixed_field_resolves_after_reopen(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "mixed_field_resolves_after_reopen");
}

#[then("the earlier linked field remains 10.000")]
fn earlier_field_resolves_after_reopen(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "earlier_field_resolves_after_reopen");
}

#[given(
    regex = r#"^a disposable copy of "(fixtures/cad/[^"]+\.opd)" is open with (its sketch|Sketch1|Sketch2) being edited(?: in (?:RIGHT|FRONT) view)?(?: and Arial available)?$"#
)]
fn open_text_fixture_step(world: &mut BddWorld, relative: String, sketch: String) {
    set_kv(
        world,
        "ribbon_cmd.open_text_fixture_step",
        format!("{relative}:{sketch}"),
    );
    step_op(world, "ribbon_cmd", "open_text_fixture_step");
}

#[given("the MCAD Software is started in a fresh isolated session")]
#[given(
    "a fresh isolated MCAD Software session has No Preset as the new Text default and no preset named f"
)]
#[given(
    "the MCAD Software is started in a fresh isolated session with Tahoma available and set as the initial Text font"
)]
#[given(
    "the MCAD Software is started in a fresh isolated session with No Preset as the new Text default"
)]
fn fresh_isolated_text_session(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "fresh_isolated_text_session");
}

#[given(
    "the user creates and accepts blue underlined lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
fn text27_seed_two_text_dof(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text27_seed_two_text_dof");
}

#[given("Arial and Tahoma fonts are available")]
#[given(
    "the user creates and accepts bold italic lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
#[given(
    "the user reopens the ab Text, selects its content, chooses Arial and 6.10 mm, enables underline, selects a blue swatch and sets width to 50"
)]
#[given(
    "the user creates and accepts bold italic underlined blue lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
#[given(
    "the user reopens the ab Text, selects its content and previews centered horizontal and middle vertical alignment, double spacing, numeric numbering and a diameter symbol"
)]
#[given(
    "the user creates and accepts lowercase ab Text near the sketch origin, then reopens its Format Text editor"
)]
#[given(
    "the user reopens the lowercase Text, chooses the diameter symbol from the symbol palette and cancels that edit"
)]
#[given(
    "the user reopens the lowercase Text, selects its content and previews uppercase and strike-through"
)]
#[given("the user creates separate Text linked to the 10 mm d0 model parameter")]
#[given("the user creates blue uppercase AB Text with a diameter symbol and accepts it")]
#[given("the user creates and accepts blue uppercase AB Text with a diameter symbol")]
#[given(
    "the user creates and accepts blue stacked 1/2 Text with Arial, height 6.10 mm and width 50"
)]
#[given("the user creates preset f from lowercase ab in Format Text and uses it to create Text")]
#[given(
    "the user edits the accepted preset-derived Text content to c, accepts it, and reopens its editor"
)]
#[given("the user creates preset g from a blue stacked fraction with width 100")]
#[given("the user creates preset-derived Text, edits its width to 50 and accepts the edit")]
#[given(
    "Sketch2 contains Text linked to the 10 mm d0 model parameter and has 45 dimensions needed"
)]
#[given("the user opens the blue stacked fraction in Format Text")]
#[given(
    "Sketch2 contains two stacked fractions, a and b paragraphs with literal numeric prefixes, Text linked to d0, and Text with filename and two-decimal d0 fields"
)]
fn text_narrative_precondition(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text_narrative_precondition");
}

#[given("existing bold italic characters are selected in Format Text")]
#[given("the user created bold italic lowercase ab text and selected it in Format Text")]
fn select_existing_bold_italic_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "select_existing_bold_italic_text");
}

#[when("the user opens the font list and choose Arial")]
fn apply_arial_to_preview(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "apply_arial_to_preview");
}

#[then("the font field shows Arial and the preview changes")]
fn check_arial_preview(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "check_arial_preview");
}

#[when("the user opens the height list and choose 6.10 mm")]
fn apply_larger_height_to_preview(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "apply_larger_height_to_preview");
}

#[then("the preview enlarges and the height field shows 6.10 mm")]
fn check_enlarged_preview(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "check_enlarged_preview");
}

#[given("the selected Text preview and its formatting controls")]
#[given("the user entered lowercase ab in Format Text, selected the content and left width at 100")]
fn text19_open_selected_preview(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text19_open_selected_preview");
}

#[when("the user enables Underline and open Color")]
fn text19_enable_underline_open_color(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text19_enable_underline_open_color");
}

#[when("the user selects a blue basic swatch and accept Color")]
fn text19_choose_blue_and_accept_color(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text19_choose_blue_and_accept_color");
}

#[then("Format Text shows a blue swatch")]
fn text19_blue_swatch_shown(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text19_blue_swatch_shown");
}

#[when("the user replaces width 100 with separately entered digits 5 and 0 and press Tab")]
fn text19_replace_width_with_50(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text19_replace_width_with_50");
}
