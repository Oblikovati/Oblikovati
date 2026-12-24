// SPDX-License-Identifier: GPL-2.0-only
//! Checks of the command lists, the custom panel, and the buttons of the dialog.

use super::{
    drive::TARGET,
    setup::rows_of,
    view::{CustomizeView, check, dialog_button, same},
    wording::{SEPARATOR, category_in, commands_in, targets_in},
};
use crate::{
    steps::{
        expect,
        shell::live_controls::{control, eventually},
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, then};

pub(super) fn expect_empty(world: &BddWorld) {
    check(world, "custom panel", |view| {
        same(view.staged_names(), Vec::new())
    });
}

/// Nothing is staged: no mark on a custom panel, and the buttons that apply are gray.
pub(super) fn expect_no_change(world: &BddWorld) {
    // The mark is only on the Ribbon page; the buttons are below each page.
    if control(world, "list item", TARGET).is_ok() {
        expect_pending(world, false);
    }
    expect_buttons(world, &["OK", "Cancel", "Apply"], false);
}

pub(super) fn expect_pending(world: &BddWorld, pending: bool) {
    check(world, "pending mark of the custom panel", |view| {
        same(view.pending, pending)
    });
}

pub(super) fn expect_buttons(world: &BddWorld, names: &[&str], enabled: bool) {
    for name in names {
        eventually("button of the dialog", || {
            let shown = dialog_button(world, name)?.enabled;
            same(shown, enabled).map_err(|cause| format!("{name:?} enabled: {cause}"))
        });
    }
}

/// The custom panel in the text, if the step names one, is the one that the dialog shows.
fn expect_target_named(world: &BddWorld, text: &str) {
    if let Some(target) = targets_in(text).first() {
        check(world, "custom panel", |view| same(&*view.target, *target));
    }
}

/// A step can name an empty panel that a different one hides; the user has to look at it.
#[then(
    regex = r#"^(?:the |its )?"?(?:(?:Part (?:\||3D|Manage|Tools (?:custom|target))|assembly|custom|target).* )(?:is|remains) empty(?: beneath .*| without .*)?$"#
)]
fn custom_panel_is_empty(world: &mut BddWorld, step: &Step) {
    expect_target_named(world, &step.value);
    expect_empty(world);
    if step.value.contains("without a pending") {
        expect_pending(world, false);
    }
}

#[then(
    regex = r#"^(?:the )?"?(?:2D Sketches|3D Annotations|2-D Drawing|staged 2D Sketches|command)"? (?:row )?(?:appears|remains|moves|is|remains staged)(?: still)? (?:and its unchecked options remain visible|(?:in|to|on) (?:the |its )?(?:custom panel|target|Part|assembly target|part target)\b.*)$"#
)]
#[then("its list contains \"2D Sketches\" without a pending-change marker")]
#[then("its list contains \"3D Annotations\" without a pending-change marker")]
#[then("its staged 2D Sketches command remains present")]
#[then(regex = r"^its target list contains .*$")]
#[then("the staged 2D Sketches row and its unchecked options remain visible")]
fn custom_panel_has(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    expect_target_named(world, text);
    let named = commands_in(text);
    let rows = if named.is_empty() {
        vec!["2D Sketches"]
    } else {
        named
    };
    check(world, "custom panel", |view| {
        rows.iter()
            .try_for_each(|row| view.staged_row(row).map(drop))
    });
    expect_side_conditions(world, text, &rows);
}

/// What a step adds after "and" or "without" about the same rows.
fn expect_side_conditions(world: &BddWorld, text: &str, rows: &[&str]) {
    if text.contains("absent from") {
        check(world, "available commands", |view| lists(view, rows, false));
    }
    if text.contains("without a pending") {
        expect_pending(world, false);
    }
    if text.contains("marked as changed") {
        expect_pending(world, true);
    }
    if text.contains("Large and Text unchecked") || text.contains("unchecked options") {
        expect_options(world, rows, false);
    }
}

fn expect_options(world: &BddWorld, rows: &[&str], on: bool) {
    check(world, "options of the rows", |view| {
        for row in rows.iter().filter(|row| **row != SEPARATOR) {
            let row = view.staged_row(row)?;
            same((row.large.checked, row.text.checked), (on, on))?;
        }
        Ok(())
    });
}

/// The complete custom panel, thus also a wrong extra row is a failure.
#[then(
    regex = r"^the (?:custom panel|target)(?: list)? (?:(?:contains|retains|shows) [^ai].*|remains in this order:)$"
)]
#[then(regex = r"^the Part Tools (?:custom panel(?: list)?|target) (?:contains|shows only).*$")]
#[then(
    regex = r"^(?:one separator row remains|a .* row appears|a separator appears) in the (?:custom panel|target) list$"
)]
fn custom_panel_is(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    expect_target_named(world, text);
    let mut rows = rows_of(step);
    if text.contains("two separator rows") {
        rows.push(SEPARATOR);
    }
    check(world, "custom panel", |view| {
        same(view.staged_names(), rows.clone())
    });
    expect_side_conditions(world, text, &rows);
}

fn lists(view: &CustomizeView, rows: &[&str], present: bool) -> Result<(), String> {
    let names = view.source_names();
    for row in rows {
        same(names.contains(row), present).map_err(|cause| format!("row {row:?}: {cause}"))?;
    }
    Ok(())
}

