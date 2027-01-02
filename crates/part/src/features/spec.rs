// SPDX-License-Identifier: GPL-2.0-only
//! Shared declarative specification, slice callbacks, panel builder, and real `RecipeCodec`
//! used by all vertical Part `FeatureSlice` modules.

pub(crate) use super::field::FieldBlueprint;
use super::{
    field::build_controls,
    panel_input::PanelRequestFn,
    shown_fields::{is_shown, without_unavailable},
    surfacing_slices::{subdiv_tools, surface_repair, tool_title},
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{part::PartFeatureDefinition, work_plane::WorkPlaneRecipe},
};
use oblikovati_api::{
    types::{BASE_ENVIRONMENT, ButtonStyle, PART_RIBBON},
    wire::{EditFeatureArgs, FeatureScalar},
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    PanelSection, PanelValue, PropertyPanelSpec, RecipeCodec, ShortcutChord, ToolLaunchMode,
    TriggerMode, WireEndpoint,
};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

/// Static metadata owned by one vertical Part feature slice.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PartSliceMeta {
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
    pub(crate) supports_dim_input: bool,
    pub(crate) wire_endpoints: &'static [WireEndpoint],
}

/// Declarative section grouping controls in a feature's `PropertyPanelSpec`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SectionBlueprint {
    pub(crate) id: &'static str,
    pub(crate) title: &'static str,
    pub(crate) collapsed: bool,
    pub(crate) fields: &'static [FieldBlueprint],
}

/// A section that is open when the panel opens.
pub(crate) const fn open_section(
    id: &'static str,
    title: &'static str,
    fields: &'static [FieldBlueprint],
) -> SectionBlueprint {
    SectionBlueprint {
        id,
        title,
        collapsed: false,
        fields,
    }
}

/// Slice-owned Browser Edit hydration callback.
pub(crate) type HydrateEditFn = fn(&PartFeatureDefinition, &PartDocument) -> InitialPanelValues;

/// Slice-owned `METHOD_FEATURES_GET` scalar extraction callback.
pub(crate) type FeatureScalarsFn =
    fn(&PartFeatureDefinition, &ParameterSheet) -> Vec<FeatureScalar>;

