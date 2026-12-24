// SPDX-License-Identifier: GPL-2.0-only
//! Declarative command/panel specs and `RecipeCodec<DrawingRecipe>` for Drawing vertical slices.

use crate::{model::DrawingRecipe, slices::panel_rules};
use oblikovati_api::types::{BASE_ENVIRONMENT, ButtonStyle, DRAWING_RIBBON};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec, RecipeCodec, SelectorKind,
    ShortcutChord, ToolLaunchMode, TriggerMode, WireEndpoint,
};
use oblikovati_foundation::{Dimension, DomainError};
use std::collections::BTreeMap;

/// Static metadata owned by one vertical Drawing command slice.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DrawingSliceMeta {
    pub(crate) command_id: &'static str,
    pub(crate) label: &'static str,
    pub(crate) tab: &'static str,
    pub(crate) category: &'static str,
    pub(crate) alias: &'static str,
    pub(crate) primary_word: &'static str,
    pub(crate) aliases: &'static [&'static str],
    pub(crate) syntax: &'static str,
    pub(crate) prompt: &'static str,
    pub(crate) options: &'static [&'static str],
    pub(crate) default_chord: Option<&'static str>,
    pub(crate) button_style: ButtonStyle,
    pub(crate) min_picks: usize,
    pub(crate) wire_endpoints: &'static [WireEndpoint],
}

/// Declarative panel field kind for Drawing tools.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FieldKind {
    Selector(SelectorKind, usize, Option<usize>),
    Quantity(Dimension, &'static str),
    Choice(&'static [&'static str], &'static str),
    /// Optional free text; blank means that the command selects the value.
    Text,
    Toggle(bool),
}

/// Declarative panel field blueprint for Drawing tools.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FieldBlueprint {
    pub(crate) id: &'static str,
    pub(crate) label: &'static str,
    pub(crate) kind: FieldKind,
    pub(crate) look: FieldLook,
}

/// How the panel shows a field that has more than one form.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FieldLook {
    Usual,
    /// All choices are visible at the same time.
    Radio,
    /// OK waits until the text is not empty.
    Required,
    /// The panel does not show the field, because a different window changes its value.
    Hidden,
}

impl FieldBlueprint {
    pub(crate) const fn with_look(mut self, look: FieldLook) -> Self {
        self.look = look;
        self
    }

    pub(crate) const fn selector(
        id: &'static str,
        label: &'static str,
        kind: SelectorKind,
        min: usize,
        max: Option<usize>,
    ) -> Self {
        Self {
            id,
            label,
            kind: FieldKind::Selector(kind, min, max),
            look: FieldLook::Usual,
        }
    }

    pub(crate) const fn quantity(
        id: &'static str,
        label: &'static str,
        dim: Dimension,
        def: &'static str,
    ) -> Self {
        Self {
            id,
            label,
            kind: FieldKind::Quantity(dim, def),
            look: FieldLook::Usual,
        }
    }

    pub(crate) const fn choice(
        id: &'static str,
        label: &'static str,
        options: &'static [&'static str],
        def: &'static str,
    ) -> Self {
        Self {
            id,
            label,
            kind: FieldKind::Choice(options, def),
            look: FieldLook::Usual,
        }
    }

    pub(crate) const fn toggle(id: &'static str, label: &'static str, checked: bool) -> Self {
        Self {
            id,
            label,
            kind: FieldKind::Toggle(checked),
            look: FieldLook::Usual,
        }
    }

    pub(crate) const fn text(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            kind: FieldKind::Text,
            look: FieldLook::Usual,
        }
    }
}

/// Declarative section grouping controls in a Drawing tool panel.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SectionBlueprint {
    pub(crate) id: &'static str,
    pub(crate) title: &'static str,
    pub(crate) fields: &'static [FieldBlueprint],
    /// The user must open the section to see its fields.
    pub(crate) is_closed: bool,
}

impl SectionBlueprint {
    pub(crate) const fn new(
        id: &'static str,
        title: &'static str,
        fields: &'static [FieldBlueprint],
    ) -> Self {
        Self {
            id,
            title,
            fields,
            is_closed: false,
        }
    }

