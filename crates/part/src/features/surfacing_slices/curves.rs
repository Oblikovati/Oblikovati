// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PartSliceSpec` definitions for 3D curve, CV sculpt, and deformation slices:
//! `CvCurve`, `EditPointCurve`, `BlendCurve`, `CvSculpt`, and `Deform`.

use super::{
    SurfacingSliceConfig,
    curve_panels::{
        BLEND_SECTIONS, CV_CURVE_SECTIONS, EDIT_POINT_SECTIONS, PARAMETRIZATION_OPTS,
        hydrate_blend, hydrate_curve,
    },
    edits_ext::{
        blend_curve_edit, blend_curve_scalars, curve_edit, curve_scalars, cv_sculpt_edit,
        cv_sculpt_scalars, deform_edit, deform_scalars,
    },
    shape_panels::{DEFORM_SECTIONS, MODE_OPTS, SCULPT_SECTIONS, hydrate_deform, hydrate_sculpt},
    surfacing_slice_spec,
};
use crate::features::spec::prelude::*;

pub(crate) const CV_CURVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.CvCurve",
    label: "CV Curve",
    tab: "Surface",
    category: "Curves",
    alias: "CVC",
    primary_word: "CVCURVE",
    aliases: &["NURBSCURVE"],
    syntax: "CVCURVE (points) [Chord|Centripetal|Uniform]",
    prompt: "Pick control vertices for 3D CV curve",
    options: PARAMETRIZATION_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 2,
    sections: CV_CURVE_SECTIONS,
    primary_quantity_id: Some("degree"),
    require_positive_primary: false,
    hydrate_edit: hydrate_curve,
    scalars: curve_scalars,
    apply_edit: curve_edit,
    panel_request: super::curve_panels::cv_request,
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
        syntax: "EDITPTCURVE (points) [Chord|Centripetal|Uniform]",
        prompt: "Pick edit points for interpolated 3D curve",
        options: PARAMETRIZATION_OPTS,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        sections: EDIT_POINT_SECTIONS,
        primary_quantity_id: Some("degree"),
        require_positive_primary: false,
        hydrate_edit: hydrate_curve,
        scalars: curve_scalars,
        apply_edit: curve_edit,
        panel_request: super::curve_panels::edit_point_request,
    });

pub(crate) const BLEND_CURVE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.BlendCurve",
    label: "Blend Curve",
    tab: "Surface",
    category: "Curves",
    alias: "BLDC",
    primary_word: "BLENDCURVE",
    aliases: &["CRVBLEND"],
    syntax: "BLENDCURVE (curves) [G0|G1|G2|G3]",
    prompt: "Select two curves to create G0-G3 blend curve",
    options: &["G0", "G1", "G2", "G3"],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 2,
    sections: BLEND_SECTIONS,
    primary_quantity_id: Some("scaleA"),
    require_positive_primary: true,
    hydrate_edit: hydrate_blend,
    scalars: blend_curve_scalars,
    apply_edit: blend_curve_edit,
    panel_request: super::curve_panels::blend_request,
});

pub(crate) const CV_SCULPT_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.CvSculpt",
    label: "CV Sculpt",
    tab: "Surface",
    category: "Sculpt & Refine",
    alias: "CVS",
    primary_word: "CVSCULPT",
    aliases: &["SCULPTCV"],
    syntax: "CVSCULPT (surface) <deltaN>",
    prompt: "Select surface control vertices to sculpt",
    options: &[],
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: SCULPT_SECTIONS,
    primary_quantity_id: Some("deltaN"),
    require_positive_primary: false,
    hydrate_edit: hydrate_sculpt,
    scalars: cv_sculpt_scalars,
    apply_edit: cv_sculpt_edit,
    panel_request: super::shape_panels::sculpt_request,
});

pub(crate) const DEFORM_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.Deform",
    label: "Surface Deform",
    tab: "Surface",
    category: "Sculpt & Refine",
    alias: "DFRM",
    primary_word: "SURFDEFORM",
    aliases: &["DEFORM"],
    syntax: "SURFDEFORM (surface) <magnitude> [Bend|Twist|Taper|Stretch|Lattice]",
    prompt: "Select target body and deform mode",
    options: MODE_OPTS,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 1,
    sections: DEFORM_SECTIONS,
    primary_quantity_id: Some("magnitude"),
    require_positive_primary: false,
    hydrate_edit: hydrate_deform,
    scalars: deform_scalars,
    apply_edit: deform_edit,
    panel_request: super::shape_panels::deform_request,
});