/// Slice-owned `METHOD_FEATURES_EDIT` non-destructive mutation callback.
pub(crate) type ApplyEditFn = fn(
    &mut PartDocument,
    &mut PartEvaluationService,
    &PartFeatureDefinition,
    &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError>;

/// Complete declarative contract and vertical callbacks for one `PartFeatureKind` slice.
#[derive(Clone, Copy)]
pub(crate) struct PartSliceSpec {
    pub(crate) meta: PartSliceMeta,
    pub(crate) sections: &'static [SectionBlueprint],
    pub(crate) primary_quantity_id: Option<&'static str>,
    pub(crate) require_positive_primary: bool,
    pub(crate) hydrate_edit: HydrateEditFn,
    pub(crate) scalars: FeatureScalarsFn,
    pub(crate) apply_edit: ApplyEditFn,
    pub(crate) panel_request: PanelRequestFn,
    /// The bodies of a new feature are the selection after OK (#4405).
    pub(crate) selects_result: bool,
}

/// Hydrated panel values used when opening a slice in `ToolLaunchMode::Edit`.
pub(crate) type InitialPanelValues = BTreeMap<String, PanelValue>;

/// Build an [`InitialPanelValues`] map from `(id, value)` pairs.
pub(crate) fn panel_map<const N: usize>(pairs: [(&str, PanelValue); N]) -> InitialPanelValues {
    pairs.into_iter().map(|(k, v)| (k.into(), v)).collect()
}

/// Format a numeric scalar as a `PanelValue::Expression` with `unit`.
///
/// Twelve digits keep the authored value and hide the noise of a unit conversion.
pub(crate) fn expr_val(value: f64, unit: &str) -> PanelValue {
    let rounded: f64 = format!("{value:.11e}").parse().unwrap_or(value);
    PanelValue::Expression(format!("{rounded} {unit}").trim_end().to_owned())
}

/// Wrap one or more selection tags as a `PanelValue::Selection`.
pub(crate) fn sel_val(items: Vec<String>) -> PanelValue {
    PanelValue::Selection(items)
}

/// Build the canonical [`CommandDescriptor`] for one Part slice.
pub(crate) fn build_descriptor(spec: &PartSliceSpec) -> CommandDescriptor {
    let m = &spec.meta;
    let mut desc = CommandDescriptor::builtin(m.command_id, m.label);
    desc.ribbon = PART_RIBBON;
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

fn build_keywords(m: &PartSliceMeta) -> Vec<String> {
    let mut words = vec![
        "part".into(),
        m.label.to_ascii_lowercase(),
        m.primary_word.to_ascii_lowercase(),
        m.alias.to_ascii_lowercase(),
    ];
    words.extend(m.aliases.iter().map(|a| a.to_ascii_lowercase()));
    words
}

/// Build the canonical [`BindableOperation`] list (enforcing ADR-0048 modifier chords).
pub(crate) fn build_bindings(spec: &PartSliceSpec) -> Vec<BindableOperation> {
    let m = &spec.meta;
    let chord = m
        .default_chord
        .map(|raw| ShortcutChord::parse(raw).expect("Part slice default chord obeys ADR-0048"));
    vec![BindableOperation {
        operation_id: m.command_id.into(),
        command_id: m.command_id.into(),
        display_name: m.label.into(),
        scope: BindingScope::Environment(BASE_ENVIRONMENT),
        trigger: TriggerMode::PressOnce,
        default_chord: chord,
    }]
}

/// Build the canonical [`CommandBarGrammar`] for one Part slice.
pub(crate) fn build_grammar(spec: &PartSliceSpec) -> CommandBarGrammar {
    let m = &spec.meta;
    let mut aliases = Vec::with_capacity(1 + m.aliases.len());
    push_unique_alias(&mut aliases, m.alias, m.primary_word);
    for alias in m.aliases {
        push_unique_alias(&mut aliases, alias, m.primary_word);
    }
    CommandBarGrammar {
        primary_word: m.primary_word.into(),
        aliases,
        syntax: m.syntax.into(),
        prompt_options: m.options.iter().map(|s| (*s).into()).collect(),
    }
}

fn push_unique_alias(out: &mut Vec<String>, candidate: &str, primary: &str) {
    if candidate.is_empty() || candidate.eq_ignore_ascii_case(primary) {
        return;
    }
    if !out.iter().any(|item| item.eq_ignore_ascii_case(candidate)) {
        out.push(candidate.into());
    }
}

fn panel_title(label: &str, mode: ToolLaunchMode) -> String {
    match mode {
        ToolLaunchMode::Create => label.to_owned(),
        ToolLaunchMode::Edit { .. } => format!("Edit {label}"),
    }
}

/// Build a [`PropertyPanelSpec`] from static blueprints plus live field overrides.
pub(crate) fn build_panel(
    spec: &PartSliceSpec,
    mode: ToolLaunchMode,
    values: &BTreeMap<String, PanelValue>,
) -> PropertyPanelSpec {
    let command = spec.meta.command_id;
    let title = panel_title(tool_title(command, values).unwrap_or(spec.meta.label), mode);
    let mut panel = PropertyPanelSpec::new(command, title);
    panel.has_small_tables = true;
    let sections = spec.sections.iter();
    let sections = sections.map(|sec| build_section(command, sec, values));
    // A title without a control tells nothing.
    panel.sections = sections.filter(|it| !it.controls.is_empty()).collect();
    match command {
        surface_repair::EDIT_MESH_COMMAND => surface_repair::fit_panel(&mut panel, mode, values),
        subdiv_tools::COMMAND => subdiv_tools::fit_panel(&mut panel, mode, values),
        _ => {}
    }
    panel
}

fn build_section(
    command: &str,
    sec: &SectionBlueprint,
    values: &BTreeMap<String, PanelValue>,
) -> PanelSection {
    let fields = sec.fields.iter().copied();
    let controls = fields
        .filter(|field| is_shown(command, field.id(), values))
        .flat_map(|field| build_controls(field, values))
        .map(|control| without_unavailable(command, control, values))
        .collect();
    PanelSection {
        id: sec.id.into(),
        title: sec.title.into(),
        collapsed: sec.collapsed,
        controls,
    }
}

/// Real `RecipeCodec<PartFeatureDefinition>` delegating to the versioned `WorkPlaneRecipe`.
pub(crate) fn part_recipe_codec() -> RecipeCodec<PartFeatureDefinition> {
    RecipeCodec {
        section: "partFeature",
        schema_version: 1,
        encode: encode_part_definition,
        decode: decode_part_definition,
    }
}

fn encode_part_definition(def: &PartFeatureDefinition) -> Result<Vec<u8>, DomainError> {
    serde_json::to_vec(&def.recipe()).map_err(|err| DomainError::Validation {
        subject: "partFeature.encode".into(),
        expected: err.to_string(),
    })
}

fn decode_part_definition(bytes: &[u8]) -> Result<PartFeatureDefinition, DomainError> {
    let recipe: WorkPlaneRecipe =
        serde_json::from_slice(bytes).map_err(|err| DomainError::Validation {
            subject: "partFeature.decode".into(),
            expected: err.to_string(),
        })?;
    PartFeatureDefinition::from_recipe(recipe).map_err(|err| DomainError::Validation {
        subject: "partFeature.from_recipe".into(),
        expected: err.to_string(),
    })
}

/// Shared CRUD wire endpoints for Part `FeatureSlice` modules (`features.{add,edit,get}`).
pub(crate) const FEATURE_WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(
        oblikovati_api::wire::METHOD_FEATURES_ADD,
        "Add a Part feature",
    ),
    WireEndpoint::host_command(
        oblikovati_api::wire::METHOD_FEATURES_EDIT,
        "Edit a Part feature",
    ),
    WireEndpoint::host_query(
        oblikovati_api::wire::METHOD_FEATURES_GET,
        "Inspect a Part feature",
    ),
];

/// Declarative configuration for a `3D Model / Modify` vertical `PartSliceSpec`.
pub(crate) struct ModifySliceConfig {
    pub(crate) command_id: &'static str,
    pub(crate) label: &'static str,
    pub(crate) alias: &'static str,
    pub(crate) primary_word: &'static str,
    pub(crate) aliases: &'static [&'static str],
    pub(crate) syntax: &'static str,
    pub(crate) prompt: &'static str,
    pub(crate) options: &'static [&'static str],
    pub(crate) button_style: ButtonStyle,
    pub(crate) sections: &'static [SectionBlueprint],
    pub(crate) primary_quantity_id: Option<&'static str>,
    pub(crate) require_positive_primary: bool,
    pub(crate) hydrate_edit: HydrateEditFn,
    pub(crate) scalars: FeatureScalarsFn,
    pub(crate) apply_edit: ApplyEditFn,
    pub(crate) panel_request: PanelRequestFn,
}

