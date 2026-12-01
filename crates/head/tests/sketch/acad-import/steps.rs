// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `features/sketch/acad-import/scenario.feature`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::{
    DXF_RELATIVE, FILE_PICKER_TITLE, OPTIONS_TITLE, assert_imported_curves_present,
    assert_no_imported_curves, click_acad_ribbon, click_in_window, close_measure, dxf_path,
    measure_imported_geometry, open_fixture_sketch1, press_f8, select_dxf_through_command,
    with_scratch,
};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAcadImportUnit, GuiAcadUnitMode};

#[given(
    "The MCAD Software has `fixtures/cad/empty-planar-sketch-right.opd` open with its YZ sketch being edited"
)]
fn given_empty_yz_sketch(world: &mut ApplicationWorld) {
    open_fixture_sketch1(world, "fixtures/cad/empty-planar-sketch-right.opd");
    world.expect_ready();
}

#[given(
    "`fixtures/cad/acad-import/drw/a.dxf` contains a 20 by 10 millimetre rectangle and a separate 3 millimetre radius circle"
)]
fn given_dxf_fixture_verified(_world: &mut ApplicationWorld) {
    let raw = std::fs::read_to_string(dxf_path(DXF_RELATIVE))
        .expect("expected readable fixtures/cad/acad-import/drw/a.dxf");
    assert!(raw.contains("LINE") && raw.contains("CIRCLE"));
}

#[given(
    "The MCAD Software has `fixtures/cad/acad-import/slot-five-dof.opd` open with Sketch1 being edited and 5 dimensions needed"
)]
fn given_slot_five_dof_sketch(world: &mut ApplicationWorld) {
    open_fixture_sketch1(world, "fixtures/cad/acad-import/slot-five-dof.opd");
    world.expect_dimensions_needed(5);
}

#[given(
    "the user imports `fixtures/cad/acad-import/drw/a.dxf` with Specify Units mm, Constrain End Points and Apply geometric constraints enabled"
)]
fn given_user_imports_with_constraints(world: &mut ApplicationWorld) {
    select_dxf_through_command(world, DXF_RELATIVE);
    click_in_window(world, OPTIONS_TITLE, "Specify Units");
    click_in_window(world, OPTIONS_TITLE, "Constrain End Points");
    click_in_window(world, OPTIONS_TITLE, "Apply geometric constraints");
    click_in_window(world, OPTIONS_TITLE, "Finish");
    world.pump(Vec::new());
    world.expect_dimensions_needed(13);
}

#[given("the user shows constraint glyphs and opens Measure on the imported geometry")]
fn given_user_shows_glyphs_and_opens_measure(world: &mut ApplicationWorld) {
    press_f8(world);
    assert!(
        !world.app().owner.sketch_constraint_marks().is_empty(),
        "expected constraint glyphs to be visible"
    );
    measure_imported_geometry(world);
}

#[when("I import the drawing with Specify Units set to mm and conversion options unchecked")]
fn when_import_with_specify_mm_unchecked(world: &mut ApplicationWorld) {
    select_dxf_through_command(world, DXF_RELATIVE);
    click_in_window(world, OPTIONS_TITLE, "Specify Units");
    let state = world.state().sketch_acad_import;
    assert_eq!(state.unit_mode, GuiAcadUnitMode::Specify);
    assert_eq!(state.specified_unit, GuiAcadImportUnit::Millimeters);
    assert!(!state.constrain_end_points);
    assert!(!state.apply_geometric_constraints);
    assert!(!state.import_parametric_constraints);
    click_in_window(world, OPTIONS_TITLE, "Finish");
    world.pump(Vec::new());
}

#[when("I measure their geometry")]
fn when_measure_their_geometry(world: &mut ApplicationWorld) {
    measure_imported_geometry(world);
}

#[when("I select `fixtures/cad/acad-import/drw/a.dxf` through the drawing import command")]
fn when_select_dxf_through_command(world: &mut ApplicationWorld) {
    select_dxf_through_command(world, DXF_RELATIVE);
}

