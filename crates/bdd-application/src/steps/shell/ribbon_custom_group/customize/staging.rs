// SPDX-License-Identifier: GPL-2.0-only
//! Selection, transfer, order, and options of the rows.

use super::{
    drive::{self, Press, choose_category, choose_target, point_at_source, point_at_staged, press},
    view::{CustomizeView, check, same},
    wording::{category_in, commands_in, targets_in},
};
use crate::world::BddWorld;
use cucumber::{gherkin::Step, when};

#[when(regex = r"^the user (?:selects|clicks) [^,]* in the (?:available|source)[a-z ]*$")]
#[when(regex = r#"^the user selects "2D Sketches"$"#)]
fn click_source(world: &mut BddWorld, step: &Step) {
    for row in commands_in(&step.value) {
        point_at_source(world, row, Press::Click);
    }
}

#[when(
    regex = r"^the user double-clicks .* in (?:the (?:available|source)[a-z ]*(?: for Part Tools)?|All Commands)(?: again)?$"
)]
fn double_click_source(world: &mut BddWorld, step: &Step) {
    for row in commands_in(&step.value) {
        let view = CustomizeView::read(world).expect("Customize dialog");
        let wanted = view.staged.len() + 1;
        point_at_source(world, row, Press::DoubleClick);
        // The transfer moves the next rows up, thus their places are not valid before it.
        check(world, "staged row", |view| same(view.staged.len(), wanted));
    }
}

#[when(regex = r"^the user right-clicks .* in the available commands list$")]
fn right_click_source(world: &mut BddWorld, step: &Step) {
    point_at_source(world, commands_in(&step.value)[0], Press::RightClick);
}

#[when(
    regex = r"^the user (?:selects|clicks) [^,]* in the (?:custom panel|target|staged target) list$"
)]
fn click_staged(world: &mut BddWorld, step: &Step) {
    point_at_staged(world, commands_in(&step.value)[0], Press::Click);
}

#[when("the user clicks the command name in the target row")]
fn click_first_staged(world: &mut BddWorld) {
    let view = CustomizeView::read(world).expect("Customize dialog");
    let name = view.staged_names().first().map(|name| (*name).to_owned());
    point_at_staged(world, &name.expect("a staged row"), Press::Click);
}

#[when(regex = r"^the user double-clicks .* in the (?:custom panel list|target)$")]
fn double_click_staged(world: &mut BddWorld, step: &Step) {
    point_at_staged(world, commands_in(&step.value)[0], Press::DoubleClick);
}

#[when(regex = r"^the user right-clicks .* name in the target list$")]
fn right_click_staged(world: &mut BddWorld, step: &Step) {
    point_at_staged(world, commands_in(&step.value)[0], Press::RightClick);
}

#[when(
    regex = r"^the user clicks the (?:right transfer|add transfer|add command|transfer-to-target|remove command|left transfer|up ordering|down ordering|target list move-up) button.*$"
)]
fn click_transfer(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    let button = if text.contains("up ") || text.contains("move-up") {
        "Up"
    } else if text.contains("down ") {
        "Down"
    } else if text.contains("remove") || text.contains("left") {
        "Remove from panel"
    } else {
        "Add to panel"
    };
    let times = if text.ends_with("twice") { 2 } else { 1 };
    (0..times).for_each(|_| press(world, button));
}

#[when("the user adds \"2D Sketches\" to Part Tools")]
#[when("the user adds \"2D Sketches\" to the Assembly | Design target")]
#[when("the user adds \"2D Sketches\" to the Part Manage custom panel")]
#[when("the user adds \"2D Sketches\" to the Part Tools custom panel")]
#[when("the user adds \"2D Sketches\" to the Part | Tools target without applying")]
#[when("the user adds \"2D Sketches\" to the custom panel")]
#[when("the user adds \"2D Sketches\" to the custom panel and clicks \"Apply\"")]
#[when("the user adds \"2D Sketches\" to the custom panel list")]
#[when("the user adds \"2D Sketches\" to the custom panel without applying")]
#[when("the user adds \"2D Sketches\", a separator, and \"3D Annotations\" in that order")]
#[when("the user adds \"3D Annotations\" to Part Manage")]
#[when("the user adds \"3D Annotations\" to its custom panel")]
#[when("the user adds \"3D Annotations\" to the custom panel and clicks \"Cancel\"")]
#[when("the user adds \"Circle (Center Point)\" and a separator to the custom panel list")]
#[when("the user adds 2D Sketches to the Part Tools target")]
#[when("the user adds 2D Sketches to the custom-panel target")]
#[when("the user adds 2D Sketches to the target list")]
#[when("the user stages \"2D Sketches\" in the custom panel")]
#[when("the user stages 2D Sketches on Part Manage")]
#[when("the user stages 2D Sketches on Part Tools")]
fn add_rows(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    if let Some(target) = targets_in(text).first() {
        show_target(world, target);
    }
    drive::add(world, &commands_in(text));
    press_named(world, text);
}

