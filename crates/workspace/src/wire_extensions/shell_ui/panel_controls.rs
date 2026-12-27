// SPDX-License-Identifier: GPL-2.0-only
//! Changes of single controls in the control tree of an add-in panel (#4261, #4411).

use oblikovati_api::wire::{LogLineSpec, PanelControlSpec, PanelReferenceRow};
use serde::de::IgnoredAny;
use std::collections::{BTreeMap, BTreeSet};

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

/// The names of the fields that one patch gives. The contract type cannot tell an omitted field from
/// one with an empty value, and an empty value clears the field (#4411, #4412).
pub(super) struct GivenFields(BTreeSet<String>);

impl GivenFields {
    /// The fields of each control in the `controls` of a patch request; `null` is an omitted field.
    pub(super) fn read(request: &[u8]) -> Result<Vec<Self>, String> {
        #[derive(serde::Deserialize)]
        struct Patches {
            controls: Option<Vec<BTreeMap<String, Option<IgnoredAny>>>>,
        }
        let patches: Patches =
            serde_json::from_slice(request).map_err(|cause| format!("controls: {cause}"))?;
        let given = |fields: BTreeMap<String, Option<IgnoredAny>>| {
            let named = fields.into_iter().filter(|(_, value)| value.is_some());
            Self(named.map(|(name, _)| name).collect())
        };
        let controls = patches.controls.unwrap_or_default().into_iter();
        Ok(controls.map(given).collect())
    }

    fn has(&self, name: &str) -> bool {
        self.0.contains(name)
    }
}

/// Merge each patch into the control with the same ID. A field that a patch omits stays.
pub(super) fn patch_controls(
    controls: &mut [PanelControlSpec],
    patches: &[PanelControlSpec],
    given: &[GivenFields],
) -> Result<(), String> {
    for (patch, given) in patches.iter().zip(given) {
        let target = find_control(controls, &patch.id)
            .ok_or_else(|| format!("control {:?}: expected a control of the window", patch.id))?;
        patch_texts(target, patch, given);
        patch_state(target, patch, given);
        patch_contents(target, patch, given);
    }
    Ok(())
}

macro_rules! take_given {
    ($target:ident, $patch:ident, $given:ident; $($name:literal => $field:ident),+ $(,)?) => {$(
        if $given.has($name) {
            $target.$field.clone_from(&$patch.$field);
        }
    )+};
}

fn patch_texts(target: &mut PanelControlSpec, patch: &PanelControlSpec, given: &GivenFields) {
    take_given!(target, patch, given;
        "text" => text, "title" => title, "value" => value, "unit" => unit,
        "tooltip" => tooltip, "placeholder" => placeholder,
        "validationText" => validation_text, "commandId" => command_id,
    );
}

fn patch_state(target: &mut PanelControlSpec, patch: &PanelControlSpec, given: &GivenFields) {
    take_given!(target, patch, given;
        "kind" => kind, "calloutSeverity" => callout_severity, "maxLogLines" => max_log_lines,
        "collapsed" => collapsed, "enabled" => enabled, "visible" => visible,
        "progress" => progress, "min" => min, "max" => max, "step" => step,
    );
}

fn patch_contents(target: &mut PanelControlSpec, patch: &PanelControlSpec, given: &GivenFields) {
    take_given!(target, patch, given;
        "plot" => plot, "canvas" => canvas, "logLines" => log_lines, "options" => options,
        "rows" => rows, "accepts" => accepts, "nodes" => nodes, "children" => children,
        "tableColumns" => table_columns, "tableRows" => table_rows, "columns" => columns,
        "columnGap" => column_gap, "rowGap" => row_gap, "cell" => cell,
    );
}

#[cfg(test)]
#[path = "panel_controls_tests.rs"]
mod tests;