#[when("I choose Specify Units")]
fn when_choose_specify_units(world: &mut ApplicationWorld) {
    click_in_window(world, OPTIONS_TITLE, "Specify Units");
}

#[when("I enable Constrain End Points")]
fn when_enable_constrain_end_points(world: &mut ApplicationWorld) {
    click_in_window(world, OPTIONS_TITLE, "Constrain End Points");
}

#[when("I disable Constrain End Points")]
fn when_disable_constrain_end_points(world: &mut ApplicationWorld) {
    click_in_window(world, OPTIONS_TITLE, "Constrain End Points");
}

#[when("I open drawing import and cancel the file-selection dialog")]
fn when_open_and_cancel_file_picker(world: &mut ApplicationWorld) {
    click_acad_ribbon(world);
    assert!(
        diagnostics::window_geometry(FILE_PICKER_TITLE).is_some(),
        "expected Open file picker"
    );
    click_in_window(world, FILE_PICKER_TITLE, "Cancel");
    world.pump(Vec::new());
}

#[when("I import `fixtures/cad/acad-import/drw/a.dxf` with conversion options unchecked")]
fn when_import_dxf_unchecked(world: &mut ApplicationWorld) {
    select_dxf_through_command(world, DXF_RELATIVE);
    click_in_window(world, OPTIONS_TITLE, "Finish");
    world.pump(Vec::new());
    assert_imported_curves_present(world);
}

#[when("I undo the import")]
fn when_undo_import(world: &mut ApplicationWorld) {
    world.undo();
}

#[when("I redo the import")]
fn when_redo_import(world: &mut ApplicationWorld) {
    world.redo();
}

#[when(
    "I select `fixtures/cad/acad-import/drw/a.dxf` and check Constrain End Points and Apply geometric constraints"
)]
fn when_select_and_check_constraints(world: &mut ApplicationWorld) {
    select_dxf_through_command(world, DXF_RELATIVE);
    click_in_window(world, OPTIONS_TITLE, "Constrain End Points");
    click_in_window(world, OPTIONS_TITLE, "Apply geometric constraints");
    let state = world.state().sketch_acad_import;
    assert!(state.constrain_end_points);
    assert!(state.apply_geometric_constraints);
}

#[when("I cancel the destination-options dialog")]
fn when_cancel_destination_options(world: &mut ApplicationWorld) {
    click_in_window(world, OPTIONS_TITLE, "Cancel");
    world.pump(Vec::new());
}

#[when("I reopen drawing import and select the same file")]
fn when_reopen_and_select_same_file(world: &mut ApplicationWorld) {
    select_dxf_through_command(world, DXF_RELATIVE);
}

#[when("I import `fixtures/cad/acad-import/drw/a.dxf` with Specify Units mm")]
fn when_import_with_specify_units_mm(world: &mut ApplicationWorld) {
    select_dxf_through_command(world, DXF_RELATIVE);
    click_in_window(world, OPTIONS_TITLE, "Specify Units");
}

#[when("I enable Constrain End Points and Apply geometric constraints")]
fn when_enable_end_points_and_geometric(world: &mut ApplicationWorld) {
    click_in_window(world, OPTIONS_TITLE, "Constrain End Points");
    click_in_window(world, OPTIONS_TITLE, "Apply geometric constraints");
}

#[when("I finish the import")]
fn when_finish_import(world: &mut ApplicationWorld) {
    click_in_window(world, OPTIONS_TITLE, "Finish");
    world.pump(Vec::new());
}

#[when("I show constraint glyphs and measure the imported geometry")]
fn when_show_glyphs_and_measure(world: &mut ApplicationWorld) {
    press_f8(world);
    assert!(
        !world.app().owner.sketch_constraint_marks().is_empty(),
        "expected constraint glyphs after showing constraints"
    );
    measure_imported_geometry(world);
}

#[when("I close Measure and press Ctrl+Z once")]
fn when_close_measure_and_undo_once(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
}

