// SPDX-License-Identifier: GPL-2.0-only
//! One field of a part panel: its description, its default value, and its control.
use super::list_field::{RowSpec, StepSpec};
use oblikovati_command_core::{PanelControlSpec, PanelValue, SelectorKind};
use oblikovati_foundation::Dimension;
use std::collections::BTreeMap;

/// Declarative control blueprint owned by a feature slice's `PropertyPanelSpec`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FieldBlueprint {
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
        default_expr: &'static str,
    },
    PositiveQuantity {
        id: &'static str,
        label: &'static str,
        dimension: Dimension,
        default_expr: &'static str,
    },
    Choice {
        id: &'static str,
        label: &'static str,
        options: &'static [&'static str],
        default_selected: &'static str,
        radio: bool,
    },
    Toggle {
        id: &'static str,
        label: &'static str,
        default_checked: bool,
    },
    Text {
        id: &'static str,
        label: &'static str,
        required: bool,
    },
    /// A table with a button that adds a row.
    Rows {
        id: &'static str,
        spec: &'static RowSpec,
    },
    /// An ordered list; the other fields show its active step.
    Steps {
        id: &'static str,
        spec: &'static StepSpec,
    },
    /// A button that changes other fields.
    Button {
        id: &'static str,
        label: &'static str,
        press: fn(&mut BTreeMap<String, PanelValue>),
    },
}

pub(crate) const fn quantity(
    id: &'static str,
    label: &'static str,
    dimension: Dimension,
    default_expr: &'static str,
) -> FieldBlueprint {
    FieldBlueprint::Quantity {
        id,
        label,
        dimension,
        default_expr,
    }
}

/// What one click selects when a tool needs edges.
pub(crate) const EDGE_SELECT_MODES: &[&str] = &["Edge", "Loop", "Feature", "Solid"];

pub(crate) const fn toggle(
    id: &'static str,
    label: &'static str,
    default_checked: bool,
) -> FieldBlueprint {
    FieldBlueprint::Toggle {
        id,
        label,
        default_checked,
    }
}

pub(crate) const fn choice(
    id: &'static str,
    label: &'static str,
    options: &'static [&'static str],
    default_selected: &'static str,
) -> FieldBlueprint {
    FieldBlueprint::Choice {
        id,
        label,
        options,
        default_selected,
        radio: false,
    }
}

/// The option that makes a separate body and does not change the bodies of the part.
pub(crate) const NEW_SOLID: &str = "New Solid";

/// A text that can stay empty.
pub(crate) const fn note(id: &'static str, label: &'static str) -> FieldBlueprint {
    FieldBlueprint::Text {
        id,
        label,
        required: false,
    }
}

/// A selection of exactly one item.
pub(crate) const fn one_pick(
    id: &'static str,
    label: &'static str,
    kind: SelectorKind,
) -> FieldBlueprint {
    FieldBlueprint::Selector {
        id,
        label,
        kind,
        min_count: 1,
        max_count: Some(1),
    }
}

/// A selection of any number of items; `min_count` of them are necessary.
pub(crate) const fn picks(
    id: &'static str,
    label: &'static str,
    kind: SelectorKind,
    min_count: usize,
    max_count: Option<usize>,
) -> FieldBlueprint {
    FieldBlueprint::Selector {
        id,
        label,
        kind,
        min_count,
        max_count,
    }
}

/// A size that is more than zero.
pub(crate) const fn size(
    id: &'static str,
    label: &'static str,
    dimension: Dimension,
    default_expr: &'static str,
) -> FieldBlueprint {
    FieldBlueprint::PositiveQuantity {
        id,
        label,
        dimension,
        default_expr,
    }
}

#[derive(Clone, Copy)]
struct FieldHeader {
    id: &'static str,
    label: &'static str,
}

impl FieldBlueprint {
    fn header(self) -> FieldHeader {
        let (id, label) = match self {
            Self::Selector { id, label, .. }
            | Self::Quantity { id, label, .. }
            | Self::PositiveQuantity { id, label, .. }
            | Self::Choice { id, label, .. }
            | Self::Toggle { id, label, .. }
            | Self::Button { id, label, .. }
            | Self::Text { id, label, .. } => (id, label),
            Self::Rows { id, .. } | Self::Steps { id, .. } => (id, id),
        };
        FieldHeader { id, label }
    }

