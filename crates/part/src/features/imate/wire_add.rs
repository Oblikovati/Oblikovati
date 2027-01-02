// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of an iMate.
use super::KIND_IMATE;
use crate::{
    feature::imate::{
        IMateAssemblyType as Assembly, IMateCategory, IMateDefinition, IMateMotionType as Motion,
        IMateRecipe, IMateSolution,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::{datum_angle, datum_length, named_arg, require_unused},
        spec::prelude::*,
    },
};

pub(crate) const ARGS: ArgTable = ArgTable {
    text: &[
        "faceRef", "type", "solution", "offset", "angle", "ratio", "maximum", "minimum",
    ],
    boolean: &["suppress"],
    list: &["matchingList"],
    ..NO_ARGS
};

#[derive(Clone, Copy)]
enum Relation {
    Assembly(Assembly),
    Motion(Motion),
}

const TYPES: &[(&str, Relation)] = &[
    ("Mate", Relation::Assembly(Assembly::Mate)),
    ("Angle", Relation::Assembly(Assembly::Angle)),
    ("Tangent", Relation::Assembly(Assembly::Tangent)),
    ("Insert", Relation::Assembly(Assembly::Insert)),
    ("Rotation", Relation::Motion(Motion::Rotation)),
    (
        "Rotation-Translation",
        Relation::Motion(Motion::RotationTranslation),
    ),
];

impl Relation {
    fn solutions(self) -> &'static [IMateSolution] {
        match self {
            Self::Assembly(kind) => IMateSolution::for_assembly(kind),
            Self::Motion(_) => IMateSolution::for_motion(),
        }
    }

    /// The one size that the relation has.
    fn size(self) -> &'static str {
        match self {
            Self::Assembly(Assembly::Angle) => "angle",
            Self::Assembly(_) => "offset",
            Self::Motion(_) => "ratio",
        }
    }

    fn is_of(self, recipe: &IMateRecipe) -> bool {
        match (self, recipe.category) {
            (Self::Assembly(kind), IMateCategory::Assembly) => kind == recipe.assembly_type,
            (Self::Motion(kind), IMateCategory::Motion) => kind == recipe.motion_type,
            _ => false,
        }
    }
}

/// The name of the type in the request and in the panel.
pub(super) fn type_label(recipe: &IMateRecipe) -> &'static str {
    let mut types = TYPES.iter();
    let found = types.find(|(_, relation)| relation.is_of(recipe));
    found.map_or("Mate", |(name, _)| *name)
}

/// The names of the type and of the solution.
pub(super) fn names_of(recipe: &IMateRecipe) -> (&'static str, &'static str) {
    (type_label(recipe), recipe.solution.label())
}

/// Add an iMate to a face. An assembly uses its type, its solution, and its sizes.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let relation = named_arg(v, "type", TYPES, KIND_IMATE)?;
    let face = v.get("faceRef").and_then(Value::as_str).unwrap_or_default();
    let entity = decode_wire_ref(face, "iMate faceRef")?;
    let mut recipe = IMateRecipe {
        solution: solution(v, relation)?,
        matching_list: matching_list(v)?,
        suppressed: v.get("suppress").and_then(Value::as_bool).unwrap_or(false),
        entity,
        ..sized_recipe(doc, v, relation)?
    };
    recipe.body = owner_body_for_face(&eval.evaluate(doc)?, &recipe.entity, "iMate faceRef")?;
    let imate = IMateDefinition::from_recipe(recipe).map_err(|c| wire_err(KIND_IMATE, c))?;
    let name = json_name(v, "iMate:");
    Ok((name, PartFeatureDefinition::IMate(Box::new(imate))))
}

fn require_unused_imate_sizes(v: &Value, active: &str) -> Result<(), DomainError> {
    let others: Vec<_> = ["offset", "angle", "ratio"]
        .into_iter()
        .filter(|k| *k != active)
        .collect();
    require_unused(v, &others, KIND_IMATE)
}

/// A recipe with the one size of the relation and with its limits.
fn sized_recipe(
    doc: &PartDocument,
    v: &Value,
    relation: Relation,
) -> Result<IMateRecipe, DomainError> {
    let size = relation.size();
    require_unused_imate_sizes(v, size)?;
    let value = sized_text(doc, v, size, size)?;
    let maximum = sized_text(doc, v, "maximum", size)?;
    let minimum = sized_text(doc, v, "minimum", size)?;
    let mut recipe = IMateRecipe {
        max_limit_enabled: !maximum.is_empty(),
        max_limit: maximum,
        min_limit_enabled: !minimum.is_empty(),
        min_limit: minimum,
        ..empty_recipe(relation)
    };
    set_relation_size(&mut recipe, size, value);
    Ok(recipe)
}

fn set_relation_size(recipe: &mut IMateRecipe, size: &str, value: String) {
    match size {
        "angle" => recipe.angle = value,
        "ratio" => recipe.ratio = value,
        _ => recipe.offset = value,
    }
}

fn empty_recipe(relation: Relation) -> IMateRecipe {
    let (category, assembly_type, motion_type) = match relation {
        Relation::Assembly(kind) => (IMateCategory::Assembly, kind, Motion::default()),
        Relation::Motion(kind) => (IMateCategory::Motion, Assembly::default(), kind),
    };
    IMateRecipe {
        version: 1,
        category,
        assembly_type,
        motion_type,
        ..default_imate_recipe()
    }
}

fn default_imate_recipe() -> IMateRecipe {
    IMateRecipe {
        version: 1,
        body: Vec::new(),
        entity: Vec::new(),
        category: IMateCategory::Assembly,
        assembly_type: Assembly::default(),
        motion_type: Motion::default(),
        solution: IMateSolution::default(),
        offset: String::new(),
        angle: String::new(),
        ratio: String::new(),
        max_limit_enabled: false,
        max_limit: String::new(),
        min_limit_enabled: false,
        min_limit: String::new(),
        matching_list: Vec::new(),
        suppressed: false,
    }
}

/// The solution of the request, or the first one of the type.
fn solution(v: &Value, relation: Relation) -> Result<IMateSolution, DomainError> {
    let solutions = relation.solutions().iter();
    let names: Vec<_> = solutions.map(|it| (it.label(), *it)).collect();
    named_arg(v, "solution", &names, KIND_IMATE)
}

/// The text of a size, after a check that it has the unit of `size`. The assembly reads the text.
fn sized_text(doc: &PartDocument, v: &Value, key: &str, size: &str) -> Result<String, DomainError> {
    let text = v
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim();
    if text.is_empty() {
        return Ok(String::new());
    }
    let (is_size, expected) = match size {
        "angle" => (datum_angle(doc, v, key).is_ok(), "an angle"),
        "ratio" => (text.parse::<f64>().is_ok_and(f64::is_finite), "a number"),
        _ => (datum_length(doc, v, key).is_ok(), "a length"),
    };
    if !is_size {
        return Err(wire_err(format!("{KIND_IMATE} {key} {text:?}"), expected));
    }
    Ok(text.to_owned())
}

fn matching_list(v: &Value) -> Result<Vec<String>, DomainError> {
    let raw = v.get("matchingList").cloned().unwrap_or_default();
    let names: Result<Option<Vec<String>>, _> = serde_json::from_value(raw);
    let names = names.map_err(|cause| wire_err("iMate matchingList", cause))?;
    let names = names.unwrap_or_default();
    match names.iter().find(|name| name.trim().is_empty()) {
        None => Ok(names),
        Some(name) => Err(wire_err(
            format!("iMate matchingList {name:?}"),
            "a name that is not empty",
        )),
    }
}
