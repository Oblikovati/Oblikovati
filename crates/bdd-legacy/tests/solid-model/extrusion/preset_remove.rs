// SPDX-License-Identifier: GPL-2.0-only
use super::super::super::{direction::preview_depth, replace_extrusion_distance};
use super::super::feature_count;
use super::{
    ApplicationWorld, EMPTY, add_named_preset, assert_distance, click_in_extrude, click_menu_row,
    menu_row, open_preset_menu,
};
use cucumber::{given, then, when};

const FIRST: &str = "Firstdepth";
const SECOND: &str = "Seconddepth";

fn is_revolve_open() -> bool {
    super::super::super::super::diagnostics::window_geometry("Revolution").is_some()
}

fn click_revolve_item(world: &mut ApplicationWorld, label: &str) {
    let center = world.run_in_window("Revolution", label).center();
    world.click(super::super::super::super::diagnostics::pointer_pixels(
        center,
    ));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn replace_revolve_angle(world: &mut ApplicationWorld, value: &str) {
    let (origin, size) =
        super::super::super::super::diagnostics::window_geometry("Revolution").unwrap();
    let label = world.run_in_window("Revolution", "AngleA").clone();
    let field = super::super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0] * 0.56,
        label.center()[1],
    ]);
    world.hover(field);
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

fn add_revolve_named(world: &mut ApplicationWorld, current: &str, name: &str) {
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
    world.click(input);
    world.pump(Vec::new());
    world.key(oblikovati_viewport::ViewportPhysicalKey::A, true);
    world.key(oblikovati_viewport::ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(name);
    world.pump(Vec::new());
    click_revolve_item(world, "Savepreset");
}

fn open_revolve_gear(world: &mut ApplicationWorld, selector: &str) {
    let row = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == selector && !world.frame.is_popup_row(run))
        .unwrap_or_else(|| panic!("expected non-popup {selector:?} in Revolution"))
        .center();
    let plus = world
        .frame
        .runs
        .iter()
        .find(|run| {
            run.text == "+"
                && !world.frame.is_popup_row(run)
                && (run.center()[1] - row[1]).abs() < 6.
        })
        .expect("expected preset add (+) button on Revolve row")
        .center();
    let icons = super::super::super::super::ribbon_appearance::icon_quads::icon_quads_inside((
        [plus[0] + 4., plus[1] - 14.],
        [plus[0] + 64., plus[1] + 14.],
    ));
    let [(lo, hi)] = icons.as_slice() else {
        panic!("expected one gear to the right of Revolve preset add button: {icons:?}");
    };
    let gear = super::super::super::super::diagnostics::pointer_pixels([
        (lo[0] + hi[0]) * 0.5,
        (lo[1] + hi[1]) * 0.5,
    ]);
    world.hover(gear);
    super::super::super::viewport_interaction::click_at(world, gear);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given(
    "the user saves two uniquely named presets and selects the first in the command's Properties panel"
)]
fn save_two_presets(world: &mut ApplicationWorld) {
    if is_revolve_open() {
        replace_revolve_angle(world, "90 deg");
        add_revolve_named(world, EMPTY, "First depth");
        for _ in 0..3 {
            replace_revolve_angle(world, "45 deg");
            for _ in 0..6 {
                if world
                    .state()
                    .revolve_preview
                    .as_ref()
                    .is_some_and(|p| p.request.angle == "45 deg")
                {
                    break;
                }
                world.pump(Vec::new());
            }
            if world
                .state()
                .revolve_preview
                .as_ref()
                .is_some_and(|p| p.request.angle == "45 deg")
            {
                break;
            }
        }
        assert_eq!(
            world
                .state()
                .revolve_preview
                .as_ref()
                .map(|p| p.request.angle.as_str()),
            Some("45 deg")
        );
        add_revolve_named(world, FIRST, "Second depth");
        for _ in 0..3 {
            click_revolve_item(world, SECOND);
            if world
                .frame
                .runs
                .iter()
                .any(|row| row.text == FIRST && world.frame.is_popup_row(row))
            {
                let pt = super::super::super::super::diagnostics::pointer_pixels(
                    menu_row(world, FIRST).center(),
                );
                world.hover(pt);
                super::super::super::viewport_interaction::click_at(world, pt);
                world.pump(Vec::new());
                world.pump(Vec::new());
                if super::super::super::super::world::squeezed(&world.window_text("Revolution"))
                    .contains(FIRST)
                    && !world.frame.runs.iter().any(|r| world.frame.is_popup_row(r))
                {
                    break;
                }
            }
        }
        world.run_in_window("Revolution", FIRST);
        return;
    }
    replace_extrusion_distance(world, "8");
    add_named_preset(world, EMPTY, "First depth");
    replace_extrusion_distance(world, "6");
    add_named_preset(world, FIRST, "Second depth");
    click_in_extrude(world, SECOND);
    click_menu_row(world, FIRST);
    assert_distance(world, "8");
    menu_is_closed_and_preview_is_valid(world, 0.8);
}

