// SPDX-License-Identifier: GPL-2.0-only
//! Static command, alias, shortcut, and wire metadata table for all 11 sketch constraints.

use super::SketchConstraintKind;
use oblikovati_api::wire::{METHOD_SKETCH_ADD_CONSTRAINT, METHOD_SKETCH_ADD_DIMENSION};

/// Declarative metadata for one [`SketchConstraintKind`] vertical slice.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ConstraintMeta {
    pub command_id: &'static str,
    pub label: &'static str,
    pub primary_word: &'static str,
    pub aliases: &'static [&'static str],
    pub default_chord: Option<&'static str>,
    pub wire_method: &'static str,
}

const CONSTRAINT_META: [ConstraintMeta; 11] = [
    ConstraintMeta {
        command_id: "Sketch.Constrain.Coincident",
        label: "Coincident Constraint",
        primary_word: "COINCIDENT",
        aliases: &["COINC"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
    },
    ConstraintMeta {
        command_id: "Sketch.Constrain.Collinear",
        label: "Collinear Constraint",
        primary_word: "COLLINEAR",
        aliases: &["COLLIN"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
    },
    ConstraintMeta {
        command_id: "Sketch.Constrain.Concentric",
        label: "Concentric Constraint",
        primary_word: "CONCENTRIC",
        aliases: &["CONC"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
    },
    ConstraintMeta {
        command_id: "Sketch.Constrain.Equal",
        label: "Equal Constraint",
        primary_word: "EQUAL",
        aliases: &["EQ"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
    },
    ConstraintMeta {
        command_id: "Sketch.Constrain.Fix",
        label: "Fix Constraint",
        primary_word: "FIX",
        aliases: &["GROUND"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
    },
    ConstraintMeta {
        command_id: "Sketch.Constrain.Horizontal",
        label: "Horizontal Constraint",
        primary_word: "HORIZONTAL",
        aliases: &["HORIZ"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
    },
    ConstraintMeta {
        command_id: "Sketch.Constrain.Vertical",
        label: "Vertical Constraint",
        primary_word: "VERTICAL",
        aliases: &["VERT"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
    },
    ConstraintMeta {
        command_id: "Sketch.Constrain.Parallel",
        label: "Parallel Constraint",
        primary_word: "PARALLEL",
        aliases: &["PAR"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
    },
    ConstraintMeta {
        command_id: "Sketch.Constrain.Perpendicular",
        label: "Perpendicular Constraint",
        primary_word: "PERPENDICULAR",
        aliases: &["PERP"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
    },
    ConstraintMeta {
        command_id: "Sketch.Constrain.Tangent",
        label: "Tangent Constraint",
        primary_word: "TANGENT",
        aliases: &["TAN"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
    },
    ConstraintMeta {
        command_id: "Sketch.Dimension",
        label: "General Dimension",
        primary_word: "DIMENSION",
        aliases: &["DIM", "D"],
        default_chord: Some("Shift+D"),
        wire_method: METHOD_SKETCH_ADD_DIMENSION,
    },
];

pub(crate) fn constraint_meta(kind: SketchConstraintKind) -> &'static ConstraintMeta {
    &CONSTRAINT_META[kind as usize]
}
