// SPDX-License-Identifier: GPL-2.0-only
//! Which constraint two picked entities make when the user drops one on the other.

use super::{
    primitive::{Form, Primitive},
    resolve::resolve,
    state::pose_of,
    vector::dot,
};
use crate::{document::AssemblyDocument, document_ops::doc_err, eval::ComponentSnapshotRegistry};
use oblikovati_api::wire::ConstraintGeomRef;
use oblikovati_foundation::DomainError;

/// Infer the kind from the geometry. `prefer` selects one kind when the geometry permits it.
pub(crate) fn snapped_kind(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    sides: [&ConstraintGeomRef; 2],
    prefer: &str,
) -> Result<&'static str, DomainError> {
    let mut placed = Vec::with_capacity(2);
    for side in sides {
        let anchor = resolve(doc, components, side)?;
        placed.push(anchor.primitive.placed(&pose_of(doc, anchor.body)?));
    }
    let (a, b) = (placed[0], placed[1]);
    let permitted = permitted(&a, &b);
    let wanted = prefer.trim();
    let found = permitted
        .iter()
        .find(|kind| wanted.is_empty() || kind.eq_ignore_ascii_case(wanted));
    found.copied().ok_or_else(|| {
        let pair = format!("{} and {}", a.word(), b.word());
        let detail = format!("prefer {wanted:?} for {pair}: expected one of {permitted:?}");
        doc_err("snap", detail)
    })
}

/// The kinds that the geometry permits; the first is the one without a preference.
fn permitted(a: &Primitive, b: &Primitive) -> &'static [&'static str] {
    let is_curved = |side: &Primitive| matches!(side.form, Form::Cylinder | Form::Sphere);
    if a.is_plane() && b.is_plane() {
        return match dot(a.along, b.along) > 0.0 {
            true => &["flush", "mate"],
            false => &["mate", "flush"],
        };
    }
    if a.form == Form::Circle && b.form == Form::Circle {
        return &["insert", "mate"];
    }
    let is_curved_on_plane = a.is_plane() && is_curved(b) || is_curved(a) && b.is_plane();
    if is_curved_on_plane {
        return &["tangent", "mate"];
    }
    match is_curved(a) && is_curved(b) {
        true => &["mate", "tangent"],
        false => &["mate"],
    }
}