    /// The name and the smallest and largest count of a selection.
    pub(crate) fn quantity_id(self) -> Option<&'static str> {
        match self {
            Self::Quantity { id, .. } | Self::PositiveQuantity { id, .. } => Some(id),
            _ => None,
        }
    }

    /// The dimension of a field for a length or an angle.
    pub(crate) fn size_dimension(self) -> Option<Dimension> {
        match self {
            Self::Quantity { dimension, .. } | Self::PositiveQuantity { dimension, .. } => {
                let is_size = matches!(dimension, Dimension::Length | Dimension::Angle);
                is_size.then_some(dimension)
            }
            _ => None,
        }
    }

    pub(crate) fn selector_bounds(self) -> Option<(&'static str, usize, Option<usize>)> {
        match self {
            Self::Selector {
                id,
                min_count,
                max_count,
                ..
            } => Some((id, min_count, max_count)),
            _ => None,
        }
    }

    /// The name of this field and its option that has this name in any letter case.
    pub(crate) fn option_named(self, name: &str) -> Option<(&'static str, &'static str)> {
        let Self::Choice { id, options, .. } = self else {
            return None;
        };
        let mut options = options.iter().copied();
        // A word of the command line has no blank: NewSolid is the option "New Solid".
        let word = |text: &str| text.replace(' ', "").to_ascii_lowercase();
        let choice = options.find(|option| word(option) == word(name));
        choice.map(|choice| (id, choice))
    }

    pub(crate) fn accepts(self, value: &PanelValue) -> bool {
        match (self, value) {
            (Self::Selector { .. }, PanelValue::Selection(_))
            | (
                Self::Quantity { .. } | Self::PositiveQuantity { .. },
                PanelValue::Expression(_) | PanelValue::Quantity(_),
            )
            | (Self::Toggle { .. } | Self::Button { .. }, PanelValue::Toggle(_))
            | (Self::Text { .. } | Self::Rows { .. } | Self::Steps { .. }, PanelValue::Text(_)) => {
                true
            }
            (Self::Choice { options, .. }, PanelValue::Choice(choice)) => {
                options.iter().any(|option| option == choice)
            }
            _ => false,
        }
    }

    pub(crate) fn id(self) -> &'static str {
        self.header().id
    }

    /// The value that the panel shows before the user changes the field.
    pub(crate) fn default_value(self) -> PanelValue {
        match self {
            Self::Selector { .. } => PanelValue::Selection(Vec::new()),
            Self::Quantity { .. } | Self::PositiveQuantity { .. } => {
                PanelValue::Expression(self.default_str().into())
            }
            Self::Choice { .. } => PanelValue::Choice(self.default_str().into()),
            Self::Toggle {
                default_checked, ..
            } => PanelValue::Toggle(default_checked),
            Self::Button { .. } => PanelValue::Toggle(false),
            Self::Text { .. } | Self::Rows { .. } | Self::Steps { .. } => {
                PanelValue::Text(String::new())
            }
        }
    }

    fn bounds(self) -> (usize, Option<usize>) {
        match self {
            Self::Selector {
                min_count,
                max_count,
                ..
            } => (min_count, max_count),
            _ => (0, None),
        }
    }

    fn default_str(self) -> &'static str {
        match self {
            Self::Quantity { default_expr, .. } | Self::PositiveQuantity { default_expr, .. } => {
                default_expr
            }
            Self::Choice {
                default_selected, ..
            } => default_selected,
            _ => "",
        }
    }
}

/// The controls of one field; a list has a table and a button.
pub(crate) fn build_controls(
    field: FieldBlueprint,
    v: &BTreeMap<String, PanelValue>,
) -> Vec<PanelControlSpec> {
    match field {
        FieldBlueprint::Rows { id, spec } => spec.controls(id, v.get(id)),
        FieldBlueprint::Steps { id, spec } => spec.controls(id, v),
        _ => vec![build_control(field, v)],
    }
}

fn build_control(field: FieldBlueprint, v: &BTreeMap<String, PanelValue>) -> PanelControlSpec {
    use FieldBlueprint::*;
    let h = field.header();
    match field {
        Button { .. } | Rows { .. } | Steps { .. } => PanelControlSpec::Button {
            id: h.id.into(),
            label: h.label.into(),
            enabled: true,
        },
        Selector { kind, .. } => selector_control(h, kind, field.bounds(), v),
        Quantity { dimension, .. } | PositiveQuantity { dimension, .. } => {
            quantity_control(h, dimension, field.default_str(), v)
        }
        Choice { options, radio, .. } => choice_control(h, options, field.default_str(), radio, v),
        Toggle {
            default_checked, ..
        } => toggle_control(h, default_checked, v),
        Text { required, .. } => text_control(h, required, v),
    }
}

fn selector_control(
    h: FieldHeader,
    kind: SelectorKind,
    (min_count, max_count): (usize, Option<usize>),
    values: &BTreeMap<String, PanelValue>,
) -> PanelControlSpec {
    let selected_count = match values.get(h.id) {
        Some(PanelValue::Selection(items)) => items.len(),
        _ => 0,
    };
    PanelControlSpec::Selector {
        id: h.id.into(),
        label: h.label.into(),
        kind,
        min_count,
        max_count,
        selected_count,
    }
}

fn quantity_control(
    h: FieldHeader,
    dimension: Dimension,
    default_expr: &'static str,
    values: &BTreeMap<String, PanelValue>,
) -> PanelControlSpec {
    let expression = match values.get(h.id) {
        Some(PanelValue::Expression(expr)) => expr.clone(),
        Some(PanelValue::Quantity(q)) => q.format_expr(),
        _ => default_expr.into(),
    };
    PanelControlSpec::QuantityInput {
        id: h.id.into(),
        label: h.label.into(),
        dimension,
        expression,
        parameter_menu: true,
    }
}

fn choice_control(
    h: FieldHeader,
    options: &'static [&'static str],
    default_selected: &'static str,
    radio: bool,
    values: &BTreeMap<String, PanelValue>,
) -> PanelControlSpec {
    let selected = match values.get(h.id) {
        Some(PanelValue::Choice(choice)) => choice.clone(),
        _ => default_selected.into(),
    };
    let options = options.iter().map(|s| (*s).into()).collect();
    PanelControlSpec::EnumChoice {
        id: h.id.into(),
        label: h.label.into(),
        options,
        selected,
        radio,
    }
}

fn text_control(
    h: FieldHeader,
    required: bool,
    values: &BTreeMap<String, PanelValue>,
) -> PanelControlSpec {
    let value = match values.get(h.id) {
        Some(PanelValue::Text(text)) => text.clone(),
        _ => String::new(),
    };
    PanelControlSpec::TextInput {
        id: h.id.into(),
        label: h.label.into(),
        value,
        required,
    }
}

fn toggle_control(
    h: FieldHeader,
    default_checked: bool,
    values: &BTreeMap<String, PanelValue>,
) -> PanelControlSpec {
    let checked = match values.get(h.id) {
        Some(PanelValue::Toggle(flag)) => *flag,
        _ => default_checked,
    };
    PanelControlSpec::Toggle {
        id: h.id.into(),
        label: h.label.into(),
        checked,
    }
}
