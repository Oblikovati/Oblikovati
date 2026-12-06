// SPDX-License-Identifier: GPL-2.0-only
//! Static command, alias, shortcut, and wire metadata table for all 13 sketch constraints.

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
    pub min_entities: usize,
}

const CONSTRAINT_META: [ConstraintMeta; 13] = [
    ConstraintMeta {
        command_id: "Sketch.Coincident",
        label: "Coincident Constraint",
        primary_word: "GCCOINCIDENT",
        aliases: &["COINC"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 2,
    },
    ConstraintMeta {
        command_id: "Sketch.Collinear",
        label: "Collinear Constraint",
        primary_word: "GCCOLLINEAR",
        aliases: &["COLLIN"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 2,
    },
    ConstraintMeta {
        command_id: "Sketch.Concentric",
        label: "Concentric Constraint",
        primary_word: "GCCONCENTRIC",
        aliases: &["CONC"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 2,
    },
    ConstraintMeta {
        command_id: "Sketch.Equal",
        label: "Equal Constraint",
        primary_word: "GCEQUAL",
        aliases: &["EQ"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 2,
    },
    ConstraintMeta {
        command_id: "Sketch.Fix",
        label: "Fix Constraint",
        primary_word: "GCFIX",
        aliases: &["FIX", "GROUND"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 1,
    },
    ConstraintMeta {
        command_id: "Sketch.Horizontal",
        label: "Horizontal Constraint",
        primary_word: "GCHORIZONTAL",
        aliases: &["HORIZ"],
        default_chord: Some("Shift+-"),
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 2,
    },
    ConstraintMeta {
        command_id: "Sketch.Vertical",
        label: "Vertical Constraint",
        primary_word: "GCVERTICAL",
        aliases: &["VERT"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 2,
    },
    ConstraintMeta {
        command_id: "Sketch.Parallel",
        label: "Parallel Constraint",
        primary_word: "GCPARALLEL",
        aliases: &["PAR"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 2,
    },
    ConstraintMeta {
        command_id: "Sketch.Perpendicular",
        label: "Perpendicular Constraint",
        primary_word: "GCPERPENDICULAR",
        aliases: &["PERP"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 2,
    },
    ConstraintMeta {
        command_id: "Sketch.Tangent",
        label: "Tangent Constraint",
        primary_word: "GCTANGENT",
        aliases: &["TAN"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 2,
    },
    ConstraintMeta {
        command_id: "Sketch.Symmetric",
        label: "Symmetric Constraint",
        primary_word: "GCSYMMETRIC",
        aliases: &["SYM"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 3,
    },
    ConstraintMeta {
        command_id: "Sketch.Smooth",
        label: "Smooth Constraint",
        primary_word: "GCSMOOTH",
        aliases: &["SM"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ADD_CONSTRAINT,
        min_entities: 2,
    },
    ConstraintMeta {
        command_id: "Sketch.Dimension",
        label: "General Dimension",
        primary_word: "DIMENSION",
        aliases: &["DIM", "D"],
        default_chord: Some("Shift+D"),
        wire_method: METHOD_SKETCH_ADD_DIMENSION,
        min_entities: 2,
    },
];

pub(crate) fn constraint_meta(kind: SketchConstraintKind) -> &'static ConstraintMeta {
    &CONSTRAINT_META[kind as usize]
}
