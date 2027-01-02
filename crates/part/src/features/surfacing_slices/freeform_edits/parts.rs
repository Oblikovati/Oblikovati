// SPDX-License-Identifier: GPL-2.0-only
//! Panel fields and arguments that name parts of a control cage by their numbers.
use super::{
    super::{
        HydrateEditFn, SurfacingSliceConfig,
        source_args::{SourceArgs, finalize_from_sources, selected_body},
        surfacing_slice_spec,
    },
    EditCommand,
};
use crate::{
    feature::surfacing_feature::{
        CageEdit, CagePick, CurveEditRecipe, SurfacingEvalOptions, SurfacingFeatureDefinition,
    },
    features::{
        add_registry::AddedFeature,
        arg_edit::edit_with_args,
        panel_input::{PanelInput, PanelRequestFn},
        spec::prelude::*,
        wire_surfacing_refs::{live_sources, single_body_refs, surface_reference},
    },
};

/// The parts of a cage that a panel can select.
#[derive(Clone, Copy)]
pub(in crate::features::surfacing_slices) enum CagePart {
    Vertex,
    Edge,
    Face,
}

impl CagePart {
    const fn name(self) -> &'static str {
        match self {
            Self::Vertex => "vertex",
            Self::Edge => "edge",
            Self::Face => "face",
        }
    }

    /// The feature and the number in `freeform/<feature>/<part>/<number>`.
    fn read(self, item: &str) -> Option<(u64, usize)> {
        let (id, rest) = item.strip_prefix("freeform/")?.split_once('/')?;
        let (part, number) = rest.split_once('/')?;
        (part == self.name()).then_some(())?;
        Some((id.parse().ok()?, number.parse().ok()?))
    }

    /// The feature and the numbers of the selected parts, all of one body.
    pub(in crate::features::surfacing_slices) fn picked(
        self,
        input: &mut PanelInput<'_>,
        field: &'static str,
    ) -> Result<(u64, Vec<usize>), DomainError> {
        let picked = input.required_picks(field)?;
        let parts: Option<Vec<_>> = picked.iter().map(|item| self.read(item)).collect();
        let owner = parts.as_ref().and_then(|parts| Some(parts.first()?.0));
        if let (Some(parts), Some(id)) = (parts, owner)
            && parts.iter().all(|part| part.0 == id)
        {
            return Ok((id, parts.into_iter().map(|part| part.1).collect()));
        }
        let name = self.name();
        Err(input.refuse(
            field,
            format!("freeform/<feature>/{name}/<number> of one body"),
        ))
    }

    /// The selected parts of one or more bodies. `bodies` gets each new body, and a part has the
    /// place of its body there and its own number.
    pub(in crate::features::surfacing_slices) fn picked_of(
        self,
        input: &mut PanelInput<'_>,
        field: &'static str,
        bodies: &mut Vec<u64>,
    ) -> Result<Vec<CagePick>, DomainError> {
        let picked = input.required_picks(field)?;
        let parts: Option<Vec<_>> = picked.iter().map(|item| self.read(item)).collect();
        let parts = parts.ok_or_else(|| {
            let name = self.name();
            input.refuse(field, format!("freeform/<feature>/{name}/<number>"))
        })?;
        let pick = |(id, number)| [place_of(id, bodies), number];
        Ok(parts.into_iter().map(pick).collect())
    }

    /// The selected bodies, each one time.
    pub(in crate::features::surfacing_slices) fn bodies(
        input: &mut PanelInput<'_>,
        field: &'static str,
    ) -> Result<Vec<u64>, DomainError> {
        let picked = input.required_picks(field)?;
        let id = |item: &String| {
            let id = item.strip_prefix("freeform/")?.split('/').next()?;
            id.parse::<u64>().ok()
        };
        let ids: Option<Vec<u64>> = picked.iter().map(id).collect();
        let ids = ids.ok_or_else(|| input.refuse(field, "freeform/<feature>"))?;
        let mut bodies = Vec::new();
        for id in ids {
            place_of(id, &mut bodies);
        }
        Ok(bodies)
    }

    /// The selection that names parts of the source bodies of a feature.
    pub(in crate::features::surfacing_slices) fn shown_of(
        self,
        cage: &SurfacingFeatureDefinition,
        picks: &[CagePick],
    ) -> PanelValue {
        let (bodies, name) = (source_ids(cage), self.name());
        let item = |[body, number]: &CagePick| {
            let id = bodies.get(*body).copied().unwrap_or_default();
            format!("freeform/{id}/{name}/{number}")
        };
        sel_val(picks.iter().map(item).collect())
    }

    /// The selection that names parts of the source body of a feature.
    pub(in crate::features::surfacing_slices) fn shown(
        self,
        cage: &SurfacingFeatureDefinition,
        numbers: &[usize],
    ) -> PanelValue {
        let body = cage.input_refs().body_refs.first();
        let id = body.and_then(|body| body.bound_feature_id());
        let (id, name) = (id.map_or(0, |id| id.0), self.name());
        let items = numbers.iter();
        sel_val(
            items
                .map(|number| format!("freeform/{id}/{name}/{number}"))
                .collect(),
        )
    }
}

