// SPDX-License-Identifier: GPL-2.0-only

//! Application-owned document rules, independent of storage and geometry engines.

pub mod application_options;
pub mod application_recent;
pub use oblikovati_assembly::legacy::{
    assembly, assembly_bom, assembly_constraint, assembly_copy, assembly_in_place, assembly_joint,
    assembly_mirror, assembly_pattern,
};
pub mod assets;
pub mod attachment;
pub mod attribute;
pub mod cmdline;
pub mod dependency;
pub mod drawing;
pub mod expression;
pub mod feature;
pub mod fits;
pub mod history;
pub mod identity;
pub mod ipart_factory;
mod metadata_value;
pub mod orientation_preferences;
pub mod origin_visibility;
pub mod parameter;
pub mod property;
pub mod quantity;
pub mod resource;
pub mod units;
pub mod vec3;

pub mod interest;
pub mod keymap;
pub use oblikovati_command_core::viewport_keyboard_keys;
pub mod marking_menu;
pub mod model_state;
pub mod named_view;
pub mod part_design_view;
pub mod shape_generator;
pub mod surfacing;

pub mod document_sketch;
pub mod sketch;
pub use oblikovati_sketch::legacy::presentation as sketch_presentation;
pub mod spatial_sketch;

pub mod sketch_settings;

pub mod theme;

pub mod color_scheme;

pub mod application_prompts;
pub mod ui_scale;

#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[allow(dead_code)]
pub mod test_sketch_prism;
