// SPDX-License-Identifier: GPL-2.0-only
//! Changes of single controls in the control tree of an add-in panel (#4261, #4411).

use oblikovati_api::{
    types::PANEL_LABEL,
    wire::{LogLineSpec, PanelControlSpec, PanelReferenceRow},
};

/// The number of lines that a log keeps when the add-in gives no limit.
const DEFAULT_LOG_LINES: usize = 5_000;

/// The first control with the ID `id`, also in groups, grids, and tabs.
pub(super) fn find_control<'a>(
    controls: &'a mut [PanelControlSpec],
    id: &str,
) -> Option<&'a mut PanelControlSpec> {
    for control in controls {
        if control.id == id {
            return Some(control);
        }
        let children = control.children.as_deref_mut().unwrap_or_default();
        if let Some(found) = find_control(children, id) {
            return Some(found);
        }
    }
    None
}

/// Replace the rows of a reference list; a reference that stays keeps its label.
pub(super) fn set_references(control: &mut PanelControlSpec, refs: &[String]) {
    let before = control.rows.take().unwrap_or_default();
    let row = |reference: &String| {
        let known = before.iter().find(|row| row.ref_ == *reference);
        known.cloned().unwrap_or_else(|| PanelReferenceRow {
            ref_: reference.clone(),
            label: String::new(),
        })
    };
    control.rows = (!refs.is_empty()).then(|| refs.iter().map(row).collect());
}

/// Append lines to a log and drop the oldest lines above its limit.
pub(super) fn append_log(control: &mut PanelControlSpec, lines: &[LogLineSpec], clear: bool) {
    let kept = control.log_lines.get_or_insert_default();
    if clear {
        kept.clear();
    }
    kept.extend_from_slice(lines);
    let limit = match usize::try_from(control.max_log_lines) {
        Ok(limit) if limit > 0 => limit,
        _ => DEFAULT_LOG_LINES,
    };
    kept.drain(..kept.len().saturating_sub(limit));
}

/// Merge each patch into the control with the same ID. A field that a patch omits stays.
pub(super) fn patch_controls(
    controls: &mut [PanelControlSpec],
    patches: &[PanelControlSpec],
) -> Result<(), String> {
    for patch in patches {
        let target = find_control(controls, &patch.id)
            .ok_or_else(|| format!("control {:?}: expected a control of the window", patch.id))?;
        patch_texts(target, patch);
        patch_numbers(target, patch);
        patch_contents(target, patch);
    }
    Ok(())
}

macro_rules! take_given {
    ($target:ident, $patch:ident, $given:expr; $($field:ident),+) => {$(
        if $given(&$patch.$field) {
            $target.$field.clone_from(&$patch.$field);
        }
    )+};
}

fn patch_texts(target: &mut PanelControlSpec, patch: &PanelControlSpec) {
    let given = |text: &String| !text.is_empty();
    take_given!(target, patch, given;
        text, title, value, unit, tooltip, placeholder, validation_text, command_id);
}

fn patch_numbers(target: &mut PanelControlSpec, patch: &PanelControlSpec) {
    // The label is the omitted kind of the contract.
    if patch.kind != PANEL_LABEL {
        target.kind = patch.kind;
    }
    if patch.callout_severity.0 != 0 {
        target.callout_severity = patch.callout_severity;
    }
    if patch.max_log_lines > 0 {
        target.max_log_lines = patch.max_log_lines;
    }
    target.collapsed |= patch.collapsed;
    let given = |number: &f64| *number != 0.;
    take_given!(target, patch, given; progress, min, max, step);
}

fn patch_contents(target: &mut PanelControlSpec, patch: &PanelControlSpec) {
    take_given!(target, patch, Option::is_some; enabled, visible);
    take_given!(target, patch, Option::is_some; plot, canvas, log_lines);
    take_given!(target, patch, Option::is_some; options, rows, accepts, nodes, children);
    take_given!(target, patch, Option::is_some; table_columns, table_rows);
}
