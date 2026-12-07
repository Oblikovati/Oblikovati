// SPDX-License-Identifier: GPL-2.0-only
use super::super::super::{direction::preview_depth, replace_extrusion_distance};
use super::super::feature_count;
use super::{
    ApplicationWorld, EMPTY, add_named_preset, assert_distance, click_in_extrude, click_menu_row,
    menu_row, open_preset_menu, rename_preset,
};
use cucumber::{given, then, when};

const ORIGINAL: &str = "Saveddepth";
const RENAMED: &str = "Shortdepth";

#[given("for Revolve the long Y=0 sketch edge is the selected axis")]
fn axis_setup_applies_to_revolve(world: &mut ApplicationWorld) {
    if super::super::super::super::diagnostics::window_geometry("Revolution").is_some() {
        let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, [0., 0., 0.])
            .unwrap_or_else(|_| {
                crate::HeadWindow::navigate_view(
                    &mut world.app().window.native,
                    oblikovati_viewport::ViewportNavigation::Home { margin: 0.25 },
                )
                .unwrap();
                world.pump(Vec::new());
                crate::HeadWindow::model_pixel(&world.app().window.native, [0., 0., 0.]).unwrap()
            });
        if world
            .state()
            .revolve_preview
            .as_ref()
            .is_none_or(|p| p.request.axis.is_none())
        {
            world.click(pixel);
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
        world.run_in_window("Revolution", "1Axis");
        return;
    }
    // The Extrude example has an active rectangular preview and needs no axis.
    assert!(world.state().extrude_preview_active);
    world.run_in_window("Extrude", "1Profile");
}

fn active_preset_window() -> &'static str {
    if super::super::super::super::diagnostics::window_geometry("Revolution").is_some() {
        "Revolution"
    } else {
        "Extrude"
    }
}

