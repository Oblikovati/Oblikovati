// SPDX-License-Identifier: GPL-2.0-only
//! Wire methods that leave the sketches of the document unchanged.

use oblikovati_api::wire::*;

/// A host runs these methods without a transaction: a read must not add an undo step, and it must
/// not delete the redo steps (#4308). `sketch.edit` and `sketch.exitEdit` change only the session.
pub const DOCUMENT_QUERY_METHODS: &[&str] = &[
    METHOD_DOCUMENT_GET_SKETCH_SETTINGS,
    METHOD_EXPORT_DXF,
    METHOD_SKETCH_BLOCK_DEFINITION_LIST,
    METHOD_SKETCH_CONSTRAINTS,
    METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY,
    METHOD_SKETCH_DEPENDENTS,
    METHOD_SKETCH_EDIT,
    METHOD_SKETCH_EXIT_EDIT,
    METHOD_SKETCH_GET,
    METHOD_SKETCH_GET_CUSTOM_LINE_TYPE,
    METHOD_SKETCH_GET_ENTITY_FORMAT,
    METHOD_SKETCH_GET_FORMAT_MODES,
    METHOD_SKETCH_GET_INFERENCE_OPTIONS,
    METHOD_SKETCH_GET_INFERENCE_SCOPE,
    METHOD_SKETCH_GET_TEXT,
    METHOD_SKETCH_LIST,
    METHOD_SKETCH_LIST_BLOCK_INSTANCES,
    METHOD_SKETCH_REFERENCE_KEY,
    METHOD_SKETCH_RESOLVE_REFERENCE,
];