#[then(
    regex = r#"^(?:the )?"?(?:2D Sketches|3D Annotations|2-D Drawing|3D PDF|<Separator>|separator)"?(?: and "3D Annotations")? (?:(?:is|are|remains) (?:available|absent|no longer|in the (?:available|source))|returns to|appears in the View).*$"#
)]
#[then(regex = r"^both commands return to the available list$")]
#[then(regex = r"^neither command remains in the available list$")]
#[then(regex = r"^the source list still contains Separator$")]
fn available_rows(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    let named = commands_in(text);
    let both = vec!["2D Sketches", "3D Annotations"];
    let rows = if named.is_empty() { both } else { named };
    let gone = ["no longer", "absent", "neither"]
        .iter()
        .any(|word| text.contains(word));
    if let Some(category) = category_in(text) {
        check(world, "command category", |view| {
            same(&*view.category, category)
        });
    }
    check(world, "available commands", |view| {
        lists(view, &rows, !gone)
    });
}

#[then(
    regex = r"^the available .* (?:displays|shows) (?:sketch commands|View Tab commands|only)\b.*$"
)]
fn category_rows(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    let (wanted, foreign) = if text.contains("sketch commands") {
        (vec!["Circle (Center Point)", "Line"], vec!["Zoom All"])
    } else if text.contains("View Tab") {
        (vec!["2D Sketches", "Zoom All"], vec!["Line"])
    } else {
        return check(world, "rows", |view| {
            same(view.source_names(), commands_in(text))
        });
    };
    check(world, "available commands", |view| {
        lists(view, &wanted, true)?;
        lists(view, &foreign, false)
    });
}

#[then(
    regex = r#"^(?:the )?(?:available-command category|command category|command source|source category|category|command category) (?:is|shows) "?All Commands"?$"#
)]
#[then("All Commands is selected and the available commands are in ascending name order")]
fn all_commands(world: &mut BddWorld, step: &Step) {
    check(world, "command category", |view| {
        same(&*view.category, "All Commands")
    });
    if step.value.contains("ascending") {
        super::order::expect_name_order(world, false);
    }
}

#[then(
    regex = r"^(?:the )?(?:ribbon customization |selected )?(?:target|target tab|target selector)(?: selector)? (?:is|shows|remains) .*(?:Part|Assembly) .*$"
)]
#[then(regex = r"^Part (?:\| )?Tools remains the selected target$")]
#[then(regex = r"^Part Tools is selected and its target list is empty$")]
fn target_is(world: &mut BddWorld, step: &Step) {
    expect_target_named(world, &step.value);
    if step.value.contains("empty") {
        expect_empty(world);
    }
}

#[then(regex = r"^the customization dialog remains open(?: .*)?$")]
#[then("the ribbon customization dialog remains open")]
fn dialog_stays(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    expect_target_named(world, text);
    if let Some(category) = category_in(text) {
        check(world, "command category", |view| {
            same(&*view.category, category)
        });
    }
    if text.contains("without a pending-change marker") {
        expect_pending(world, false);
    }
    check(world, "Customize dialog", |_| Ok(()));
}

#[then("\"Apply\" and \"Cancel\" remain available")]
#[then("\"Apply\" is unavailable")]
#[then("\"Cancel\" and \"Apply\" are unavailable")]
#[then("\"Import\", \"Export\" and \"Close\" are available")]
#[then("\"OK\", \"Cancel\" and \"Apply\" are available")]
#[then("\"OK\", \"Cancel\", and \"Apply\" are available")]
#[then("Apply and cancels are available")]
#[then("Apply and cancels are available in the customization dialog")]
#[then("Apply and cancels are disabled")]
#[then("Apply and cancels are enabled")]
#[then("Apply and cancels remain available")]
#[then("Apply and cancels remain disabled")]
#[then("Apply and cancels remain enabled")]
#[then("Apply remains disabled")]
#[then("Close is available while Cancel and Apply are disabled")]
#[then("Close is available while Cancel and Apply are unavailable")]
#[then("OK and Apply are enabled in the Appearance Editor")]
#[then(regex = r"^cancels and Apply are unavailable because no edits are staged$")]
#[then("the dialog offers OK, Cancel, and Apply")]
fn dialog_buttons(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    let all = [
        "OK", "Import", "Export", "Cancel", "Apply", "Close", "cancels",
    ];
    // "Close is available while Cancel and Apply are disabled" has two groups.
    for part in text.split(" while ") {
        let off = ["unavailable", "disabled"]
            .iter()
            .any(|word| part.contains(word));
        let named = all.into_iter().filter(|name| part.contains(name));
        let names: Vec<&str> = named
            .map(|it| if it == "cancels" { "Cancel" } else { it })
            .collect();
        expect_buttons(world, &names, !off);
    }
}

#[then("the right transfer button is enabled")]
#[then("the add transfer button remains enabled")]
fn transfer_is_enabled(world: &mut BddWorld) {
    expect_buttons(world, &["Add to panel"], true);
}

#[then("the available commands and target custom panel lists are displayed")]
#[then("the available-command and custom-panel lists remain visible")]
#[then("its Ribbon tab, command lists and target selector remain visible")]
#[then("its Ribbon tab and Part Tools target are displayed")]
fn lists_are_displayed(world: &mut BddWorld, step: &Step) {
    expect_target_named(world, &step.value);
    check(world, "available commands", |view| {
        let rows = view.source_on_screen().len();
        let shown = rows > 1 && dialog_button(world, "Up")?.bounds.is_some();
        shown
            .then_some(())
            .ok_or_else(|| format!("expected both lists, got {rows} rows"))
    });
}

#[then("no context menu is visible")]
fn no_menu(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[then("2-D Drawing is staged and 2D Sketches is selected in the available list")]
fn staged_and_next_selected(world: &mut BddWorld) {
    check(world, "custom panel and next command", |view| {
        same(view.staged_names(), vec!["2-D Drawing"])?;
        same(view.source_row("2D Sketches")?.node.checked, true)
    });
}
