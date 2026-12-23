// SPDX-License-Identifier: GPL-2.0-only
//! The solid features that `features.add` can make.
use super::{AddKind, kind};
use crate::features::{
    arg_schema::solids as args, bend_part, chamfer, circular_pattern, coil, combine, delete_face,
    direct_edit, draft, emboss, extrude, fillet, finish, hole, loft, mark, mirror, move_body,
    rectangular_pattern, replace_face, revolve, rib, sculpt, shell, sketch_driven_pattern, slot,
    split, sweep, thicken_offset, thread, ucs, unwrap, wire_ext,
};
use oblikovati_api::wire::featureargs;

pub(super) const KINDS: &[AddKind] = &[
    kind(
        featureargs::KIND_EXTRUDE,
        "Extrude a sketch profile into a body, or add, cut, or intersect it.",
        &args::EXTRUDE,
        extrude::wire_add,
    ),
    kind(
        featureargs::KIND_REVOLVE,
        "Revolve a sketch profile about a line of its sketch.",
        &args::REVOLVE,
        revolve::wire_add,
    ),
    kind(
        featureargs::KIND_SWEEP,
        "Sweep a sketch profile along a sketch path.",
        &args::SWEEP,
        sweep::wire_add,
    ),
    kind(
        featureargs::KIND_COIL,
        "Sweep a sketch profile along a helix or a flat spiral.",
        &args::COIL,
        coil::wire_add,
    ),
    kind(
        featureargs::KIND_EMBOSS,
        "Raise or engrave a sketch profile on a body.",
        &args::EMBOSS,
        emboss::wire_add,
    ),
    kind(
        featureargs::KIND_RIB,
        "Make a thin wall from a sketch line to the body.",
        &args::RIB,
        rib::wire_add,
    ),
    kind(
        featureargs::KIND_UNWRAP,
        "Make the flat pattern of a planar or cylindrical face.",
        &args::UNWRAP,
        unwrap::wire_add,
    ),
    kind(
        featureargs::KIND_LOFT,
        "Blend between two or more cross sections.",
        &args::LOFT,
        |doc, _, args| loft::wire_add(doc, args),
    ),
    kind(
        featureargs::KIND_PATTERN_RECTANGULAR,
        "Repeat features or bodies along one or two directions.",
        &args::PATTERN_RECTANGULAR,
        |doc, _, args| rectangular_pattern::wire_add(doc, args),
    ),
    kind(
        featureargs::KIND_PATTERN_CIRCULAR,
        "Repeat features about an axis.",
        &args::PATTERN_CIRCULAR,
        |doc, _, args| circular_pattern::wire_add(doc, args),
    ),
    kind(
        featureargs::KIND_MIRROR,
        "Mirror features or bodies about a plane.",
        &args::MIRROR,
        mirror::wire_add,
    ),
    kind(
        featureargs::KIND_FILLET,
        "Round edges of a body.",
        &args::FILLET,
        fillet::wire_add,
    ),
    kind(
        featureargs::KIND_CHAMFER,
        "Bevel edges of a body.",
        &args::CHAMFER,
        chamfer::wire_add,
    ),
    kind(
        featureargs::KIND_DRAFT,
        "Taper faces relative to a pull direction.",
        &args::DRAFT,
        draft::wire_add,
    ),
    kind(
        featureargs::KIND_HOLE,
        "Make a simple, counterbore, spotface, or countersink hole.",
        &args::HOLE,
        hole::wire_add,
    ),
    kind(
        featureargs::KIND_SHELL,
        "Make a body hollow with a given wall thickness.",
        &args::SHELL,
        shell::wire_add,
    ),
    kind(
        featureargs::KIND_THICKEN,
        "Thicken or offset faces.",
        &args::THICKEN,
        thicken_offset::wire_add,
    ),
    kind(
        featureargs::KIND_COMBINE,
        "Join, cut, or intersect a body with other bodies.",
        &args::COMBINE,
        combine::wire_add,
    ),
    kind(
        featureargs::KIND_SPLIT,
        "Split a body with a plane and keep one side or both.",
        &args::SPLIT,
        split::wire_add_faces,
    ),
    kind(
        featureargs::KIND_SPLIT_SOLID,
        "Split a body with a plane into two bodies.",
        &args::SPLIT_SOLID,
        split::wire_add_solid,
    ),
    kind(
        featureargs::KIND_DIRECT_EDIT,
        "Move, resize, or rotate faces directly.",
        &args::DIRECT_EDIT,
        direct_edit::wire_add,
    ),
    kind(
        featureargs::KIND_DELETE_FACE,
        "Delete faces and heal the body.",
        &args::DELETE_FACE,
        delete_face::wire_add,
    ),
    kind(
        featureargs::KIND_REPLACE_FACE,
        "Replace faces of a body with other faces.",
        &args::REPLACE_FACE,
        replace_face::wire_add,
    ),
    kind(
        featureargs::KIND_SCULPT,
        "Add or remove material between surfaces.",
        &args::SCULPT,
        sculpt::wire_add,
    ),
    kind(
        featureargs::KIND_MOVE_BODY,
        "Move or rotate a body.",
        &args::MOVE_BODY,
        move_body::wire_add,
    ),
    kind(
        featureargs::KIND_NON_PARAMETRIC_BASE_FEATURE,
        "Add a given body as a base feature without parameters.",
        &args::NON_PARAMETRIC_BASE_FEATURE,
        |doc, eval, args| wire_ext::wire_add_non_parametric(doc, eval, args),
    ),
    kind(
        featureargs::KIND_THREAD,
        "Put a cosmetic thread on a cylindrical or conical face.",
        &thread::ARGS,
        thread::wire_add,
    ),
    kind(
        slot::KIND_SLOT,
        "Cut a machined slot from a face into a body.",
        &slot::ARGS,
        slot::wire_add,
    ),
    kind(
        finish::KIND_FINISH,
        "Give faces a coating, a treatment, or a texture.",
        &finish::ARGS,
        finish::wire_add,
    ),
    kind(
        mark::KIND_MARK,
        "Mark faces of a body with the curves of a sketch.",
        &mark::ARGS,
        mark::wire_add,
    ),
    kind(
        featureargs::KIND_BEND_PART,
        "Bend the solid body about a sketch line.",
        &bend_part::ARGS,
        bend_part::wire_add,
    ),
    kind(
        featureargs::KIND_PATTERN_SKETCH_DRIVEN,
        "Copy features to the points of a sketch.",
        &sketch_driven_pattern::ARGS,
        sketch_driven_pattern::wire_add,
    ),
    kind(
        ucs::KIND_UCS,
        "Add a coordinate system.",
        &ucs::ARGS,
        ucs::wire_add,
    ),
];
