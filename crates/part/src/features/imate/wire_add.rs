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
    let face = v.get("faceRef").and_then(Value::as_str);
    let entity = decode_wire_ref(face.unwrap_or_default(), "iMate faceRef")?;
    let sized = sized_recipe(doc, v, relation)?;
    let mut recipe = IMateRecipe {
        solution: solution(v, relation)?,
        matching_list: matching_list(v)?,
        entity,
        ..sized
    };
    recipe.body = owner_body_for_face(&eval.evaluate(doc)?, &recipe.entity, "iMate faceRef")?;
    let imate =
        IMateDefinition::from_recipe(recipe).map_err(|cause| wire_err(KIND_IMATE, cause))?;
    let definition = PartFeatureDefinition::IMate(Box::new(imate));
    // The next number follows: "iMate:1", as an assembly shows and matches the names.
    Ok((json_name(v, "iMate:"), definition))
}

/// A recipe with the one size of the relation and with its limits.
fn sized_recipe(
    doc: &PartDocument,
    v: &Value,
    relation: Relation,
) -> Result<IMateRecipe, DomainError> {
    let size = relation.size();
    let mut others = vec!["offset", "angle", "ratio"];
    others.retain(|key| *key != size);
    require_unused(v, &others, KIND_IMATE)?;
    let read = |key| sized_text(doc, v, key, size);
    let [value, maximum, minimum] = [read(size)?, read("maximum")?, read("minimum")?];
    let mut recipe = IMateRecipe {
        max_limit_enabled: !maximum.is_empty(),
        max_limit: maximum,
        min_limit_enabled: !minimum.is_empty(),
        min_limit: minimum,
        ..empty_recipe(relation)
    };
    match size {
        "angle" => recipe.angle = value,
        "ratio" => recipe.ratio = value,
        _ => recipe.offset = value,
    }
    Ok(recipe)
}

fn empty_recipe(relation: Relation) -> IMateRecipe {
    let (category, assembly_type, motion_type) = match relation {
        Relation::Assembly(kind) => (IMateCategory::Assembly, kind, Motion::default()),
        Relation::Motion(kind) => (IMateCategory::Motion, Assembly::default(), kind),
    };
    IMateRecipe {
        version: 1,
        body: Vec::new(),
        entity: Vec::new(),
        category,
        assembly_type,
        motion_type,
        solution: IMateSolution::default(),
        offset: String::new(),
        angle: String::new(),
        ratio: String::new(),
        max_limit_enabled: false,
        max_limit: String::new(),
        min_limit_enabled: false,
        min_limit: String::new(),
        matching_list: Vec::new(),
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
    let subject = format!("{KIND_IMATE} {key} {text:?}");
    let is_size = match size {
        "angle" => datum_angle(doc, v, key).is_ok(),
        "ratio" => text.parse::<f64>().is_ok_and(f64::is_finite),
        _ => datum_length(doc, v, key).is_ok(),
    };
    let expected = match size {
        "angle" => "an angle",
        "ratio" => "a number",
        _ => "a length",
    };
    match is_size {
        true => Ok(text.to_owned()),
        false => Err(wire_err(subject, expected)),
    }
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
