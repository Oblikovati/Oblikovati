// SPDX-License-Identifier: GPL-2.0-only
//! Const-friendly blueprints for declarative `PanelSection` tables across panel families.

use oblikovati_command_core::{PanelControlSpec, PanelSection, SelectorKind};
use oblikovati_foundation::Dimension;

/// Static blueprint describing one declarative panel control.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ControlBlueprint {
    Selector {
        id: &'static str,
        label: &'static str,
        kind: SelectorKind,
        min_count: usize,
        max_count: Option<usize>,
    },
    Quantity {
        id: &'static str,
        label: &'static str,
        dimension: Dimension,
        expr: &'static str,
    },
    Choice {
        id: &'static str,
        label: &'static str,
        options: &'static [&'static str],
        selected: &'static str,
    },
    Toggle {
        id: &'static str,
        label: &'static str,
        checked: bool,
    },
    Text {
        id: &'static str,
        label: &'static str,
        value: &'static str,
        required: bool,
    },
}

/// Static blueprint describing one collapsible declarative panel section.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SectionBlueprint {
    pub(crate) id: &'static str,
    pub(crate) title: &'static str,
    pub(crate) controls: &'static [ControlBlueprint],
}

pub(crate) const fn sec(
    id: &'static str,
    title: &'static str,
    controls: &'static [ControlBlueprint],
) -> SectionBlueprint {
    SectionBlueprint {
        id,
        title,
        controls,
    }
}

pub(crate) const fn sel(
    id: &'static str,
    label: &'static str,
    kind: SelectorKind,
    min_count: usize,
    max_count: Option<usize>,
) -> ControlBlueprint {
    ControlBlueprint::Selector {
        id,
        label,
        kind,
        min_count,
        max_count,
    }
}

pub(crate) const fn qty(
    id: &'static str,
    label: &'static str,
    dimension: Dimension,
    expr: &'static str,
) -> ControlBlueprint {
    ControlBlueprint::Quantity {
        id,
        label,
        dimension,
        expr,
    }
}

pub(crate) const fn chc(
    id: &'static str,
    label: &'static str,
    options: &'static [&'static str],
    selected: &'static str,
) -> ControlBlueprint {
    ControlBlueprint::Choice {
        id,
        label,
        options,
        selected,
    }
}

pub(crate) const fn tog(id: &'static str, label: &'static str, checked: bool) -> ControlBlueprint {
    ControlBlueprint::Toggle { id, label, checked }
}

pub(crate) const fn txt(
    id: &'static str,
    label: &'static str,
    value: &'static str,
    required: bool,
) -> ControlBlueprint {
    ControlBlueprint::Text {
        id,
        label,
        value,
        required,
    }
}

/// Convert a static slice of section blueprints into runtime [`PanelSection`] values.
pub(crate) fn materialize_sections(blueprints: &[SectionBlueprint]) -> Vec<PanelSection> {
    blueprints
        .iter()
        .map(|bp| PanelSection {
            id: bp.id.into(),
            title: bp.title.into(),
            collapsed: false,
            controls: bp.controls.iter().map(materialize_control).collect(),
        })
        .collect()
}

fn materialize_control(control: &ControlBlueprint) -> PanelControlSpec {
    match *control {
        ControlBlueprint::Selector {
            id,
            label,
            kind,
            min_count,
            max_count,
        } => materialize_selector(id, label, kind, min_count, max_count),
        ControlBlueprint::Quantity {
            id,
            label,
            dimension,
            expr,
        } => materialize_quantity(id, label, dimension, expr),
        ControlBlueprint::Choice {
            id,
            label,
            options,
            selected,
        } => materialize_choice(id, label, options, selected),
        ControlBlueprint::Toggle { id, label, checked } => materialize_toggle(id, label, checked),
        ControlBlueprint::Text {
            id,
            label,
            value,
            required,
        } => materialize_text(id, label, value, required),
    }
}

fn materialize_toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn materialize_text(id: &str, label: &str, value: &str, required: bool) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required,
    }
}

fn materialize_selector(
    id: &str,
    label: &str,
    kind: SelectorKind,
    min_count: usize,
    max_count: Option<usize>,
) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count,
        max_count,
        selected_count: 0,
    }
}

fn materialize_quantity(
    id: &str,
    label: &str,
    dimension: Dimension,
    expr: &str,
) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression: expr.into(),
        parameter_menu: true,
    }
}

fn materialize_choice(id: &str, label: &str, options: &[&str], selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).to_owned()).collect(),
        selected: selected.into(),
        radio: false,
    }
}

#[cfg(test)]
#[path = "blueprint_tests.rs"]
mod tests;
