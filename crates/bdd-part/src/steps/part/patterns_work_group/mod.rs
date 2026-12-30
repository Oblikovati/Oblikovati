// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part Cucumber steps for patterns, work features, iPart/iFeature, and feature properties (#4305).

pub(in crate::steps::part) mod ops;

mod circular_pattern;
mod circular_pattern_2;
mod content_center_and_factory;
mod create_ipart;
mod create_ipart_2;
mod datum_check;
mod extract_ifeature;
pub(in crate::steps::part) mod feature_properties_core;
mod feature_properties_core_2;
mod feature_properties_lifecycle;
mod feature_properties_lifecycle_2;
mod feature_properties_shell;
mod feature_properties_shell_2;
mod ifeature_boss_round;
mod imate;
mod insert_ifeature;
mod ipart_table;
mod mirror;
mod mirror_2;
mod mirror_extended;
mod mirror_fixtures;
mod mirror_priority;
pub(in crate::steps::part) mod pattern_extended;
mod pattern_panel;
mod rectangular_pattern;
mod rectangular_pattern_extents;
mod sketch_driven_pattern;
mod sketch_driven_pattern_2;
mod ucs;
mod work_axis;
mod work_menu;
mod work_plane;
pub(in crate::steps::part) mod work_plane_2;
mod work_point;
