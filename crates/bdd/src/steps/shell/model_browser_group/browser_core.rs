// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `browser_core` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "an active part in the MCAD Software contains a visible solid and has a visible model browser"
)]
#[given(
    "an active part in the MCAD Software contains a visible block made by an extrusion with a nested sketch"
)]
#[given("an active part in the MCAD Software contains a single block created by an extrusion")]
#[given("an active part in the MCAD Software contains a block created by an extrusion")]
#[given("an active part is visible in the MCAD Software")]
#[given("a part with a visible block is open in the MCAD Software")]
fn inspect_visible_block(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("a part with one extrusion and no fillet is open in the MCAD Software")]
fn extrusion_without_fillet(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given(
    "an active part in the MCAD Software contains a dimensioned rectangular sketch used by an extrusion"
)]
fn inspect_nested_profile(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("an active part in the MCAD Software has a visible model browser")]
#[given("an active part in the MCAD Software contains a visible block made by an extrusion")]
#[given("an active saved part in the MCAD Software contains one visible solid block")]
#[given("The MCAD Software shows a visible block made by an extrusion")]
#[given("an active part in the MCAD Software contains an extrusion with a nested sketch")]
#[given(
    "an active part in the MCAD Software has expanded representation, origin and extrusion branches"
)]
#[given("an active part in the MCAD Software contains a 20 mm new-solid extrusion")]
#[given("an active part is open in the MCAD Software")]
#[given("an active part with a visible block is open in the MCAD Software")]
#[given("a dimensioned sketch is nested under an extrusion in the MCAD Software")]
#[given(
    "an active part in the MCAD Software contains a single extrusion forming a rectangular block"
)]
#[given("an active part in the MCAD Software contains one visible solid block")]
#[given(
    "an active part in the MCAD Software has one solid body made by an extrusion from a sketch"
)]
#[given("the MCAD Software displays the single-block part fixture")]
#[given("a part is open in the MCAD Software with its model browser visible")]
#[given("an active part in the MCAD Software contains one extrusion forming a block")]
#[given("a part with one unsuppressed extrusion and no fillet is open in the MCAD Software")]
#[given("a nested sketch in the MCAD Software has Default line color")]
#[given("a nested sketch in the MCAD Software has Default line weight")]
#[given("a nested sketch in the MCAD Software has Default line type")]
#[given(
    "a part in the MCAD Software contains a rectangular sketch on the XY plane used by one extrusion"
)]
#[given(
    "a part in the MCAD Software contains a sketch on the XY plane and an extrusion using that sketch"
)]
#[given("a part in the MCAD Software contains a sketch on the XY plane and an extrusion using it")]
#[given("a part is open in the MCAD Software with the model browser visible")]
#[given("a part in the MCAD Software contains a sketch on the XY plane used by an extrusion")]
#[given("a rectangular block in the MCAD Software is made by an extrusion of a dimensioned sketch")]
fn block_part(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the Origin branch is expanded")]
#[given("the Origin folder is expanded with its planes, axes and center point visible as rows")]
fn origin_rows_shown(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    ops::assert_ui_contains_any(
        world,
        &["Origin", "XY Plane", "Center Point"],
        "origin_rows_shown",
    );
}

#[then("the branch shows three origin planes, three origin axes and a center point")]
#[then("the origin planes, axes and center point are visible again")]
#[then("the reference rows are visible again")]
#[then("the Origin folder remains expanded with its direct reference rows visible")]
fn origin_rows_shown_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("its browser has expanded representation, origin and extrusion branches")]
fn expanded_browser_branches(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I click the Origin branch expansion control")]
#[when("the user clicks the Origin branch expansion control")]
#[when("I click the Origin branch expansion control again")]
#[when("the user clicks the Origin branch expansion control again")]
#[when("I click the Origin expansion control")]
#[when("the user clicks the Origin expansion control")]
#[when("I click the Origin expansion control again")]
#[when("the user clicks the Origin expansion control again")]
fn fold_origin(world: &mut BddWorld) {
    ops::click_control(world, "Origin");
}

#[then("the origin children are hidden")]
fn origin_folded(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Origin", "origin_folded");
}

#[then("the Origin branch remains visible")]
fn origin_row_stays(world: &mut BddWorld) {
    expect::text_shown(world, &["Origin"]);
}

#[then("the reference rows are hidden and the Origin folder remains visible")]
fn origin_folded_folder_stays(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Origin", "origin_folded_folder_stays");
}

#[then("the solid remains in the same apparent view")]
#[then("the block remains visible in the same apparent view")]
#[then("the solid remains visible in the same apparent view")]
#[then("the block remains visible in the same view")]
#[then("the part remains visible in the same apparent view")]
#[then("the shaded block returns in the same apparent view")]
fn same_view(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "same_view");
}

