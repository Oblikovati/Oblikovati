// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PartSliceSpec` definitions for 3D curve, CV sculpt, and deformation slices:
//! `CvCurve`, `EditPointCurve`, `BlendCurve`, `CvSculpt`, and `Deform`.

use super::{
    SurfacingSliceConfig,
    edits_ext::{
        blend_curve_edit, blend_curve_scalars, curve_edit, curve_scalars, cv_sculpt_edit,
        cv_sculpt_scalars, deform_edit, deform_scalars, hydrate_single_scalar,
    },
    surfacing_slice_spec,
};
use crate::features::spec::prelude::*;

const PARAM_OPTS: &[&str] = &["Chord", "Centripetal", "Uniform"];
const BLEND_OPTS: &[&str] = &["G0", "G1", "G2", "G3"];
const FRAME_OPTS: &[&str] = &["UVN", "World"];
const DEFORM_MODES: &[&str] = &["Bend", "Twist", "Taper", "Stretch", "Lattice"];

const CV_CURVE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "cv_curve",
    title: "CV Curve",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "points",
            label: "Control Vertices",
            kind: SelectorKind::Vertex,
            min_count: 1,
            max_count: None,
        },
        FieldBlueprint::Quantity {
            id: "controlZ",
            label: "Control Z",
            dimension: Dimension::Length,
            default_expr: "0.0 cm",
        },
        FieldBlueprint::Choice {
            id: "parametrization",
            label: "Parametrization",
            options: PARAM_OPTS,
            default_selected: "Chord",
            radio: false,
        },
    ],
}];

const EP_CURVE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "edit_point_curve",
    title: "Edit Point Curve",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "points",
            label: "Edit Points",
            kind: SelectorKind::Vertex,
            min_count: 1,
            max_count: None,
        },
        FieldBlueprint::Quantity {
            id: "controlZ",
            label: "Control Z",
            dimension: Dimension::Length,
            default_expr: "0.0 cm",
        },
        FieldBlueprint::Choice {
            id: "parametrization",
            label: "Parametrization",
            options: PARAM_OPTS,
            default_selected: "Chord",
            radio: false,
        },
    ],
}];

const BLEND_CURVE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "blend_curve",
    title: "Blend Curve",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "curves",
            label: "Curves",
            kind: SelectorKind::Edge,
            min_count: 1,
            max_count: Some(2),
        },
        FieldBlueprint::Quantity {
            id: "scaleA",
            label: "Scale A",
            dimension: Dimension::Unitless,
            default_expr: "1.0",
        },
        FieldBlueprint::Choice {
            id: "continuityA",
            label: "Continuity A",
            options: BLEND_OPTS,
            default_selected: "G2",
            radio: false,
        },
    ],
}];

const CV_SCULPT_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "cv_sculpt",
    title: "CV Sculpt",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "surface",
            label: "Target Surface",
            kind: SelectorKind::Face,
            min_count: 1,
            max_count: Some(1),
        },
        FieldBlueprint::Quantity {
            id: "normalOffset",
            label: "Normal Offset",
            dimension: Dimension::Length,
            default_expr: "0.5 cm",
        },
        FieldBlueprint::Choice {
            id: "frame",
            label: "Coordinate Frame",
            options: FRAME_OPTS,
            default_selected: "UVN",
            radio: true,
        },
    ],
}];

const DEFORM_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "deform",
    title: "Surface Deform",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "body",
            label: "Target Body",
            kind: SelectorKind::Body,
            min_count: 1,
            max_count: Some(1),
        },
        FieldBlueprint::Quantity {
            id: "magnitude",
            label: "Magnitude",
            dimension: Dimension::Unitless,
            default_expr: "15.0",
        },
        FieldBlueprint::Choice {
            id: "mode",
            label: "Mode",
            options: DEFORM_MODES,
            default_selected: "Bend",
            radio: false,
        },
    ],
}];

fn hydrate_curve(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("points", "controlZ", "cm", curve_scalars(def, p))
}