#[when("I press Ctrl+Z again")]
fn when_press_ctrl_z_again(world: &mut ApplicationWorld) {
    world.undo();
}

#[when("I press Ctrl+Y twice")]
fn when_press_ctrl_y_twice(world: &mut ApplicationWorld) {
    world.redo();
    assert_imported_curves_present(world);
    assert!(
        !world.state().sketch_constraints_shown,
        "expected first Ctrl+Y to restore geometry before constraint glyphs"
    );
    world.redo();
}

#[then("the rectangle and circle appear as continuous sketch curves")]
fn then_rect_and_circle_continuous(world: &mut ApplicationWorld) {
    assert_imported_curves_present(world);
}

#[then("the rectangle edges measure 20.000 mm and 10.000 mm")]
fn then_rect_edges_20_and_10_precise(_world: &mut ApplicationWorld) {
    with_scratch(|s| {
        assert!(
            s.measured_horiz_edge.contains("Length20.000mm"),
            "expected Length 20.000 mm, got {:?}",
            s.measured_horiz_edge
        );
        assert!(
            s.measured_vert_edge.contains("Length10.000mm"),
            "expected Length 10.000 mm, got {:?}",
            s.measured_vert_edge
        );
    });
}

#[then("the circle measures 3.000 mm radius and 6.000 mm diameter")]
fn then_circle_3_and_6_precise(_world: &mut ApplicationWorld) {
    with_scratch(|s| {
        assert!(
            s.measured_circle.contains("Radius3.000mm"),
            "expected Radius 3.000 mm, got {:?}",
            s.measured_circle
        );
        assert!(
            s.measured_circle.contains("Diameter6.000mm"),
            "expected Diameter 6.000 mm, got {:?}",
            s.measured_circle
        );
    });
}

#[then("the circle center is global X=0.000 mm, Y=30.000 mm, Z=5.000 mm")]
fn then_circle_center_precise(_world: &mut ApplicationWorld) {
    with_scratch(|s| {
        assert!(
            s.measured_circle_center
                .contains("PositionX0.000Y30.000Z5.000mm"),
            "expected global X=0.000 Y=30.000 Z=5.000 mm, got {:?}",
            s.measured_circle_center
        );
    });
}

#[then("the unit selector is enabled with mm initially shown")]
fn then_unit_selector_enabled_mm(world: &mut ApplicationWorld) {
    let state = world.state().sketch_acad_import;
    assert!(state.unit_selector_enabled());
    assert_eq!(state.specified_unit, GuiAcadImportUnit::Millimeters);
    let text = world.window_text(OPTIONS_TITLE);
    assert!(
        text.contains("mm"),
        "expected mm shown in options dialog, got {text:?}"
    );
}

#[then("Apply geometric constraints becomes available")]
fn then_apply_geo_available(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_acad_import
            .apply_geometric_constraints_enabled()
    );
}

#[then("Import parametric constraints becomes disabled")]
fn then_import_param_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world
            .state()
            .sketch_acad_import
            .import_parametric_constraints_enabled()
    );
}

#[then("Apply geometric constraints becomes disabled")]
fn then_apply_geo_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world
            .state()
            .sketch_acad_import
            .apply_geometric_constraints_enabled()
    );
}

#[then("Import parametric constraints becomes available")]
fn then_import_param_available(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_acad_import
            .import_parametric_constraints_enabled()
    );
}

#[then("the sketch returns to Ready without imported geometry")]
fn then_returns_to_ready_without_geometry(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(FILE_PICKER_TITLE).is_none());
    assert!(diagnostics::window_geometry(OPTIONS_TITLE).is_none());
    world.expect_ready();
    assert_no_imported_curves(world);
}

#[then("the imported rectangle and circle disappear")]
fn then_imported_disappear(world: &mut ApplicationWorld) {
    assert_no_imported_curves(world);
}

#[then("the rectangle and circle return together")]
fn then_rect_and_circle_return(world: &mut ApplicationWorld) {
    assert_imported_curves_present(world);
}

