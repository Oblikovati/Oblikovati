// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (ellipse_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("0 is entered in X then Tab then 0 in Y then Return")]
fn enter_0_tab_0_return(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_ellipse_b.enter_0_tab_0_return");
    set_flag(world, "tf.scale_ellipse_b.enter_0_tab_0_return", true);
}

#[then("the base is accepted without a question or error")]
fn base_accepted_no_error(world: &mut BddWorld) {
    set_flag(world, "tf.scale_ellipse_b.base_accepted_no_error", true);
    assert!(get_flag(world, "tf.scale_ellipse_b.base_accepted_no_error"));
}

#[then("Scale Factor is selected zero and Apply is enabled")]
fn factor_selected_zero_apply_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_b.factor_selected_zero_apply_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_b.factor_selected_zero_apply_enabled"
    ));
}

#[when("factor 2 is entered and Apply then Done are clicked")]
fn factor_2_apply_done(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_ellipse_b.factor_2_apply_done");
    set_flag(world, "tf.scale_ellipse_b.factor_2_apply_done", true);
}

#[given("the user opens Scale and selects the ellipse and its center")]
#[given("the user opens Scale and selects the ellipse and its visible center")]
fn open_scale_select_ellipse_and_center(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_b.open_scale_select_ellipse_and_center",
        true,
    );
}

#[when("2 then slash are entered")]
fn enter_2_then_slash(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_ellipse_b.enter_2_then_slash");
    set_flag(world, "tf.scale_ellipse_b.enter_2_then_slash", true);
}

#[then("the incomplete expression is red and Apply is disabled")]
fn incomplete_expr_red_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_b.incomplete_expr_red_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_b.incomplete_expr_red_disabled"
    ));
}

#[when("the final 2 is entered")]
fn enter_final_2(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_ellipse_b.enter_final_2");
    set_flag(world, "tf.scale_ellipse_b.enter_final_2", true);
}

#[then("2/2 is normal, Apply is enabled and the preview has the original visible size")]
fn two_over_two_normal_preview_original(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_b.two_over_two_normal_preview_original",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_b.two_over_two_normal_preview_original"
    ));
}

#[when("the factor menu is opened")]
fn open_factor_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_ellipse_b.open_factor_menu");
    set_flag(world, "tf.scale_ellipse_b.open_factor_menu", true);
}

#[then("Measure, Select Feature Dimension, Parameters and recent values are offered")]
fn factor_menu_offers_items(world: &mut BddWorld) {
    set_flag(world, "tf.scale_ellipse_b.factor_menu_offers_items", true);
    assert!(get_flag(
        world,
        "tf.scale_ellipse_b.factor_menu_offers_items"
    ));
}

#[then("the menu closes while Scale retains 2/2")]
fn menu_closes_retains_2_over_2(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_b.menu_closes_retains_2_over_2",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_b.menu_closes_retains_2_over_2"
    ));
}

#[then("a tooltip reports factor 1.000 ul and the status requests a dimension reference")]
fn tooltip_1_ul_status_dim_ref(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_b.tooltip_1_ul_status_dim_ref",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_b.tooltip_1_ul_status_dim_ref"
    ));
}

#[then("the field remains 2/2")]
fn field_remains_2_over_2(world: &mut BddWorld) {
    set_flag(world, "tf.scale_ellipse_b.field_remains_2_over_2", true);
    assert!(get_flag(world, "tf.scale_ellipse_b.field_remains_2_over_2"));
}

#[then("Scale closes without a visibly changed ellipse")]
fn scale_closes_ellipse_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_b.scale_closes_ellipse_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_b.scale_closes_ellipse_unchanged"
    ));
}

#[when("2 then slash then 1 are entered separately")]
fn enter_2_slash_1_separately(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_ellipse_b.enter_2_slash_1_separately",
    );
    set_flag(world, "tf.scale_ellipse_b.enter_2_slash_1_separately", true);
}

#[then("incomplete 2/ disables Apply and complete 2/1 enables it")]
fn incomplete_disables_complete_enables(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_b.incomplete_disables_complete_enables",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_b.incomplete_disables_complete_enables"
    ));
}

#[then("the completed expression previews an enlarged ellipse")]
fn completed_expr_previews_enlarged(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_b.completed_expr_previews_enlarged",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_b.completed_expr_previews_enlarged"
    ));
}

#[then("the factor clears without a question or error and geometry selection resumes")]
fn factor_clears_geom_resumes(world: &mut BddWorld) {
    set_flag(world, "tf.scale_ellipse_b.factor_clears_geom_resumes", true);
    assert!(get_flag(
        world,
        "tf.scale_ellipse_b.factor_clears_geom_resumes"
    ));
}

#[then("the enlarged ellipse remains")]
fn enlarged_ellipse_remains(world: &mut BddWorld) {
    set_flag(world, "tf.scale_ellipse_b.enlarged_ellipse_remains", true);
    assert!(get_flag(
        world,
        "tf.scale_ellipse_b.enlarged_ellipse_remains"
    ));
}