    pub(crate) const fn closed(mut self) -> Self {
        self.is_closed = true;
        self
    }
}

/// Complete declarative contract for one `DrawingCommandKind`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DrawingSliceSpec {
    pub(crate) meta: DrawingSliceMeta,
    pub(crate) sections: &'static [SectionBlueprint],
    pub(crate) primary_quantity_id: Option<&'static str>,
}

/// Build the canonical [`CommandDescriptor`] for one Drawing slice.
pub(crate) fn build_descriptor(spec: &DrawingSliceSpec) -> CommandDescriptor {
    let m = &spec.meta;
    let mut desc = CommandDescriptor::builtin(m.command_id, m.label);
    desc.ribbon = DRAWING_RIBBON;
    desc.tab = m.tab.into();
    desc.category = m.category.into();
    desc.environment = BASE_ENVIRONMENT;
    desc.availability = CommandAvailability::RequiresActiveDocument;
    desc.alias = m.alias.into();
    desc.button_style = m.button_style;
    desc.tooltip_title = m.label.into();
    desc.tooltip_expanded = m.syntax.into();
    desc.keywords = build_keywords(m);
    desc
}

fn build_keywords(m: &DrawingSliceMeta) -> Vec<String> {
    let mut words = vec![
        "drawing".into(),
        m.label.to_ascii_lowercase(),
        m.primary_word.to_ascii_lowercase(),
        m.alias.to_ascii_lowercase(),
    ];
    words.extend(m.aliases.iter().map(|a| a.to_ascii_lowercase()));
    words
}

/// Build canonical ADR-0048 keybindings for one Drawing slice.
pub(crate) fn build_bindings(spec: &DrawingSliceSpec) -> Vec<BindableOperation> {
    let m = &spec.meta;
    let chord = m
        .default_chord
        .map(|raw| ShortcutChord::parse(raw).expect("Drawing slice chord obeys ADR-0048"));
    vec![BindableOperation {
        operation_id: m.command_id.into(),
        command_id: m.command_id.into(),
        display_name: m.label.into(),
        scope: BindingScope::Environment(BASE_ENVIRONMENT),
        trigger: TriggerMode::PressOnce,
        default_chord: chord,
    }]
}

/// Build the command-bar grammar for one Drawing slice.
pub(crate) fn build_grammar(spec: &DrawingSliceSpec) -> CommandBarGrammar {
    let m = &spec.meta;
    let mut aliases = Vec::with_capacity(1 + m.aliases.len());
    push_unique(&mut aliases, m.alias, m.primary_word);
    for alias in m.aliases {
        push_unique(&mut aliases, alias, m.primary_word);
    }
    CommandBarGrammar {
        primary_word: m.primary_word.into(),
        aliases,
        syntax: m.syntax.into(),
        prompt_options: m.options.iter().map(|s| (*s).into()).collect(),
    }
}

fn push_unique(out: &mut Vec<String>, candidate: &str, primary: &str) {
    if candidate.is_empty() || candidate.eq_ignore_ascii_case(primary) {
        return;
    }
    if !out.iter().any(|item| item.eq_ignore_ascii_case(candidate)) {
        out.push(candidate.into());
    }
}

/// Build a [`PropertyPanelSpec`] from blueprints plus live field values.
pub(crate) fn build_panel(
    spec: &DrawingSliceSpec,
    mode: ToolLaunchMode,
    values: &BTreeMap<String, PanelValue>,
) -> PropertyPanelSpec {
    let title = panel_rules::title(spec.meta.command_id, spec.meta.label, mode);
    let mut panel = PropertyPanelSpec::new(spec.meta.command_id, title);
    panel.sections = spec
        .sections
        .iter()
        .map(|sec| build_section(sec, values))
        .collect();
    panel_rules::adapt(&mut panel, mode, values);
    panel
}

fn build_section(sec: &SectionBlueprint, values: &BTreeMap<String, PanelValue>) -> PanelSection {
    PanelSection {
        id: sec.id.into(),
        title: sec.title.into(),
        collapsed: sec.is_closed,
        controls: sec
            .fields
            .iter()
            .filter(|field| field.look != FieldLook::Hidden)
            .map(|f| build_control(*f, values))
            .collect(),
    }
}

