// SPDX-License-Identifier: GPL-2.0-only
//! A caption with its control, for the dialogs of the Table Editor.

use crate::declarative::operation_dialogs::rows::{input_at, pick_at};
use imgui::Ui;

/// The captions of these dialogs are long.
pub(super) const FIELD: f32 = 180.;

/// A caption and its text field.
pub(super) fn text(ui: &Ui, label: &str, value: &mut String, enabled: bool) {
    let _ = input_at(ui, FIELD, label, value, enabled);
}

/// A caption and a closed list of names.
pub(super) fn list(
    ui: &Ui,
    label: &str,
    chosen: &mut usize,
    rows: &[impl AsRef<str>],
    enabled: bool,
) {
    let _ = pick_at(ui, FIELD, label, chosen, rows, enabled);
}

/// A caption and a closed list of the values of a type.
pub(super) fn choice<T: Copy + PartialEq>(
    ui: &Ui,
    label: &str,
    value: &mut T,
    (all, name): (&[T], fn(T) -> &'static str),
    enabled: bool,
) {
    let names: Vec<_> = all.iter().map(|it| name(*it)).collect();
    let mut chosen = all.iter().position(|it| it == value).unwrap_or_default();
    list(ui, label, &mut chosen, &names, enabled);
    *value = all[chosen];
}