#[when("the user chooses Delete Current and confirms removal if prompted")]
fn remove_first_preset(world: &mut ApplicationWorld) {
    let window = if is_revolve_open() {
        "Revolution"
    } else {
        "Extrude"
    };
    for _ in 0..3 {
        if !super::super::super::super::world::squeezed(&world.window_text(window)).contains(FIRST)
        {
            break;
        }
        if window == "Revolution" {
            open_revolve_gear(world, FIRST);
            let point = super::super::super::super::diagnostics::pointer_pixels(
                menu_row(world, "DeleteCurrent").center(),
            );
            world.hover(point);
            super::super::super::viewport_interaction::click_at(world, point);
        } else {
            open_preset_menu(world, FIRST);
            click_menu_row(world, "DeleteCurrent");
        }
        for _ in 0..8 {
            if !super::super::super::super::world::squeezed(&world.window_text(window))
                .contains(FIRST)
                && !world.frame.runs.iter().any(|r| world.frame.is_popup_row(r))
            {
                break;
            }
            world.pump(Vec::new());
        }
    }
    assert!(
        !super::super::super::super::world::squeezed(&world.window_text(window)).contains(FIRST),
        "expected {FIRST} deleted from {window}"
    );
    world.run_in_window(window, EMPTY);
}

#[then("that name is absent from the preset list")]
fn first_preset_is_absent(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        if is_revolve_open() {
            click_revolve_item(world, EMPTY);
        } else {
            click_in_extrude(world, EMPTY);
        }
        if world
            .frame
            .runs
            .iter()
            .any(|row| row.text == EMPTY && world.frame.is_popup_row(row))
        {
            break;
        }
    }
    menu_row(world, EMPTY);
    assert!(
        !world
            .frame
            .runs
            .iter()
            .any(|row| row.text == FIRST && world.frame.is_popup_row(row))
    );
}

#[then("other presets remain available")]
fn second_preset_keeps_its_settings(world: &mut ApplicationWorld) {
    if is_revolve_open() {
        click_menu_row(world, SECOND);
        world.run_in_window("Revolution", SECOND);
        let preview = world
            .state()
            .revolve_preview
            .expect("expected revolve preview");
        assert_eq!(preview.request.angle, "45 deg");
        return;
    }
    click_menu_row(world, SECOND);
    world.run_in_window("Extrude", SECOND);
    assert_distance(world, "6");
    menu_is_closed_and_preview_is_valid(world, 0.6);
}

fn menu_is_closed_and_preview_is_valid(world: &mut ApplicationWorld, depth: f32) {
    assert!(
        !world
            .frame
            .runs
            .iter()
            .any(|row| world.frame.is_popup_row(row))
    );
    assert_eq!(preview_depth(world), [0., depth]);
    assert_eq!(feature_count(world), 0);
    assert!(world.state().undo_labels.is_empty());
    assert!(world.run_is_enabled("OK"));
}
