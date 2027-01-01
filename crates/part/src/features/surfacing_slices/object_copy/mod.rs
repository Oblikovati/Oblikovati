// SPDX-License-Identifier: GPL-2.0-only
//! Duplicate Object, Duplicate Mirror, and the copies of the clipboard (#4405). Each copy is a
//! feature of its own: it stays when its source goes away. An instance follows its source.
mod clipboard;
mod names;
mod panel;
mod source;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::features::{arg_edit::edit_with_args, spec::prelude::*};
pub(crate) use panel::is_shown;
pub(super) use source::ObjectSource;
pub(crate) use wire_add::{
    OBJECT_COPY_ARGS, OBJECT_MIRROR_ARGS, add_object_copy, add_object_mirror,
};
pub(super) use wire_add::{scale_factor, three};

/// The contract has no name for these two kinds.
pub(crate) const KIND_OBJECT_COPY: &str = "duplicateObject";
pub(crate) const KIND_OBJECT_MIRROR: &str = "duplicateMirror";

/// The arguments.
const SOURCE: &str = "source";
const STORED: &str = "stored";
const TIMES: &str = "times";
const TRANSLATION: &str = "translation";
const ROTATION: &str = "rotation";
const SCALE: &str = "scale";
const GEOMETRY: &str = "geometry";
const MIRROR_PLANE: &str = "mirrorPlane";
const NORMALS: &str = "normals";

/// Panel text and API name. The first one is the default.
const GEOMETRIES: [(&str, &str); 2] = [("Copy", "copy"), ("Instance", "instance")];
const PLANES: [(&str, &str); 3] = [("XZ", "xz"), ("YZ", "yz"), ("XY", "xy")];
const PLANE_NORMALS: [[f64; 3]; 3] = [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];

pub(crate) const OBJECT_COPY_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Edit.DuplicateObject",
    label: "Duplicate Object",
    tab: "Surface",
    category: "Modify",
    alias: "DUPO",
    primary_word: "DUPLICATEOBJECT",
    aliases: &[],
    syntax: "DUPLICATEOBJECT (object)...",
    prompt: "Select surfaces or curves to duplicate",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: panel::COPY_SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show_copy,
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: panel::copy_request,
});

pub(crate) const OBJECT_MIRROR_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Edit.DuplicateMirror",
    label: "Duplicate Mirror",
    tab: "Surface",
    category: "Modify",
    alias: "DUPM",
    primary_word: "DUPLICATEMIRROR",
    aliases: &[],
    syntax: "DUPLICATEMIRROR (object)...",
    prompt: "Select surfaces or curves to mirror",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: panel::MIRROR_SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show_mirror,
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: panel::mirror_request,
});

#[cfg(test)]
mod tests;