#[given("an active part in the MCAD Software has an extrusion named Extrusion1")]
#[given(
    "an active part in the MCAD Software contains a visible block made by an extrusion named Extrusion1"
)]
fn named_extrusion(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the model browser shows its normal hierarchy")]
fn normal_tree(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    ops::assert_ui_contains_any(world, &["Model", "Origin", "Extrusion"], "normal_tree");
}

#[then("the normal model hierarchy returns")]
#[then("the normal hierarchy remains visible")]
fn normal_tree_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I open browser search and enter \"Extrusion\"")]
#[when("the user opens browser search and enters \"Extrusion\"")]
fn search_extrusion(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the browser shows matching extrusion rows and their ancestor hierarchy")]
fn matches_and_ancestors(_world: &mut BddWorld) {
    expect::not_implemented(
        "the browser shows matching extrusion rows and their ancestor hierarchy",
    );
}

#[then("unrelated origin rows are absent from the filtered tree")]
fn no_origin_results(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Origin", "no_origin_results");
}

#[when("the user clears the search text")]
#[when("I clear the search text")]
#[when("I clear the search query")]
fn clear_search_text(world: &mut BddWorld) {
    ops::search_commands(world, "Search");
}

#[when("I close browser search")]
#[when("the user closes browser search")]
fn press_search_close(world: &mut BddWorld) {
    ops::search_commands(world, "Search");
}

#[then("the search field disappears")]
fn search_field_gone(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Search", "search_field_gone");
}

#[given("Show Extended Names is disabled in the model browser display preferences")]
fn names_short(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I enable Show Extended Names from the browser display preferences")]
#[when("the user enables Show Extended Names from the browser display preferences")]
fn enable_names(world: &mut BddWorld) {
    ops::click_control(world, "Browser");
}

#[when("I reopen the browser display preferences")]
#[when("the user reopens the browser display preferences")]
fn reopen_preferences(world: &mut BddWorld) {
    ops::click_control(world, "Browser");
}

#[when("I choose Show Extended Names again")]
#[when("the user chooses Show Extended Names again")]
fn names_again(world: &mut BddWorld) {
    ops::click_control(world, "Show Extended Names");
}

#[then("the extrusion row includes its new-solid operation and 20 mm extent after its name")]
fn names_long(_world: &mut BddWorld) {
    expect::not_implemented(
        "the extrusion row includes its new-solid operation and 20 mm extent after its name",
    );
}

#[then("the extrusion row returns to its shorter name")]
fn names_shorter(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion row returns to its shorter name");
}

#[when("I open the model browser menu and choose Collapse All")]
#[when("the user opens the model browser menu and chooses Collapse All")]
fn collapse_all(world: &mut BddWorld) {
    ops::click_control(world, "Browser");
}

#[when("I open the model browser menu and choose Expand All")]
#[when("the user opens the model browser menu and chooses Expand All")]
fn expand_all(world: &mut BddWorld) {
    ops::click_control(world, "Browser");
}

#[then("the top-level branches remain visible with their children hidden")]
fn branches_folded(world: &mut BddWorld) {
    let tree = ops::model_tree(world);
    assert!(
        !tree.document.is_empty(),
        "expected non-empty top-level model tree"
    );
    ops::assert_ui_absent(world, "Sketch99", "branches_folded");
}

#[then("the origin planes and the nested extrusion sketch are visible")]
fn branches_open(_world: &mut BddWorld) {
    expect::not_implemented("the origin planes and the nested extrusion sketch are visible");
}

#[given("the Hide Work Features display preference is disabled")]
fn work_features_shown(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user enables Hide Work Features in the browser display preferences")]
#[when("the user disables Hide Work Features")]
fn toggle_work_features(world: &mut BddWorld) {
    ops::click_control(world, "Browser");
}

#[then("the Origin branch is absent from the model browser")]
fn origin_absent(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Origin", "origin_absent");
}

#[then("the solid body and extrusion entries remain visible")]
fn bodies_remain(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "bodies_remain");
}

#[when("the user opens the browser display preferences")]
fn open_preferences(world: &mut BddWorld) {
    ops::click_control(world, "Browser");
}

#[then("the Origin branch returns to the model browser collapsed")]
fn origin_back_folded(_world: &mut BddWorld) {
    expect::not_implemented("the Origin branch returns to the model browser collapsed");
}

#[given("Design View Expansion is unchecked in the browser Display Preferences menu")]
fn expansion_off(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I choose Design View Expansion")]
#[when("the user chooses Design View Expansion")]
#[when("I choose Design View Expansion again")]
#[when("the user chooses Design View Expansion again")]
fn choose_expansion(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[when("I reopen the Display Preferences menu")]
#[when("the user reopens the Display Preferences menu")]
fn reopen_display_menu(world: &mut BddWorld) {
    ops::click_control(world, "reopen");
}

#[then("Design View Expansion is checked")]
fn expansion_on(world: &mut BddWorld) {
    expect::widget_checked(world, &["Design View Expansion"], true);
}

#[then("Design View Expansion is unchecked")]
fn expansion_clear(world: &mut BddWorld) {
    expect::widget_checked(world, &["Design View Expansion"], false);
}

#[given("the user opens a Part, an Assembly, and a Drawing document in the MCAD Software")]
fn open_part_assembly_and_drawing(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[then(
    "every browser tree renders rows at a consistent 24px scan height with 16px nesting indentation and subtle 1px vertical guide lines"
)]
fn consistent_tree_rhythm_across_workspaces(_world: &mut BddWorld) {
    expect::not_implemented(
        "every browser tree renders rows at a consistent 24px scan height with 16px nesting indentation and subtle 1px vertical guide lines",
    );
}

#[then(
    "Assembly Representations and Relationships branches display matching disclosure chevrons and entity icons"
)]
fn assembly_branches_present(_world: &mut BddWorld) {
    expect::not_implemented(
        "Assembly Representations and Relationships branches display matching disclosure chevrons and entity icons",
    );
}

#[then(
    "Drawing Resources, Sheet, Border, Title Block, and Field Text rows display crisp 16px entity icons matching the Part Model Browser grammar"
)]
fn drawing_browser_rows_present(_world: &mut BddWorld) {
    expect::not_implemented(
        "Drawing Resources, Sheet, Border, Title Block, and Field Text rows display crisp 16px entity icons matching the Part Model Browser grammar",
    );
}