/// The features of the source bodies.
pub(in crate::features::surfacing_slices) fn source_ids(
    cage: &SurfacingFeatureDefinition,
) -> Vec<u64> {
    let bodies = cage.input_refs().body_refs.iter();
    bodies
        .map(|body| body.bound_feature_id().map_or(0, |id| id.0))
        .collect()
}

fn place_of(id: u64, bodies: &mut Vec<u64>) -> usize {
    let known = bodies.iter().position(|body| *body == id);
    known.unwrap_or_else(|| {
        bodies.push(id);
        bodies.len() - 1
    })
}

/// The numbers of cage parts in an argument.
pub(in crate::features::surfacing_slices) fn numbers(
    source: SourceArgs<'_>,
    key: &str,
) -> Result<Vec<usize>, DomainError> {
    let given = source.args.get(key).cloned().unwrap_or_default();
    let label = format!("{} {given}, expected numbers from 0", source.label(key));
    serde_json::from_value(given).map_err(|cause| wire_err(label, cause))
}

pub(in crate::features::surfacing_slices) fn edit_of(
    def: &PartFeatureDefinition,
) -> Option<(&SurfacingFeatureDefinition, &CageEdit)> {
    let PartFeatureDefinition::Surfacing(cage) = def else {
        return None;
    };
    match cage.curve_edit_recipe()? {
        CurveEditRecipe::CageEdit { edit } => Some((cage, edit)),
        _ => None,
    }
}

/// Change the body in argument `body`. The result replaces the body and follows it.
pub(super) fn add_edited_cage(
    (doc, eval): (&mut PartDocument, &mut PartEvaluationService),
    source: SourceArgs<'_>,
    edit: CageEdit,
) -> AddedFeature {
    let selector = selected_body(source.required("body")?);
    let body = surface_reference(doc, eval, &selector, &source.label("body"))?;
    let sources = live_sources(doc, eval, [&body])?;
    let made = edit.operation(
        &sources,
        std::slice::from_ref(&body),
        doc.first_rolled_back(),
    );
    let made = made.map_err(|cause| wire_err(source.kind, cause))?;
    let recipe = Some(CurveEditRecipe::CageEdit { edit });
    let opts = (recipe, SurfacingEvalOptions::default());
    let refs = single_body_refs(Some(body));
    finalize_from_sources((doc, eval), source.kind, made, refs, opts)
}

/// What all of these commands have in common.
const COMMON: SurfacingSliceConfig = SurfacingSliceConfig {
    command_id: "",
    label: "",
    tab: "Freeform",
    category: "Modify",
    alias: "",
    primary_word: "",
    aliases: &[],
    syntax: "",
    prompt: "",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: &[],
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: |_, _| InitialPanelValues::new(),
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: |input| Err(input.refuse("command", "a panel of a freeform tool")),
};

pub(super) const fn edit_slice(
    command: EditCommand,
    sections: &'static [SectionBlueprint],
    hydrate_edit: HydrateEditFn,
    panel_request: PanelRequestFn,
) -> PartSliceSpec {
    surfacing_slice_spec(SurfacingSliceConfig {
        command_id: command.command_id,
        label: command.label,
        alias: command.alias,
        primary_word: command.primary_word,
        syntax: command.syntax,
        prompt: command.prompt,
        sections,
        hydrate_edit,
        panel_request,
        ..COMMON
    })
}
