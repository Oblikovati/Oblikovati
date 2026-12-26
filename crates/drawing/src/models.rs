// SPDX-License-Identifier: GPL-2.0-only
//! The open models that the views of a drawing show. Each view can show its own part or assembly,
//! thus all readers of a view ask here and not for "the part" of the drawing (#4434).

use crate::{
    model::DrawingBaseViewDefinition,
    presentation::{ModelEdges, SheetPresenter},
    projection::{ProjectedDrawingView, proj_err, require_part_healthy, validate_view_placement},
};
use oblikovati_assembly::EvaluatedAssembly;
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;
use std::collections::BTreeMap;

/// The current result of one model.
#[derive(Clone, Copy)]
pub enum DrawingModel<'a> {
    Part(&'a EvaluatedPart),
    Assembly(&'a EvaluatedAssembly),
}

/// A part of a model at its place. An assembly names each of its parts, thus the edges of two
/// equal components stay different.
pub(crate) struct PlacedPart<'a> {
    pub name: String,
    pub part: &'a EvaluatedPart,
    pub place: [f64; 16],
}

/// The place of a part that is the model itself.
#[rustfmt::skip]
const IN_PLACE: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 0.0,
    0.0, 0.0, 0.0, 1.0,
];

impl PlacedPart<'_> {
    /// The name of an edge in the whole model. The key of a part that is the model stays as it is,
    /// because the drawings of the users have it.
    pub(crate) fn edge_name(&self, key: String) -> String {
        match self.name.as_str() {
            "" => key,
            component => format!("{component}:{key}"),
        }
    }
}

impl<'a> DrawingModel<'a> {
    /// The healthy parts that a view shows; a hidden component is not one of them.
    pub(crate) fn parts(self) -> Result<Vec<PlacedPart<'a>>, DomainError> {
        let parts = match self {
            Self::Part(part) => vec![PlacedPart {
                name: String::new(),
                part,
                place: IN_PLACE,
            }],
            Self::Assembly(assembly) => visible_components(assembly)?,
        };
        parts
            .iter()
            .try_for_each(|placed| require_part_healthy(placed.part))?;
        Ok(parts)
    }
}

fn visible_components(assembly: &EvaluatedAssembly) -> Result<Vec<PlacedPart<'_>>, DomainError> {
    let shown = assembly.occurrences().iter().filter(|one| !one.hidden);
    let placed = shown.map(|one| {
        let path = one.occurrence_path.iter().map(u64::to_string);
        PlacedPart {
            name: path.collect::<Vec<_>>().join("/"),
            part: one.part.as_ref(),
            place: one.world_transform,
        }
    });
    let parts: Vec<_> = placed.collect();
    if parts.is_empty() {
        let expected = "at least one visible evaluated occurrence";
        return Err(proj_err("assembly", expected));
    }
    Ok(parts)
}

/// The open models of a drawing: its own model, and the models that single views name.
///
/// # Example
/// ```
/// use oblikovati_drawing::{DrawingBaseViewDefinition, DrawingModels};
/// use oblikovati_api::types::BASE_VIEW_FRONT;
/// let view = DrawingBaseViewDefinition::new("VIEW1", BASE_VIEW_FRONT, 1.0, [0.0; 2]).unwrap();
/// let views = [view];
/// let models = DrawingModels::default();
/// assert!(models.project(&views, &views[0]).unwrap().is_none(), "no model is open");
/// ```
#[derive(Clone, Default)]
pub struct DrawingModels<'a> {
    own: Option<DrawingModel<'a>>,
    named: BTreeMap<String, DrawingModel<'a>>,
}

impl<'a> DrawingModels<'a> {
    /// The models of a drawing whose own model is `own`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::DrawingModels;
    /// let nothing_is_open = DrawingModels::new(None);
    /// ```
    pub fn new(own: Option<DrawingModel<'a>>) -> Self {
        Self {
            own,
            named: BTreeMap::new(),
        }
    }

    /// The models of a drawing that shows one part.
    /// Example: `DrawingModels::of_part(Some(&bracket)).project(views, view)?`.
    pub fn of_part(part: Option<&'a EvaluatedPart>) -> Self {
        Self::new(part.map(DrawingModel::Part))
    }

    /// Add the model that views name with `reference`.
    /// Example: `models.add("bracket.opd", DrawingModel::Part(&bracket))`.
    pub fn add(&mut self, reference: impl Into<String>, model: DrawingModel<'a>) {
        self.named.insert(reference.into(), model);
    }

    /// The model of a view; `None` when it is not open. A view without a name of a model shows
    /// the model of its parent, or the own model of the drawing.
    pub(crate) fn of_view(
        &self,
        views: &[DrawingBaseViewDefinition],
        view: &DrawingBaseViewDefinition,
    ) -> Option<DrawingModel<'a>> {
        match view.resolved_model_reference(views, "") {
            "" => self.own,
            name => self.named.get(name).copied(),
        }
    }

    /// Show `view` with all its edits; `None` for a draft view and for a model that is not open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingBaseViewDefinition, DrawingModels};
    /// use oblikovati_api::types::BASE_VIEW_FRONT;
    /// let view = DrawingBaseViewDefinition::new("V", BASE_VIEW_FRONT, 1.0, [0.0; 2]).unwrap();
    /// let views = [view];
    /// let shown = DrawingModels::default().project(&views, &views[0]).unwrap();
    /// assert!(shown.is_none(), "the model is not open");
    /// ```
    pub fn project(
        &self,
        views: &[DrawingBaseViewDefinition],
        view: &DrawingBaseViewDefinition,
    ) -> Result<Option<ProjectedDrawingView>, DomainError> {
        let model = self.of_view(views, view);
        let Some(model) = model.filter(|_| view.draft_size_mm.is_none()) else {
            return Ok(None);
        };
        validate_view_placement(view)?;
        let shown = SheetPresenter::new(views, model.parts()?);
        shown.present(view).map(Some)
    }

    /// Show `view`, or tell why it cannot show its model. `own` is the name of the own model.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingBaseViewDefinition, DrawingModels};
    /// use oblikovati_api::types::BASE_VIEW_FRONT;
    /// let view = DrawingBaseViewDefinition::new("V", BASE_VIEW_FRONT, 1.0, [0.0; 2]).unwrap();
    /// let views = [view];
    /// let cause = DrawingModels::default().shown(&views, &views[0], "a.opd").unwrap_err();
    /// assert_eq!(cause, "the model \"a.opd\" is not open");
    /// ```
    pub fn shown(
        &self,
        views: &[DrawingBaseViewDefinition],
        view: &DrawingBaseViewDefinition,
        own: &str,
    ) -> Result<Option<ProjectedDrawingView>, String> {
        let shown = self.project(views, view);
        let shown = shown.map_err(|cause| cause.to_string())?;
        if shown.is_none() && view.draft_size_mm.is_none() {
            let name = view.resolved_model_reference(views, own);
            return Err(format!("the model {name:?} is not open"));
        }
        Ok(shown)
    }

    /// The named edges of the model in `view`.
    pub(crate) fn edges<'v>(
        &self,
        views: &'v [DrawingBaseViewDefinition],
        view: &'v DrawingBaseViewDefinition,
    ) -> Result<Option<ModelEdges<'v>>, DomainError> {
        let model = self.of_view(views, view);
        let edges = model.map(|model| ModelEdges::of_view(views, view, &model.parts()?));
        edges.transpose()
    }
}
