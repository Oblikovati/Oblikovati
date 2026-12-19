// SPDX-License-Identifier: GPL-2.0-only
//! Declarative command/panel specification and `RecipeCodec` for Assembly vertical slices.

use crate::assembly::AssemblyOccurrenceRecipe;
use oblikovati_api::types::{ASSEMBLY_RIBBON, BASE_ENVIRONMENT, ButtonStyle};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec, RecipeCodec, SelectorKind,
    ShortcutChord, ToolLaunchMode, TriggerMode, WireEndpoint,
};
use oblikovati_foundation::{Dimension, DomainError};
use std::collections::BTreeMap;

/// Static metadata owned by one vertical Assembly command slice.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AssemblySliceMeta {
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

/// Declarative panel field kind for Assembly tools.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FieldKind {
    Selector(SelectorKind, usize, Option<usize>),
    Quantity(Dimension, &'static str),
    Toggle(bool),
    Text(&'static str, bool),
}

/// Declarative panel field blueprint for Assembly tools.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FieldBlueprint {
    pub(crate) id: &'static str,
    pub(crate) label: &'static str,
    pub(crate) kind: FieldKind,
}

impl FieldBlueprint {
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
        }
    }

    pub(crate) const fn toggle(id: &'static str, label: &'static str, def: bool) -> Self {
        Self {
            id,
            label,
            kind: FieldKind::Toggle(def),
        }
    }

    pub(crate) const fn text(
        id: &'static str,
        label: &'static str,
        def: &'static str,
        required: bool,
    ) -> Self {
        Self {
            id,
            label,
            kind: FieldKind::Text(def, required),
        }
    }
}

/// Declarative panel section for an Assembly command slice.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SectionBlueprint {
    pub(crate) id: &'static str,
    pub(crate) title: &'static str,
    pub(crate) fields: &'static [FieldBlueprint],
}

/// Complete declarative spec for one `AssemblyCommandKind`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AssemblySliceSpec {
    pub(crate) meta: AssemblySliceMeta,
    pub(crate) sections: &'static [SectionBlueprint],
    pub(crate) primary_quantity_id: Option<&'static str>,
}

/// Build the canonical [`CommandDescriptor`] for one Assembly slice.
pub(crate) fn build_descriptor(spec: &AssemblySliceSpec) -> CommandDescriptor {
    let m = &spec.meta;
    let mut desc = CommandDescriptor::builtin(m.command_id, m.label);
    desc.ribbon = ASSEMBLY_RIBBON;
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

fn build_keywords(m: &AssemblySliceMeta) -> Vec<String> {
    let mut words = vec![
        "assembly".into(),
        m.label.to_ascii_lowercase(),
        m.primary_word.to_ascii_lowercase(),
        m.alias.to_ascii_lowercase(),
    ];
    words.extend(m.aliases.iter().map(|a| a.to_ascii_lowercase()));
    words
}

/// Build canonical ADR-0048 keybindings for one Assembly slice.
pub(crate) fn build_bindings(spec: &AssemblySliceSpec) -> Vec<BindableOperation> {
    let m = &spec.meta;
    let chord = m
        .default_chord
        .map(|raw| ShortcutChord::parse(raw).expect("Assembly slice chord obeys ADR-0048"));
    vec![BindableOperation {
        operation_id: m.command_id.into(),
        command_id: m.command_id.into(),
        display_name: m.label.into(),
        scope: BindingScope::Environment(BASE_ENVIRONMENT),
        trigger: TriggerMode::PressOnce,
        default_chord: chord,
    }]
}

/// Build the command-bar grammar for one Assembly slice.
pub(crate) fn build_grammar(spec: &AssemblySliceSpec) -> CommandBarGrammar {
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

/// Build a [`PropertyPanelSpec`] from blueprints plus live tool values.
pub(crate) fn build_panel(
    spec: &AssemblySliceSpec,
    mode: ToolLaunchMode,
    values: &BTreeMap<String, PanelValue>,
) -> PropertyPanelSpec {
    let title = match mode {
        ToolLaunchMode::Create => spec.meta.label.to_owned(),
        ToolLaunchMode::Edit { .. } => format!("Edit {}", spec.meta.label),
    };
    let mut panel = PropertyPanelSpec::new(spec.meta.command_id, title);
    panel.sections = spec
        .sections
        .iter()
        .map(|sec| build_section(sec, values))
        .collect();
    panel
}

fn build_section(sec: &SectionBlueprint, values: &BTreeMap<String, PanelValue>) -> PanelSection {
    PanelSection {
        id: sec.id.into(),
        title: sec.title.into(),
        collapsed: false,
        controls: sec
            .fields
            .iter()
            .map(|f| build_control(*f, values))
            .collect(),
    }
}

fn build_control(f: FieldBlueprint, v: &BTreeMap<String, PanelValue>) -> PanelControlSpec {
    match f.kind {
        FieldKind::Selector(k, lo, hi) => sel_ctrl(f.id, f.label, k, (lo, hi), v),
        FieldKind::Quantity(d, e) => qty_ctrl(f.id, f.label, d, e, v),
        FieldKind::Toggle(d) => toggle_ctrl(f.id, f.label, d, v),
        FieldKind::Text(d, req) => text_ctrl(f.id, f.label, d, req, v),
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

fn toggle_ctrl(
    id: &str,
    label: &str,
    default_checked: bool,
    values: &BTreeMap<String, PanelValue>,
) -> PanelControlSpec {
    let checked = match values.get(id) {
        Some(PanelValue::Toggle(flag)) => *flag,
        _ => default_checked,
    };
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn text_ctrl(
    id: &str,
    label: &str,
    default_value: &str,
    required: bool,
    values: &BTreeMap<String, PanelValue>,
) -> PanelControlSpec {
    let value = match values.get(id) {
        Some(PanelValue::Text(text)) => text.clone(),
        _ => default_value.into(),
    };
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value,
        required,
    }
}

/// Real `RecipeCodec<AssemblyOccurrenceRecipe>` backed by JSON serialization and validation.
pub(crate) fn occurrence_recipe_codec() -> RecipeCodec<AssemblyOccurrenceRecipe> {
    RecipeCodec {
        section: "assemblyOccurrence",
        schema_version: 1,
        encode: encode_occurrence,
        decode: decode_occurrence,
    }
}

fn encode_occurrence(recipe: &AssemblyOccurrenceRecipe) -> Result<Vec<u8>, DomainError> {
    serde_json::to_vec(recipe).map_err(|e| codec_err("encode", e))
}

fn decode_occurrence(bytes: &[u8]) -> Result<AssemblyOccurrenceRecipe, DomainError> {
    let recipe: AssemblyOccurrenceRecipe =
        serde_json::from_slice(bytes).map_err(|e| codec_err("decode", e))?;
    recipe.validate().map_err(|e| codec_err("validate", e))?;
    Ok(recipe)
}

fn codec_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("assemblyOccurrence.{subject}"),
        expected: detail.to_string(),
    }
}
