// SPDX-License-Identifier: GPL-2.0-only
//! Checks of the pending mark, the highlighted rows, and the options of the rows.

use super::{
    checks::{expect_no_change, expect_pending},
    view::{CustomizeView, check, same},
    wording::{SEPARATOR, commands_in, targets_in},
};
use crate::{a11y::A11yNode, world::BddWorld};
use cucumber::{gherkin::Step, then};

#[then(
    regex = r"^(?:the |that )?(?:Part (?:\| )?(?:Tools|Manage|3D Model) |Assembly \| Design |edited )?(?:target|target selector|target tab selector)? ?(?:still |no longer |does not |has no |retains |remains |is not |is |has |shows |indicates |indicate )+(?:[^e2].*)?(?:pending|marked as changed|marked as having|as changed)\b.*$"
)]
#[then(regex = r"^no pending-change marker is shown$")]
fn pending_mark(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    if let Some(target) = targets_in(text).first() {
        check(world, "custom panel", |view| same(&*view.target, *target));
    }
    let none = ["no longer", "does not", "has no ", "is not", "no pending"];
    expect_pending(world, !none.iter().any(|word| text.contains(word)));
}

#[then("no customization change is pending")]
#[then("no keyboard or ribbon changes are pending")]
fn nothing_pending(world: &mut BddWorld) {
    expect_no_change(world);
}

fn highlighted(view: &CustomizeView) -> Vec<&str> {
    let rows = view.source.iter().filter(|row| row.node.checked);
    rows.map(|row| &*row.name).collect()
}

fn selected(view: &CustomizeView) -> Vec<&str> {
    let rows = view.staged.iter().filter(|row| row.node.checked);
    rows.map(|row| &*row.name).collect()
}

/// The highlighted rows of the available commands are exactly the rows of the step.
#[then(regex = r"^.* (?:is|are) (?:both )?highlighted in the available[- ]commands? list$")]
#[then(
    regex = r#"^"2D Sketches" remains (?:selected|highlighted) in the available commands? list$"#
)]
#[then(
    regex = r#"^"?(?:2D Sketches|3D Annotations)"? is (?:highlighted|selected) (?:instead of .*|in the available list)$"#
)]
#[then(regex = r#"^the "2D Sketches" row is highlighted$"#)]
#[then("both commands are selected in the available list")]
#[then("all three source entries are highlighted")]
#[then(regex = r"^the list scrolls to (?:its (?:beginning|end) )?and selects .*$")]
#[then(regex = r"^the available commands list scrolls to and selects .*$")]
fn source_highlight(world: &mut BddWorld, step: &Step) {
    let text = step.value.split(" instead of ").next().unwrap_or_default();
    let mut rows = commands_in(text);
    if rows.is_empty() && text.contains("both") {
        rows = vec!["2D Sketches", "3D Annotations"];
    } else if rows.is_empty() {
        rows = vec![SEPARATOR, "Cancel Sketch", "Finish Sketch"];
    }
    check(world, "highlighted commands", |view| {
        same(highlighted(view), rows.clone())?;
        let hidden = view
            .source
            .iter()
            .find(|row| row.node.checked && row.node.bounds.is_none());
        hidden.map_or(Ok(()), |row| {
            Err(format!("expected {:?} on the screen", row.name))
        })
    });
}

/// The same words fit both lists here; the row is highlighted in the list that has it.
#[then(regex = r#"^"(?:3D Annotations|2D Sketches|2-D Drawing|Finish Sketch)" is highlighted$"#)]
#[then("the separator is highlighted")]
#[then("3D Annotations is highlighted")]
#[then(
    regex = r"^(?:both commands remain|both rows remain|both staged command rows are|the command row remains|the target row is|the first two rows remain) (?:selected|highlighted)$"
)]
#[then(regex = r#"^"2D Sketches" and "3D Annotations" remain selected$"#)]
#[then(regex = r"^3D Annotations is highlighted in the target list above 3D PDF$")]
#[then(regex = r"^3D PDF is highlighted as the only target row$")]
fn row_highlight(world: &mut BddWorld, step: &Step) {
    let text = step.value.split(" above ").next().unwrap_or_default();
    let named = commands_in(text);
    check(world, "highlighted rows", |view| {
        let staged = view.staged_names();
        let count = if text.contains("both") || text.contains("two") {
            2
        } else {
            1
        };
        let first = staged.iter().take(count).copied().collect();
        let rows = if named.is_empty() {
            first
        } else {
            named.clone()
        };
        let in_target = !staged.is_empty();
        same(
            if in_target {
                selected(view)
            } else {
                highlighted(view)
            },
            rows,
        )?;
        let only = text.contains("only target row");
        if only { same(staged.len(), 1) } else { Ok(()) }
    });
}

#[then("every currently visible available-command row is highlighted")]
fn visible_rows_highlighted(world: &mut BddWorld) {
    check(world, "visible commands", |view| {
        let plain = |row: &&&super::view::SourceRow| !row.node.checked;
        let mut rows = view.source_on_screen();
        // The end of the list cuts the last row, and a cut row is not a visible one.
        let cut = rows.pop();
        let left = rows.iter().find(plain).map(|row| row.name.clone());
        same(left, None)?;
        same(cut.is_some() && rows.len() > 1, true)
    });
}

#[then("the other currently visible available-command rows are not highlighted")]
fn one_row_highlighted(world: &mut BddWorld) {
    check(world, "highlighted commands", |view| {
        same(highlighted(view).len(), 1)
    });
}

/// Checks of the boxes Large and Text; a step without a command means each staged command.
#[then(
    regex = r#"^its "?Large"?(?: and Text)? (?:checkbox|checkboxes|options)? ?(?:is|are|remain) (?:un)?checked$"#
)]
#[then(regex = r#"^Large (?:is|remains) (?:checked|clear) for .*$"#)]
#[then(regex = r"^2-D Drawing still has Large checked$")]
#[then(regex = r"^Large is checked and Text is unchecked for 2-D Drawing$")]
#[then(regex = r"^(?:both|the two) commands (?:still )?have Large and Text unchecked$")]
#[then(regex = r"^the Part Manage row has Large and Text unchecked$")]
#[then(regex = r"^.* rows remain in their original order with their display options unchecked$")]
#[then("both staged rows and their display options remain unchanged")]
fn options(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    let in_hand = world.shell.rows_in_hand.clone();
    let mut named = commands_in(text);
    if named.is_empty() && text.starts_with("its") {
        named = in_hand.iter().map(|row| &**row).collect();
    }
    let off = ["unchecked", "clear", "unchanged", "original order"];
    let on = !off.iter().any(|word| text.contains(word)) || text.contains("is checked and");
    let text_is_off = text.contains("Text is unchecked");
    check(world, "options of the rows", |view| {
        let wanted = |name: &str| named.is_empty() || named.contains(&name);
        let rows = view
            .staged
            .iter()
            .filter(|row| row.name != SEPARATOR && wanted(&row.name));
        for row in rows {
            let both = text.contains("Text") || text.contains("options") || text.contains("order");
            expect_box(&row.large, on)?;
            if both {
                expect_box(&row.text, on && !text_is_off)?;
            }
        }
        same(view.staged.is_empty(), false)
    });
    super::order::expect_original_order(world, text);
}

fn expect_box(node: &A11yNode, on: bool) -> Result<(), String> {
    same(node.checked, on).map_err(|cause| format!("check box {:?}: {cause}", node.name))
}