fn build_control(f: FieldBlueprint, v: &BTreeMap<String, PanelValue>) -> PanelControlSpec {
    match f.kind {
        FieldKind::Selector(k, lo, hi) => sel_ctrl(f.id, f.label, k, (lo, hi), v),
        FieldKind::Quantity(d, e) => qty_ctrl(f.id, f.label, d, e, v),
        FieldKind::Choice(o, d) => choice_ctrl(f, o, d, v),
        FieldKind::Text => text_ctrl(f, v),
        FieldKind::Toggle(checked) => PanelControlSpec::Toggle {
            id: f.id.into(),
            label: f.label.into(),
            checked: match v.get(f.id) {
                Some(PanelValue::Toggle(value)) => *value,
                _ => checked,
            },
        },
    }
}

fn sel_ctrl(
    id: &str,
    label: &str,
    kind: SelectorKind,
    bounds: (usize, Option<usize>),
    values: &BTreeMap<String, PanelValue>,
) -> PanelControlSpec {
    let selected_count = match values.get(id) {
        Some(PanelValue::Selection(items)) => items.len(),
        _ => 0,
    };
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count: bounds.0,
        max_count: bounds.1,
        selected_count,
    }
}

fn qty_ctrl(
    id: &str,
    label: &str,
    dimension: Dimension,
    default_expr: &str,
    values: &BTreeMap<String, PanelValue>,
) -> PanelControlSpec {
    let expression = match values.get(id) {
        Some(PanelValue::Expression(expr)) => expr.clone(),
        _ => default_expr.into(),
    };
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression,
        parameter_menu: true,
    }
}

fn choice_ctrl(
    field: FieldBlueprint,
    options: &[&str],
    default_selected: &str,
    values: &BTreeMap<String, PanelValue>,
) -> PanelControlSpec {
    let selected = match values.get(field.id) {
        Some(PanelValue::Choice(choice)) => choice.clone(),
        _ => default_selected.into(),
    };
    PanelControlSpec::EnumChoice {
        id: field.id.into(),
        label: field.label.into(),
        options: options.iter().map(|s| (*s).into()).collect(),
        selected,
        radio: field.look == FieldLook::Radio,
    }
}

fn text_ctrl(field: FieldBlueprint, values: &BTreeMap<String, PanelValue>) -> PanelControlSpec {
    let value = match values.get(field.id) {
        Some(PanelValue::Text(text)) => text.clone(),
        _ => String::new(),
    };
    PanelControlSpec::TextInput {
        id: field.id.into(),
        label: field.label.into(),
        value,
        required: field.look == FieldLook::Required,
    }
}

/// Real `RecipeCodec<DrawingRecipe>` backed by JSON serialization and `DrawingDocument::from_recipe`.
pub(crate) fn drawing_recipe_codec() -> RecipeCodec<DrawingRecipe> {
    RecipeCodec {
        section: "drawing",
        schema_version: 1,
        encode: encode_recipe,
        decode: decode_recipe,
    }
}

fn encode_recipe(recipe: &DrawingRecipe) -> Result<Vec<u8>, DomainError> {
    serde_json::to_vec(recipe).map_err(|e| codec_err("encode", e))
}

fn decode_recipe(bytes: &[u8]) -> Result<DrawingRecipe, DomainError> {
    // JSON is YAML. The JSON reader gives a number of a type with a `kind` tag as a map when
    // `arbitrary_precision` is on, and `oblikovati-api` turns that on for the full build (#4399).
    let recipe: DrawingRecipe =
        serde_yaml_ng::from_slice(bytes).map_err(|e| codec_err("decode", e))?;
    let doc =
        crate::model::DrawingDocument::from_recipe(recipe).map_err(|e| codec_err("validate", e))?;
    Ok(doc.recipe().clone())
}

#[cfg(test)]
#[path = "spec_tests.rs"]
mod tests;

fn codec_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("drawingRecipe.{subject}"),
        expected: detail.to_string(),
    }
}
