// SPDX-License-Identifier: GPL-2.0-only
//! Metadata of the tools that format, measure, and check a sketch, and of the sketch frame (#4395).

use super::tool_meta::ToolMeta;
use oblikovati_api::wire::*;

pub(crate) const INSPECT_TOOL_META: [ToolMeta; 4] = [
    ToolMeta {
        command_id: "Sketch.Format",
        label: "Geometry Format",
        category: "Format",
        primary_word: "SKETCHFORMAT",
        aliases: &["GEOMETRYFORMAT"],
        syntax: "SKETCHFORMAT (select geometry) <line weight>",
        prompt: "Select sketch geometry, then give a line type, a line weight, or a color",
        options: &["Done", "Undo"],
        default_chord: None,
        wire_method: METHOD_SKETCH_SET_ENTITY_FORMAT,
        wire_desc: "Set the format of one sketch entity",
        supports_dim_input: false,
    },
    ToolMeta {
        command_id: "Sketch.RegionProperties",
        label: "Region Properties",
        category: "Inspect",
        primary_word: "REGIONPROPERTIES",
        aliases: &["SKETCHREGION"],
        syntax: "REGIONPROPERTIES <profile>",
        prompt: "Give the number of a closed profile, then press Enter",
        options: &["Done"],
        default_chord: None,
        wire_method: METHOD_SKETCH_REGION_PROPERTIES,
        wire_desc: "Measure one closed profile of a sketch",
        supports_dim_input: false,
    },
    ToolMeta {
        command_id: "Sketch.Doctor",
        label: "Sketch Doctor",
        category: "Inspect",
        primary_word: "SKETCHDOCTOR",
        aliases: &["SKETCHDIAGNOSTICS"],
        syntax: "SKETCHDOCTOR",
        prompt: "Select a check, then press Enter",
        options: &["Done"],
        default_chord: None,
        wire_method: METHOD_SKETCH_ENTITIES,
        wire_desc: "Read the sketch geometry that the check examines",
        supports_dim_input: false,
    },
    ToolMeta {
        command_id: "Sketch.EditCoordinateSystem",
        label: "Edit Coordinate System",
        category: "Constrain",
        primary_word: "SKETCHFRAME",
        aliases: &["EDITCOORDINATESYSTEM"],
        syntax: "SKETCHFRAME <sketch>",
        prompt: "Give the sketch and its new origin or axis, then press Enter",
        options: &["Done"],
        default_chord: None,
        wire_method: METHOD_SKETCH_SET_COORDINATE_FRAME,
        wire_desc: "Change the coordinate frame of a finished sketch",
        supports_dim_input: false,
    },
];