fn replace_revolve_angle(world: &mut ApplicationWorld, value: &str) {
    let diag = super::super::super::super::diagnostics::window_geometry("Revolution").unwrap();
    let label = world.run_in_window("Revolution", "AngleA").clone();
    let field = super::super::super::super::diagnostics::pointer_pixels([
        diag.0[0] + diag.1[0] * 0.68,
        label.center()[1],
    ]);
    world.click(field);
    world.pump(Vec::new());
    world.key(oblikovati_viewport::ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(oblikovati_viewport::ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(value);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn click_in_revolve(world: &mut ApplicationWorld, label: &str) {
    let center = world.run_in_window("Revolution", label).center();
    world.click(super::super::super::super::diagnostics::pointer_pixels(
        center,
    ));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn open_revolve_preset_menu(world: &mut ApplicationWorld, selector: &str) {
    let row = world.run_in_window("Revolution", selector).center();
    let (origin, size) =
        super::super::super::super::diagnostics::window_geometry("Revolution").unwrap();
    let gear = super::super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0] - 20.,
        row[1],
    ]);
    world.hover(gear);
    world.click(gear);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn add_revolve_preset(world: &mut ApplicationWorld, current: &str, name: &str) {
    let row = world.run_in_window("Revolution", current).center();
    let plus = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == "+" && (run.center()[1] - row[1]).abs() < 6.)
        .expect("expected preset add button on Revolve row")
        .center();
    world.click(super::super::super::super::diagnostics::pointer_pixels(
        plus,
    ));
    world.pump(Vec::new());
    let label = world.run_in_window("Revolution", "Presetname").clone();
    let input = super::super::super::super::diagnostics::pointer_pixels([
        label.minimum[0] - 40.,
        label.center()[1],
    ]);
    world.hover(input);
    world.click(input);
    world.pump(Vec::new());
    world.key(oblikovati_viewport::ViewportPhysicalKey::A, true);
    world.key(oblikovati_viewport::ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(name);
    world.pump(Vec::new());
    click_in_revolve(world, "Savepreset");
}

#[when("the user saves the draft using the preset row add button and gives it a unique name")]
fn save_new_preset(world: &mut ApplicationWorld) {
    if active_preset_window() == "Revolution" {
        add_revolve_preset(world, EMPTY, "Saved depth");
        world.run_in_window("Revolution", ORIGINAL);
        return;
    }
    assert_distance(world, "10.00 mm");
    add_named_preset(world, EMPTY, "Saved depth");
    world.run_in_window("Extrude", ORIGINAL);
}

fn open_preset_combo_row(world: &mut ApplicationWorld, window: &str, trigger: &str, target: &str) {
    for _ in 0..3 {
        if window == "Revolution" {
            click_in_revolve(world, trigger);
        } else {
            click_in_extrude(world, trigger);
        }
        if world
            .frame
            .runs
            .iter()
            .any(|row| row.text == target && world.frame.is_popup_row(row))
        {
            return;
        }
    }
}

#[then("the named preset is selectable from the preset list")]
fn select_original_preset(world: &mut ApplicationWorld) {
    let window = active_preset_window();
    open_preset_combo_row(world, window, ORIGINAL, ORIGINAL);
    click_menu_row(world, ORIGINAL);
    if window == "Extrude" {
        assert_distance(world, "10.00 mm");
    }
}

#[when("the user changes the main value and chooses Save Current")]
fn save_edited_distance(world: &mut ApplicationWorld) {
    if active_preset_window() == "Revolution" {
        replace_revolve_angle(world, "45 deg");
        open_revolve_preset_menu(world, ORIGINAL);
        click_menu_row(world, "SaveCurrent");
        return;
    }
    replace_extrusion_distance(world, "8");
    open_preset_menu(world, ORIGINAL);
    click_menu_row(world, "SaveCurrent");
}

#[when("the user reselects the saved preset")]
fn reselect_updated_preset(world: &mut ApplicationWorld) {
    if active_preset_window() == "Revolution" {
        replace_revolve_angle(world, "30 deg");
        open_preset_combo_row(world, "Revolution", ORIGINAL, EMPTY);
        click_menu_row(world, EMPTY);
        world.pump(Vec::new());
        open_preset_combo_row(world, "Revolution", EMPTY, ORIGINAL);
        click_menu_row(world, ORIGINAL);
        world.pump(Vec::new());
        return;
    }
    replace_extrusion_distance(world, "6");
    open_preset_combo_row(world, "Extrude", ORIGINAL, EMPTY);
    click_menu_row(world, EMPTY);
    world.pump(Vec::new());
    assert_distance(world, "6");
    open_preset_combo_row(world, "Extrude", EMPTY, ORIGINAL);
    click_menu_row(world, ORIGINAL);
    world.pump(Vec::new());
}

#[then("the saved value is restored into the panel")]
fn assert_eight_millimetres(world: &mut ApplicationWorld) {
    if active_preset_window() == "Revolution" {
        let preview = world
            .state()
            .revolve_preview
            .expect("expected revolve preview");
        assert_eq!(preview.request.angle, "45 deg");
        assert_eq!(feature_count(world), 0);
        return;
    }
    world.run_in_window("Extrude", "8");
    assert_distance(world, "8");
    assert_eq!(preview_depth(world), [0., 0.8]);
    assert_eq!(feature_count(world), 0);
}

#[when("the user chooses Rename Current and enters a different name")]
fn rename_current_preset(world: &mut ApplicationWorld) {
    if active_preset_window() == "Revolution" {
        open_revolve_preset_menu(world, ORIGINAL);
        click_menu_row(world, "RenameCurrent");
        world.key(oblikovati_viewport::ViewportPhysicalKey::A, true);
        world.type_text("Short depth");
        click_in_revolve(world, "Savepreset");
        world.run_in_window("Revolution", RENAMED);
        return;
    }
    rename_preset(world, ORIGINAL, "Short depth");
    world.run_in_window("Extrude", RENAMED);
}

#[then("the list uses the new name for the same stored settings")]
fn check_renamed_preset(world: &mut ApplicationWorld) {
    if active_preset_window() == "Revolution" {
        replace_revolve_angle(world, "20 deg");
        click_in_revolve(world, RENAMED);
        menu_row(world, RENAMED);
        assert!(
            !world
                .frame
                .runs
                .iter()
                .any(|row| row.text == ORIGINAL && world.frame.is_popup_row(row))
        );
        click_menu_row(world, RENAMED);
        assert_eight_millimetres(world);
        return;
    }
    replace_extrusion_distance(world, "5");
    click_in_extrude(world, RENAMED);
    menu_row(world, RENAMED);
    assert!(
        !world
            .frame
            .runs
            .iter()
            .any(|row| row.text == ORIGINAL && world.frame.is_popup_row(row))
    );
    click_menu_row(world, RENAMED);
    assert_eight_millimetres(world);
}