/// "... and clicks "Apply"" ends the step with a button.
fn press_named(world: &mut BddWorld, text: &str) {
    let Some((_, button)) = text.split_once("clicks ") else {
        return;
    };
    press(world, button.trim_matches('"'));
}

fn show_target(world: &mut BddWorld, target: &str) {
    if CustomizeView::read(world).expect("Customize dialog").target != target {
        choose_target(world, target);
    }
}

#[when("the user removes \"3D Annotations\" with the left transfer button")]
#[when("the user removes 2D Sketches from the Part Tools target")]
#[when("the user removes 2D Sketches from the target list")]
#[when("the user removes Measure from the custom panel and clicks OK")]
#[when("the user removes the separator and the circle command from the custom panel list")]
fn remove_rows(world: &mut BddWorld, step: &Step) {
    drive::remove(world, &commands_in(&step.value));
    if step.value.ends_with("clicks OK") {
        press(world, "OK");
    }
}

#[when(
    regex = r"^the user selects .* (?:row|\S+) and clicks the (?:up arrow|add button|remove command button)$"
)]
fn click_row_then_button(world: &mut BddWorld, step: &Step) {
    let row = commands_in(&step.value)[0];
    if step.value.contains("add button") {
        return drive::add(world, &[row]);
    }
    if step.value.contains("remove") {
        return drive::remove(world, &[row]);
    }
    point_at_staged(world, row, Press::Click);
    press(world, "Up");
}

#[when(
    regex = r#"^the user (?:selects|returns to|switches) (?:the target (?:back )?to Part \w+|(?:the )?"?(?:Part|Assembly) .*target)$"#
)]
fn select_target(world: &mut BddWorld, step: &Step) {
    let targets = targets_in(&step.value);
    choose_target(world, targets.first().expect("a custom panel in the step"));
}

#[when(
    regex = r#"^the user (?:selects|chooses|changes|returns) .*(?:command category|command source|command source to .*|Commands again)$"#
)]
fn select_category(world: &mut BddWorld, step: &Step) {
    choose_category(
        world,
        category_in(&step.value).expect("a command category in the step"),
    );
}

#[when("the user checks Large and Text for that command")]
#[when("the user checks Large on the \"2D Sketches\" row")]
#[when("the user checks its Large and Text options")]
#[when("the user clicks the staged 2-D Drawing Large checkbox")]
#[when("the user selects \"Large\" and leaves \"Text\" clear for the command")]
#[when("the user selects \"Large\" for the same command")]
#[when("the user selects \"Text\" and leaves \"Large\" clear for the command")]
#[when("the user selects the \"Large\" checkbox for \"3D Annotations\"")]
#[when(regex = r#"^both commands have "Large" and "Text" clear$"#)]
fn set_options(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    let view = CustomizeView::read(world).expect("Customize dialog");
    let staged: Vec<String> = view.staged_names().iter().map(|it| (*it).into()).collect();
    let named = commands_in(text).first().map(|row| vec![(*row).to_owned()]);
    let is_command = |row: &String| row != super::wording::SEPARATOR;
    let rows = named.unwrap_or_else(|| staged.into_iter().filter(is_command).collect());
    world.shell.rows_in_hand.clone_from(&rows);
    for row in rows {
        for (option, on) in options_in(text) {
            drive::set_option(world, &row, option, on);
        }
    }
}

/// The options that a step names, and if the check box must be on.
fn options_in(text: &str) -> Vec<(&'static str, bool)> {
    let named = ["Large", "Text"]
        .into_iter()
        .filter(|option| text.contains(option));
    let clear = |option: &str| {
        text.contains(&format!("leaves \"{option}\"")) || text.starts_with("both commands")
    };
    named.map(|option| (option, !clear(option))).collect()
}
