// SPDX-License-Identifier: GPL-2.0-only
//! A constraint or a joint as equations between two bodies.

use super::{
    equation::{Equation, Motion},
    primitive::{Form, Primitive},
    resolve::Anchor,
};
use std::f64::consts::{PI, TAU};

/// Which row of the document a relation comes from.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum RelationId {
    Constraint(u64),
    Joint(u64),
}

/// The equations of one relationship. With `mirrored` the side `a` is first reflected in the plane
/// of the third side.
#[derive(Clone, Debug)]
pub(crate) struct Relation {
    pub(crate) id: RelationId,
    pub(crate) a: Anchor,
    pub(crate) b: Anchor,
    pub(crate) third: Option<Anchor>,
    pub(crate) mirrored: bool,
    pub(crate) rows: Vec<Equation>,
}

impl Relation {
    pub(crate) fn new(id: RelationId, a: Anchor, b: Anchor, rows: Vec<Equation>) -> Self {
        Self {
            id,
            a,
            b,
            third: None,
            mirrored: false,
            rows,
        }
    }

    /// The occurrences that the relation touches; the assembly itself is not one.
    pub(crate) fn bodies(&self) -> impl Iterator<Item = u64> + '_ {
        let sides = [Some(&self.a), Some(&self.b), self.third.as_ref()];
        let bodies = sides.into_iter().flatten().map(|anchor| anchor.body);
        bodies.filter(|body| *body != 0)
    }

    pub(crate) fn touches(&self, body: u64) -> bool {
        self.bodies().any(|other| other == body)
    }

    /// True when the relation reads motions, thus its components must move in the same solve.
    pub(crate) fn is_coupled(&self) -> bool {
        let is_motion = |row: &Equation| matches!(row, Equation::Coupled { .. });
        self.rows.iter().any(is_motion)
    }

    /// The same relation with the sides exchanged; the equations measure from the side `a`.
    fn swapped(mut self) -> Self {
        std::mem::swap(&mut self.a, &mut self.b);
        self
    }
}

/// How the normals of two mated planes point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum MateSense {
    Opposed,
    Aligned,
    Undirected,
}

/// Coincident points, axes, or planes at an offset.
pub(crate) fn mate(mut base: Relation, offset: f64, sense: MateSense) -> Result<Relation, String> {
    if base.b.primitive.is_plane() && !base.a.primitive.is_plane() {
        base = base.swapped();
    }
    let (a, b) = (base.a.primitive, base.b.primitive);
    base.rows = match (a.is_plane(), b.is_plane()) {
        (true, true) => vec![facing(sense), Equation::Gap { value: offset }],
        (true, false) if b.has_axis() => vec![Equation::Square, Equation::Gap { value: offset }],
        (true, false) => vec![Equation::Gap { value: offset }],
        _ => return mate_of_lines(base, offset),
    };
    Ok(base)
}

const fn facing(sense: MateSense) -> Equation {
    match sense {
        MateSense::Opposed => Equation::SameDirection { sense: -1.0 },
        MateSense::Aligned => Equation::SameDirection { sense: 1.0 },
        MateSense::Undirected => Equation::Parallel,
    }
}

/// Mate two entities that are axes or points. An offset between them is a distance, thus it has no
/// sign.
fn mate_of_lines(mut base: Relation, offset: f64) -> Result<Relation, String> {
    if offset < 0.0 {
        return Err(format!(
            "offset {offset} between {} and {}: expected zero or a positive distance",
            base.a.primitive.word(),
            base.b.primitive.word()
        ));
    }
    if base.b.primitive.has_axis() && !base.a.primitive.has_axis() {
        base = base.swapped();
    }
    let both = base.b.primitive.has_axis();
    base.rows = match base.a.primitive.has_axis() {
        true if both => vec![Equation::Parallel, beside_axis(offset)],
        true => vec![beside_axis(offset)],
        false => vec![apart(offset)],
    };
    Ok(base)
}

/// At a distance of zero the length has no derivative, thus the three components are the rows.
fn beside_axis(distance: f64) -> Equation {
    if distance == 0.0 {
        Equation::OnAxis
    } else {
        Equation::FromAxis { distance }
    }
}

fn apart(distance: f64) -> Equation {
    if distance == 0.0 {
        Equation::Seated { gap: 0.0 }
    } else {
        Equation::Apart { distance }
    }
}

/// Two planes that look the same way at an offset.
pub(crate) fn flush(mut base: Relation, offset: f64) -> Result<Relation, String> {
    let (a, b) = (base.a.primitive, base.b.primitive);
    if !(a.is_plane() && b.is_plane()) {
        return Err(wrong_pair("flush", "two planes", &a, &b));
    }
    base.rows = vec![facing(MateSense::Aligned), Equation::Gap { value: offset }];
    Ok(base)
}

/// Two circular edges on one axis, with their planes at an offset. An origin axis has a point too,
/// thus it stands for a circle about the origin. When `lock_rotation` is set, the relative turn
/// about the common axis is held fixed.
pub(crate) fn insert(
    mut base: Relation,
    offset: f64,
    aligned: bool,
    lock_rotation: bool,
) -> Result<Relation, String> {
    let (a, b) = (base.a.primitive, base.b.primitive);
    let ok = |s: &Primitive| matches!(s.form, Form::Circle | Form::OriginAxis);
    if !(ok(&a) && ok(&b)) {
        return Err(wrong_pair(
            "insert",
            "two circular edges or origin axes",
            &a,
            &b,
        ));
    }
    base.rows = insert_rows(offset, aligned, lock_rotation);
    Ok(base)
}

