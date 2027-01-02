// SPDX-License-Identifier: GPL-2.0-only
//! The body that the Extrude panel makes: a solid, or a surface of open curves (#4432).
use super::{end_faces, face_profile};
use crate::{
    document::PartDocument,
    eval::default_part_policy,
    feature::sketch_prism::SketchPrismSelection,
    features::{
        field::{NEW_SOLID, toggle},
        panel_input::{PanelInput, PickedSketch, SketchPick},
        spec::{FieldBlueprint, InitialPanelValues},
    },
    kernel::sketch_prism::discover_open_sketch_chains,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

pub(super) const SURFACE: &str = "surface";
const PRIMITIVE: &str = "primitive";
pub(super) const DEFAULT_DISTANCE: &str = "10 mm";
const MATCH_SHAPE: &str = "match_shape";

pub(super) const SURFACE_FIELD: FieldBlueprint = toggle(SURFACE, "Surface Output", false);
/// The panel never shows this. A primitive command sets it, and a primitive is always a solid.
pub(super) const PRIMITIVE_FIELD: FieldBlueprint = toggle(PRIMITIVE, "Primitive", false);

/// Through All keeps the distance for the time when the user selects a distance again. The panel
/// shows it in parentheses, because it does not drive the extrusion.
pub(crate) fn kept_distance(values: &InitialPanelValues) -> Option<(&'static str, String)> {
    let through_all = PanelValue::Choice("Through All".into());
    if values.get("extent") != Some(&through_all) {
        return None;
    }
    let distance = match values.get("distance") {
        Some(PanelValue::Expression(distance)) => distance.trim(),
        _ => DEFAULT_DISTANCE,
    };
    Some(("extent", format!("Distance ({distance})")))
}

/// If the solid continues an open profile to the faces around it. A closed profile is complete,
/// thus the user sees the choice but cannot change it.
pub(super) const MATCH_SHAPE_FIELD: FieldBlueprint = toggle(MATCH_SHAPE, "Match Shape", true);

/// The fields that a closed profile fixes. A surface has no such field, and a solid takes no
/// other profile.
pub(crate) const fn disabled() -> &'static [&'static str] {
    &[MATCH_SHAPE]
}

pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let is_on = |toggle: &str| values.get(toggle) == Some(&PanelValue::Toggle(true));
    let operation = match values.get("boolean") {
        Some(PanelValue::Choice(operation)) => operation.as_str(),
        _ => "",
    };
    match field {
        SURFACE => !is_on(PRIMITIVE),
        PRIMITIVE => false,
        // A surface changes no solid.
        "boolean" | "flip_side" | "solids" | MATCH_SHAPE if is_on(SURFACE) => false,
        "flip_side" => operation == "Cut",
        "solids" => operation != NEW_SOLID,
        _ => end_faces::is_shown(field, values),
    }
}

/// The profiles of one sketch, or a planar face whose boundary is the profile.
pub(super) fn profile_arguments(
    input: &mut PanelInput<'_>,
) -> Result<Map<String, Value>, DomainError> {
    input.not_applicable(&[MATCH_SHAPE]);
    let picks = input.picks("profiles")?;
    if picks.iter().any(|item| item.starts_with("face:")) {
        return face_argument(input, &picks);
    }
    let (sketch, profiles) = profiles(input)?;
    Ok(Map::from_iter([
        ("sketchIndex".to_owned(), json!(sketch.index)),
        ("profileIndices".to_owned(), json!(profiles)),
    ]))
}

fn face_argument(
    input: &mut PanelInput<'_>,
    picks: &[String],
) -> Result<Map<String, Value>, DomainError> {
    let [face] = picks else {
        return Err(input.refuse("profiles", "one planar face, or profiles of one sketch"));
    };
    input.not_applicable(&[PRIMITIVE]);
    let face = input.face_key("profiles", face)?;
    input.plane_normal("profiles", &face)?;
    let argument = face_profile::ARGUMENT.to_owned();
    Ok(Map::from_iter([(argument, json!(face))]))
}

/// The sketch and the numbers of its profiles. A surface can also have an open chain of curves,
/// and one curve stands for all of its chain. The chains have the numbers after the profiles.
fn profiles(input: &mut PanelInput<'_>) -> Result<(PickedSketch, Vec<u64>), DomainError> {
    input.not_applicable(&[PRIMITIVE]);
    let is_curve = |item: &String| item.contains("/entity/");
    if !input.toggle(SURFACE)? || !input.picks("profiles")?.iter().any(is_curve) {
        return input.profiles("profiles");
    }
    let picks = input.sketch_picks("profiles")?;
    let sketch = picks[0].sketch;
    let number = |pick: &SketchPick| {
        let is_same = pick.sketch == sketch;
        let number = is_same.then(|| profile_number(input.doc, pick)).flatten();
        number.ok_or_else(|| input.refuse("profiles", "profiles or open curves of one sketch"))
    };
    let numbers = picks.iter().map(number);
    let numbers: BTreeSet<u64> = numbers.collect::<Result<_, _>>()?;
    Ok((sketch, numbers.into_iter().collect()))
}

fn profile_number(doc: &PartDocument, pick: &SketchPick) -> Option<u64> {
    let (kind, number) = pick.item.as_ref()?;
    if kind == "profile" {
        return Some(*number);
    }
    let has_curve = |chain: &SketchPrismSelection| {
        let mut curves = chain.outer.iter();
        curves.any(|member| member.curve.0 == *number)
    };
    let chain = open_chains(doc, pick.sketch.id)
        .iter()
        .position(has_curve)?;
    let profiles = doc.discover_sketch_profiles(pick.sketch.id, default_part_policy());
    u64::try_from(profiles.map_or(0, |profiles| profiles.len()) + chain).ok()
}

fn open_chains(doc: &PartDocument, sketch: DocumentSketchId) -> Vec<SketchPrismSelection> {
    let placed = doc.sketches().get(sketch).ok();
    placed.map_or_else(Vec::new, |placed| {
        discover_open_sketch_chains(placed.geometry(), None)
    })
}

/// The panel reference of an open chain: its first curve.
pub(super) fn open_chain_tag(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    selection: &SketchPrismSelection,
) -> Option<String> {
    let chain = open_chains(doc, sketch).into_iter();
    let chain = chain.into_iter().find(|chain| chain == selection)?;
    let first = chain.outer.first()?;
    Some(format!("sketch:{}/entity/{}", sketch.0, first.curve.0))
}