/// Compact `PartSliceSpec` constructor for `3D Model / Modify` vertical slices.
pub(crate) const fn modify_slice_spec(cfg: ModifySliceConfig) -> PartSliceSpec {
    PartSliceSpec {
        meta: modify_slice_meta(&cfg),
        sections: cfg.sections,
        primary_quantity_id: cfg.primary_quantity_id,
        require_positive_primary: cfg.require_positive_primary,
        hydrate_edit: cfg.hydrate_edit,
        scalars: cfg.scalars,
        apply_edit: cfg.apply_edit,
        panel_request: cfg.panel_request,
        selects_result: false,
    }
}

const fn modify_slice_meta(cfg: &ModifySliceConfig) -> PartSliceMeta {
    PartSliceMeta {
        command_id: cfg.command_id,
        label: cfg.label,
        tab: "3D Model",
        category: "Modify",
        alias: cfg.alias,
        primary_word: cfg.primary_word,
        aliases: cfg.aliases,
        syntax: cfg.syntax,
        prompt: cfg.prompt,
        options: cfg.options,
        default_chord: None,
        button_style: cfg.button_style,
        min_picks: required_picks(cfg.sections),
        supports_dim_input: cfg.primary_quantity_id.is_some(),
        wire_endpoints: FEATURE_WIRE,
    }
}

/// The number of items that the selections of the panel need at least.
const fn required_picks(sections: &[SectionBlueprint]) -> usize {
    let (mut count, mut section) = (0, 0);
    while section < sections.len() {
        let mut field = 0;
        while field < sections[section].fields.len() {
            if let FieldBlueprint::Selector { min_count, .. } = sections[section].fields[field] {
                count += min_count;
            }
            field += 1;
        }
        section += 1;
    }
    count
}

/// Compact shared imports for vertical `crates/part/src/features/<name>/` slices.
pub(crate) mod prelude {
    pub(crate) use super::{
        FieldBlueprint, InitialPanelValues, ModifySliceConfig, PartSliceSpec, SectionBlueprint,
        expr_val, modify_slice_spec, panel_map, sel_val,
    };
    pub(crate) use crate::features::panel_values::{
        angle_value, axis_values, body_values, boolean_value, choice_value, face_values,
        length_value, profile_tag, step_values,
    };
    pub(crate) use crate::{
        document::PartDocument,
        eval::PartEvaluationService,
        feature::part::PartFeatureDefinition,
        features::wire_helpers::{
            ResolvedPlaneRef,
            dto::{
                body_key_in_evaluated, decode_wire_ref, decode_wire_refs, deserialize_dto,
                eval_angle_expr_rad, eval_length_expr_cm, last_solid_body_key, owner_body_for_face,
                resolve_solid_target_body,
            },
            first_scalar_f64, json_bool, json_name, plane_at_index, resolve_origin_or_work_plane,
            scalar, scalar_f64_at, scalar_int, wire_err,
        },
    };
    pub(crate) use oblikovati_api::{
        types::{LARGE_ICON_BUTTON, SMALL_ICON_BUTTON},
        wire::{EditFeatureArgs, FeatureScalar, featureargs},
    };
    pub(crate) use oblikovati_command_core::{PanelValue, SelectorKind};
    pub(crate) use oblikovati_foundation::{Dimension, DomainError};
    pub(crate) use oblikovati_parameters::ParameterSheet;
    pub(crate) use serde_json::Value;
}

#[cfg(test)]
#[path = "spec_tests.rs"]
mod tests;