#[then("no imported rectangle or circle appears")]
fn then_no_imported_appears(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(OPTIONS_TITLE).is_none());
    assert_no_imported_curves(world);
}

#[then("the sketch remains at 5 dimensions needed")]
fn then_remains_at_5_dof(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(5);
}

#[then("Constrain End Points and Apply geometric constraints are unchecked")]
fn then_constraints_unchecked(world: &mut ApplicationWorld) {
    let state = world.state().sketch_acad_import;
    assert!(!state.constrain_end_points);
    assert!(!state.apply_geometric_constraints);
}

#[then("Apply geometric constraints is disabled")]
fn then_apply_geo_is_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world
            .state()
            .sketch_acad_import
            .apply_geometric_constraints_enabled()
    );
}

#[then("Import parametric constraints is available")]
fn then_import_param_is_available(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .sketch_acad_import
            .import_parametric_constraints_enabled()
    );
}

#[then("the rectangle and separate circle appear")]
fn then_rect_and_separate_circle_appear(world: &mut ApplicationWorld) {
    assert_imported_curves_present(world);
}

#[then("Ready reports 13 dimensions needed")]
fn then_ready_reports_13_dof(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(13);
}

#[then("the imported rectangle edges measure 20 mm and 10 mm at 90 degrees")]
fn then_rect_edges_20_10_90_deg(_world: &mut ApplicationWorld) {
    with_scratch(|s| {
        assert!(
            s.measured_horiz_edge.contains("Length20.000mm"),
            "expected Length 20.000 mm, got {:?}",
            s.measured_horiz_edge
        );
        assert!(
            s.measured_vert_edge.contains("Length10.000mm"),
            "expected Length 10.000 mm, got {:?}",
            s.measured_vert_edge
        );
        assert!(
            s.measured_corner_pair.contains("Angle90.00deg"),
            "expected Angle 90.00 deg, got {:?}",
            s.measured_corner_pair
        );
    });
}

#[then("the circle measures 3 mm radius and 6 mm diameter")]
fn then_circle_3_and_6(_world: &mut ApplicationWorld) {
    with_scratch(|s| {
        assert!(
            s.measured_circle.contains("Radius3.000mm"),
            "expected Radius 3.000 mm, got {:?}",
            s.measured_circle
        );
        assert!(
            s.measured_circle.contains("Diameter6.000mm"),
            "expected Diameter 6.000 mm, got {:?}",
            s.measured_circle
        );
    });
}

#[then("the circle center is global X=0 mm, Y=30 mm, Z=5 mm")]
fn then_circle_center(_world: &mut ApplicationWorld) {
    with_scratch(|s| {
        assert!(
            s.measured_circle_center
                .contains("PositionX0.000Y30.000Z5.000mm"),
            "expected global X=0.000 Y=30.000 Z=5.000 mm, got {:?}",
            s.measured_circle_center
        );
    });
}

#[then("the glyphs hide while the imported rectangle and circle remain")]
fn then_glyphs_hide_geometry_remains(world: &mut ApplicationWorld) {
    assert!(
        !world.state().sketch_constraints_shown,
        "expected constraint glyphs display to hide on first Ctrl+Z"
    );
    assert_imported_curves_present(world);
}

#[then("the status stays at 13 dimensions needed")]
fn then_status_stays_13(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(13);
}

#[then("the status returns to 5 dimensions needed")]
fn then_status_returns_5(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(5);
}

#[then("the imported geometry and constraint-glyph display return in order")]
fn then_geometry_and_glyphs_return(world: &mut ApplicationWorld) {
    assert_imported_curves_present(world);
    world.expect_dimensions_needed(13);
    assert!(
        world.state().sketch_constraints_shown,
        "expected Show All Constraints to return after second Ctrl+Y"
    );
    assert!(
        !world.app().owner.sketch_constraint_marks().is_empty(),
        "expected constraint glyphs to return after second Ctrl+Y"
    );
}
