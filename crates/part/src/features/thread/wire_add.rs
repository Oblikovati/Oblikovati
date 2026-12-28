// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Thread.
use crate::{
    eval::EvaluatedPart,
    feature::{
        thread::{ThreadDefinition, ThreadHandedness, ThreadRecipe, ThreadSpecification},
        work_geometry::DatumLength,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::{
            contract_args, datum_length, positive_length, refuse_unavailable, require_choice,
            require_unused,
        },
        selection::face_selection,
        spec::prelude::*,
        wire_threads_model::{NamedThread, named_thread},
    },
};
use oblikovati_api::wire::featureargs::Thread;

pub(crate) const ARGS: ArgTable = ArgTable {
    text: &["faceRef", "designation", "class", "length", "offset"],
    boolean: &["cut", "tapered", "leftHanded"],
    choice: &[("modelDiameter", &["major"])],
    ..NO_ARGS
};

/// The end of a designation that tells the hand of the thread, as in `M8x1.25-LH`.
const LEFT_HAND_MARK: &str = "-LH";

const UNAVAILABLE: &[(&str, &str)] = &[
    ("cut", "the engine shows a thread but does not cut it"),
    ("tapered", "the engine has no tapered thread"),
];

/// Put a cosmetic thread on one cylindrical or conical face. The body does not change.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let args: Thread = contract_args(v, featureargs::KIND_THREAD)?;
    refuse_unavailable(v, UNAVAILABLE, "thread")?;
    require_choice(v, "modelDiameter", "major", "thread")?;
    let part = eval.evaluate(doc)?;
    let recipe = recipe(doc, &part, v, &args)?;
    let thread =
        ThreadDefinition::from_recipe(recipe).map_err(|cause| wire_err("thread", cause))?;
    let definition = PartFeatureDefinition::Thread(Box::new(thread));
    Ok((json_name(v, "Thread"), definition))
}

fn resolve_thread_face(
    part: &EvaluatedPart,
    args: &Thread,
) -> Result<(Vec<u8>, Vec<u8>, bool), DomainError> {
    let face = decode_wire_ref(&args.face_ref, "thread faceRef")?;
    let mut picked = face_selection(part, vec![face], None, "thread")?;
    let face = picked.keys.remove(0);
    let internal = round_surface(part, &face)?;
    Ok((picked.body, face, internal))
}

fn recipe(
    doc: &PartDocument,
    part: &EvaluatedPart,
    v: &Value,
    args: &Thread,
) -> Result<ThreadRecipe, DomainError> {
    let (body, face, internal) = resolve_thread_face(part, args)?;
    let spec = specification(args, internal)?;
    let (depth, offset) = span(doc, v)?;
    require_nonnegative_offset(doc, offset)?;
    Ok(assemble_thread_recipe(body, face, (depth, offset), spec))
}

fn assemble_thread_recipe(
    body: Vec<u8>,
    face: Vec<u8>,
    (depth, offset): (Option<DatumLength>, Option<DatumLength>),
    spec: ThreadSpecification,
) -> ThreadRecipe {
    ThreadRecipe {
        version: 1,
        body,
        face,
        full_depth: depth.is_none(),
        depth,
        offset,
        display_in_model: true,
        spec,
    }
}

/// No length means the full length of the face; then an offset has no meaning.
fn span(
    doc: &PartDocument,
    v: &Value,
) -> Result<(Option<DatumLength>, Option<DatumLength>), DomainError> {
    if datum_length(doc, v, "length")?.is_none() {
        require_unused(v, &["offset"], "thread without a length:")?;
        return Ok((None, None));
    }
    let length = positive_length(doc, v, "length", "thread")?;
    Ok((Some(length), datum_length(doc, v, "offset")?))
}

/// Tell if the face is the wall of a hole.
fn round_surface(part: &EvaluatedPart, face: &[u8]) -> Result<bool, DomainError> {
    let (scope, guid) = (part.scope(), part.document_guid());
    let mut bodies = part.evaluation().ordered_bodies();
    let info = bodies.find_map(|body| body.threadable_face_info(scope, guid, face).ok());
    let internal = info.flatten().map(|info| info.internal);
    internal.ok_or_else(|| wire_err("thread faceRef", "a cylindrical or conical face"))
}

/// An offset beyond the face length is valid and hides the cosmetic display; negative offsets are not.
fn require_nonnegative_offset(
    doc: &PartDocument,
    offset: Option<DatumLength>,
) -> Result<(), DomainError> {
    let offset = offset.map(|offset| offset.resolve(doc.parameters()));
    let offset = offset.transpose();
    let offset = offset.map_err(|cause| wire_err("thread offset", cause))?;
    match offset.unwrap_or(0.0) {
        start if start >= 0.0 => Ok(()),
        start => Err(wire_err(format!("thread offset {start} cm"), "0 or more")),
    }
}

fn specification(args: &Thread, internal: bool) -> Result<ThreadSpecification, DomainError> {
    let given = args.designation.trim();
    let right_hand = given.strip_suffix(LEFT_HAND_MARK);
    let designation = right_hand.unwrap_or(given).trim();
    let handedness = match args.left_handed || right_hand.is_some() {
        true => ThreadHandedness::LeftHand,
        false => ThreadHandedness::RightHand,
    };
    let thread = named_thread(designation)?;
    Ok(ThreadSpecification {
        class: thread_class(args.class.trim(), &thread, internal)?,
        thread_type: thread.standard.into(),
        size: thread.size,
        designation: designation.into(),
        handedness,
    })
}

/// The tables give the class of the external thread before the class of the internal one.
fn thread_class(given: &str, thread: &NamedThread, internal: bool) -> Result<String, DomainError> {
    let mut fitting = thread.classes.iter().skip(usize::from(internal)).step_by(2);
    let found = fitting
        .clone()
        .find(|class| given.is_empty() || given == class.as_str());
    found.cloned().ok_or_else(|| {
        let side = if internal { "internal" } else { "external" };
        let names: Vec<_> = fitting.by_ref().collect();
        let expected = format!("one of {names:?} for an {side} {} thread", thread.standard);
        wire_err(format!("thread class {given:?}"), expected)
    })
}

#[cfg(test)]
mod tests {
    use super::require_nonnegative_offset;
    use crate::{doc::PartDocument, feature::work_geometry::DatumLength};

    #[test]
    fn offset_beyond_face_length_is_accepted_and_negative_is_rejected() {
        let doc = PartDocument::new("ThreadOffset");
        assert!(require_nonnegative_offset(&doc, None).is_ok());
        assert!(require_nonnegative_offset(&doc, Some(DatumLength::Constant(0.0))).is_ok());
        assert!(require_nonnegative_offset(&doc, Some(DatumLength::Constant(9.9))).is_ok());
        assert!(require_nonnegative_offset(&doc, Some(DatumLength::Constant(-0.1))).is_err());
    }
}
