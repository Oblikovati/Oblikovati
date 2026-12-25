// SPDX-License-Identifier: GPL-2.0-only
//! The extrusion of a sketch of the assembly through its components (#4302, #4428).

use crate::{
    document::AssemblyDocument,
    document_ops::StoredAssemblyFeatureOp,
    slices::{
        AssemblyCommandSlice,
        wire::decode_json,
        wire_features::{
            make_scalar, push_active_feature, require_positive, sketch_of, validate_sketch_op,
        },
    },
};
use oblikovati_api::wire::{AddAssemblyExtrudeArgs, METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE};
use oblikovati_foundation::DomainError;

pub(super) fn handle_add_extrude(
    doc: &mut AssemblyDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args = decode_json(METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE, json)?;
    add_extrude(doc, &args, false)
}

impl AssemblyCommandSlice {
    /// Add an extrusion of a sketch of the assembly. The API has no direction, thus a caller in
    /// the application tells here if it goes against the normal of the sketch (#4428). Returns
    /// the identity of the feature.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument};
    /// let mut doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let args = oblikovati_api::wire::AddAssemblyExtrudeArgs::default();
    /// assert!(AssemblyCommandSlice::add_extrude(&mut doc, &args, true).is_err());
    /// ```
    pub fn add_extrude(
        doc: &mut AssemblyDocument,
        args: &AddAssemblyExtrudeArgs,
        reversed: bool,
    ) -> Result<u64, DomainError> {
        add_extrude(doc, args, reversed)?;
        let added = doc.wire_state().features.last().map(|feature| feature.id);
        Ok(added.unwrap_or_default())
    }
}

fn add_extrude(
    doc: &mut AssemblyDocument,
    args: &AddAssemblyExtrudeArgs,
    reversed: bool,
) -> Result<String, DomainError> {
    const METHOD: &str = METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE;
    let operation = validate_sketch_op(
        METHOD,
        &args.operation,
        args.sketch_index,
        args.profile_index,
    )?;
    require_positive(METHOD, "distance", args.distance)?;
    let scalars = vec![make_scalar(0, "Distance", "cm", args.distance)];
    let op = StoredAssemblyFeatureOp::Extrude {
        operation,
        sketch: sketch_of(doc, METHOD, args.sketch_index)?,
        profile_index: args.profile_index,
        distance: args.distance,
        reversed,
    };
    push_active_feature(doc, ("extrude", "Extrusion"), scalars, op)
}
