// SPDX-License-Identifier: GPL-2.0-only
//! Non-p Scale and Rotational Scale (#4405). Each of them changes an object in its place and
//! follows its source. The copies of a Rotational Scale with divisions are features of their own.
pub(crate) mod handle;
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::features::{arg_edit::edit_with_args, spec::prelude::*};
pub(crate) use panel::is_shown;
pub(crate) use wire_add::{
    AXIS_SCALE_ARGS, ROTATIONAL_SCALE_ARGS, add_axis_scale, add_rotational_scale,
};

/// The contract has no name for these two kinds.
pub(crate) const KIND_AXIS_SCALE: &str = "scaleNonProportional";
pub(crate) const KIND_ROTATIONAL_SCALE: &str = "rotationalScale";
pub(crate) const ROTATIONAL_COMMAND: &str = "Surface.RotationalScale";

/// The arguments.
const SOURCE: &str = "source";
/// Three numbers in cm.
const PIVOT: &str = "pivot";
/// The place of the turn, when it is not the pivot.
const ROTATE_PIVOT: &str = "rotatePivot";
/// The reference of the plane that gives the axes of the scale, such as `plane/4`.
const AXIS_PLANE: &str = "axisPlane";
/// Three expressions, for X, Y and Z.
const SCALES: &str = "scale";
const FACTOR: &str = "factor";
const ANGLE: &str = "angle";
const PLANE: &str = "plane";
/// A copy has the part `step` of `divisions` of the whole change.
const STEP: &str = "step";
const DIVISIONS: &str = "divisions";

/// Panel text and API name. The first one is the default.
const PLANES: [(&str, &str); 3] = [("XY", "xy"), ("XZ", "xz"), ("YZ", "yz")];
/// The axis that is square to each plane.
const NORMAL_AXES: [usize; 3] = [2, 1, 0];

pub(crate) const AXIS_SCALE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.ScaleNonProportional",
    label: "Non-p Scale",
    tab: "Surface",
    category: "Modify",
    alias: "NPS",
    primary_word: "SCALENONP",
    aliases: &[],
    syntax: "SCALENONP (object)",
    prompt: "Enter SCALES (x, y, z) (ABS)",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: panel::AXIS_SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show_axis,
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: panel::axis_request,
});

pub(crate) const ROTATIONAL_SCALE_SPEC: PartSliceSpec =
    surfacing_slice_spec(SurfacingSliceConfig {
        command_id: ROTATIONAL_COMMAND,
        label: "Rotational Scale",
        tab: "Surface",
        category: "Modify",
        alias: "RSC",
        primary_word: "ROTATIONALSCALE",
        aliases: &[],
        syntax: "ROTATIONALSCALE (object)",
        prompt: "Position the initial pivot location for rotational scale",
        options: &[],
        button_style: SMALL_ICON_BUTTON,
        min_picks: 1,
        sections: panel::ROTATIONAL_SECTIONS,
        primary_quantity_id: None,
        require_positive_primary: false,
        hydrate_edit: panel::show_rotational,
        scalars: |_, _| Vec::new(),
        apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
        panel_request: panel::rotational_request,
    });

#[cfg(test)]
mod tests;