fn insert_rows(offset: f64, aligned: bool, lock_rotation: bool) -> Vec<Equation> {
    let sense = if aligned { 1.0 } else { -1.0 };
    let mut rows = vec![
        Equation::SameDirection { sense },
        Equation::Seated { gap: offset },
    ];
    if lock_rotation {
        rows.push(Equation::Roll { angle: 0.0 });
    }
    rows
}

fn wrong_pair(kind: &str, expected: &str, a: &Primitive, b: &Primitive) -> String {
    format!(
        "{kind} between {} and {}: expected {expected}",
        a.word(),
        b.word()
    )
}

/// The unsigned angle between two directions. At zero and at a half turn the angle has no
/// derivative, thus the directions themselves are the rows.
pub(crate) fn opening(mut base: Relation, angle: f64) -> Result<Relation, String> {
    require_directions(&base)?;
    let folded = angle.rem_euclid(TAU);
    let folded = folded.min(TAU - folded);
    base.rows = vec![if folded <= crate::tolerances::POSITION_ANGLE_TOL {
        Equation::SameDirection { sense: 1.0 }
    } else if PI - folded <= crate::tolerances::POSITION_ANGLE_TOL {
        Equation::SameDirection { sense: -1.0 }
    } else {
        Equation::Opening { angle: folded }
    }];
    Ok(base)
}

/// The signed angle from `a` to `b` about the direction of `about`.
pub(crate) fn swing(mut base: Relation, about: Anchor, angle: f64) -> Result<Relation, String> {
    require_directions(&base)?;
    if about.primitive.is_point() {
        let word = about.primitive.word();
        return Err(format!(
            "reference vector {word}: expected an axis or a plane"
        ));
    }
    base.third = Some(about);
    base.rows = vec![Equation::Swing { angle }];
    Ok(base)
}

fn require_directions(base: &Relation) -> Result<(), String> {
    let (a, b) = (base.a.primitive, base.b.primitive);
    if a.is_point() || b.is_point() {
        return Err(wrong_pair("angle", "two planes or axes", &a, &b));
    }
    Ok(())
}

/// A curved face that touches a plane or another curved face, or that stays `offset` away from it.
pub(crate) fn tangent(mut base: Relation, inside: bool, offset: f64) -> Result<Relation, String> {
    if needs_tangent_swap(&base) {
        base = base.swapped();
    }
    let (a, b) = (base.a.primitive, base.b.primitive);
    let distance = if inside {
        (a.radius - b.radius).abs() - offset
    } else {
        a.radius + b.radius + offset
    };
    if !a.is_plane() && distance < 0.0 {
        return Err(format!(
            "tangent offset {offset} cm: expected one that leaves the smaller face in the larger one"
        ));
    }
    let side = offset + if inside { -b.radius } else { b.radius };
    base.rows = tangent_rows([&a, &b], side, distance)?;
    Ok(base)
}

fn needs_tangent_swap(base: &Relation) -> bool {
    (base.a.primitive.form == Form::Sphere && base.b.primitive.form == Form::Cylinder)
        || base.b.primitive.is_plane()
}

/// `side` is the distance of the center from a plane, and `distance` the one of two curved faces.
fn tangent_rows(
    [a, b]: [&Primitive; 2],
    side: f64,
    distance: f64,
) -> Result<Vec<Equation>, String> {
    let gap = Equation::Gap { value: side };
    Ok(match (a.form, b.form) {
        (Form::Plane, Form::Cylinder) => vec![Equation::Square, gap],
        (Form::Plane, Form::Sphere) => vec![gap],
        (Form::Cylinder, Form::Cylinder) => vec![Equation::Parallel, beside_axis(distance)],
        (Form::Cylinder, Form::Sphere) => vec![beside_axis(distance)],
        (Form::Sphere, Form::Sphere) => vec![apart(distance)],
        _ => {
            let expected = "a cylindrical or spherical face and a plane or a second such face";
            return Err(wrong_pair("tangent", expected, a, b));
        }
    })
}

/// Contact between two faces: flat faces are mated, a curved face is tangent.
pub(crate) fn contact(base: Relation) -> Result<Relation, String> {
    if base.a.primitive.is_plane() && base.b.primitive.is_plane() {
        return mate(base, 0.0, MateSense::Opposed);
    }
    tangent(base, false, 0.0)
}

/// The mirror image of `a` in `plane` coincides with `b`.
pub(crate) fn symmetry(base: Relation, plane: Anchor) -> Result<Relation, String> {
    if !plane.primitive.is_plane() {
        let word = plane.primitive.word();
        return Err(format!("symmetry plane {word}: expected a plane"));
    }
    let (a, b) = (base.a.primitive, base.b.primitive);
    let alike = a.is_plane() == b.is_plane() && a.has_axis() == b.has_axis();
    if !alike {
        return Err(wrong_pair("symmetry", "two entities of one kind", &a, &b));
    }
    let mut mirrored = mate(base, 0.0, MateSense::Aligned)?;
    mirrored.third = Some(plane);
    mirrored.mirrored = true;
    Ok(mirrored)
}

/// The motion of `b` follows the motion of `a`, such as in a pair of gears.
pub(crate) fn coupled(
    mut base: Relation,
    motions: [Motion; 2],
    ratio: f64,
) -> Result<Relation, String> {
    let (a, b) = (base.a.primitive, base.b.primitive);
    if a.is_point() || b.is_point() {
        return Err(wrong_pair("motion", "two axes or planes", &a, &b));
    }
    base.rows = vec![Equation::Coupled {
        a: motions[0],
        b: motions[1],
        ratio,
    }];
    Ok(base)
}