fn hydrate_blend(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("curves", "scaleA", "", blend_curve_scalars(def, p))
}

fn hydrate_cv_sculpt(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("surface", "normalOffset", "cm", cv_sculpt_scalars(def, p))
}

fn hydrate_deform(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let p = doc.parameters();
    hydrate_single_scalar("body", "magnitude", "", deform_scalars(def, p))
}

pub(crate) const CV_CURVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.CvCurve",
    label: "CV Curve",
    tab: "Surface",
    category: "Curves",
    alias: "CVC",
    primary_word: "CVCURVE",
    aliases: &["NURBSCURVE"],
    syntax: "CVCURVE <points...> [Chord|Centripetal|Uniform]",
    prompt: "Pick control vertices for 3D CV curve",
    options: PARAM_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: CV_CURVE_SECTIONS,
    primary_quantity_id: Some("controlZ"),
    require_positive_primary: false,
    hydrate_edit: hydrate_curve,
    scalars: curve_scalars,
    apply_edit: curve_edit,
});

pub(crate) const EDIT_POINT_CURVE_SPEC: PartSliceSpec =
    surfacing_slice_spec(SurfacingSliceConfig {
        command_id: "Surface.EditPointCurve",
        label: "Edit Point Curve",
        tab: "Surface",
        category: "Curves",
        alias: "EPC",
        primary_word: "EDITPTCURVE",
        aliases: &["EPCURVE"],
        syntax: "EDITPTCURVE <points...> [Chord|Centripetal|Uniform]",
        prompt: "Pick edit points for interpolated 3D curve",
        options: PARAM_OPTS,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        sections: EP_CURVE_SECTIONS,
        primary_quantity_id: Some("controlZ"),
        require_positive_primary: false,
        hydrate_edit: hydrate_curve,
        scalars: curve_scalars,
        apply_edit: curve_edit,
    });

pub(crate) const BLEND_CURVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.BlendCurve",
    label: "Blend Curve",
    tab: "Surface",
    category: "Curves",
    alias: "BLDC",
    primary_word: "BLENDCURVE",
    aliases: &["CRVBLEND"],
    syntax: "BLENDCURVE <curveA> <curveB> [G0|G1|G2|G3]",
    prompt: "Select two curves to create G0-G3 blend curve",
    options: BLEND_OPTS,
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: BLEND_CURVE_SECTIONS,
    primary_quantity_id: Some("scaleA"),
    require_positive_primary: true,
    hydrate_edit: hydrate_blend,
    scalars: blend_curve_scalars,
    apply_edit: blend_curve_edit,
});

pub(crate) const CV_SCULPT_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.CvSculpt",
    label: "CV Sculpt",
    tab: "Surface",
    category: "Sculpt & Refine",
    alias: "CVS",
    primary_word: "CVSCULPT",
    aliases: &["SCULPTCV"],
    syntax: "CVSCULPT <surface> <delta> [UVN|World]",
    prompt: "Select surface control vertices to sculpt",
    options: FRAME_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: CV_SCULPT_SECTIONS,
    primary_quantity_id: Some("normalOffset"),
    require_positive_primary: false,
    hydrate_edit: hydrate_cv_sculpt,
    scalars: cv_sculpt_scalars,
    apply_edit: cv_sculpt_edit,
});

pub(crate) const DEFORM_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Deform",
    label: "Surface Deform",
    tab: "Surface",
    category: "Sculpt & Refine",
    alias: "DFRM",
    primary_word: "SURFDEFORM",
    aliases: &["DEFORM"],
    syntax: "SURFDEFORM <body> <magnitude> [Bend|Twist|Taper|Stretch|Lattice]",
    prompt: "Select target body and deform mode",
    options: DEFORM_MODES,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: DEFORM_SECTIONS,
    primary_quantity_id: Some("magnitude"),
    require_positive_primary: false,
    hydrate_edit: hydrate_deform,
    scalars: deform_scalars,
    apply_edit: deform_edit,
});
