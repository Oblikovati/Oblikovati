// SPDX-License-Identifier: GPL-2.0-only
#[allow(dead_code)]
#[path = "common/fake_atomic_files.rs"]
mod fake_atomic_files;
#[allow(dead_code)]
#[path = "support/project_paths.rs"]
mod project_paths;
#[allow(dead_code)]
#[path = "../../../test-utilities/rust/selected_sketch_prism.rs"]
mod selected_sketch_prism;

mod application_options;
mod assembly_occurrences;
mod atomic;
mod attachment_files;
mod attachments;
mod binary_attributes;
mod binary_properties;
mod builtin_parameter;
mod catalog;
mod derived_reservations;
mod document_assets;
mod document_units;
mod drawing_content;
mod export_objects;
mod feature_scalar_ownership;
mod file_access;
mod interests;
mod keymap_preferences;
mod legacy_appearance;
mod legacy_dimension_owner;
mod legacy_sketch_import;
mod load;
mod marking_menu_preferences;
mod metadata;
mod native_atomic;
mod orientation_preferences;
mod package;
mod package_attributes;
mod package_constraint_reservations;
mod package_dimension_names;
mod package_entity_order;
mod package_point_projections;
mod package_save;
mod package_sketch_settings;
mod package_sketches;
mod package_yaml_merge;
mod package_yaml_write_safety;
mod parameter_derived;
mod parameter_export;
mod parameter_groups;
mod parameter_identities;
mod parameter_measured;
mod parameter_property;
mod parameter_settings;
mod parameter_tolerance;
mod parameters;
mod part_preferences;
mod preference_external_change;
mod preference_yaml_safety;
mod project_asset_yaml_write_safety;
mod project_assets;
mod project_attachments;
mod project_file;
mod project_lookup;
mod property_exposure;
mod property_recipe;
mod property_sets;
mod resource_edit;
mod resource_import;
mod resource_read;
mod resources;
mod scalar_expression_context;
mod stream_file;
mod streams;
mod theme_file_preferences;
mod theme_files;
mod theme_lifecycle;
mod theme_preferences;
mod ui_scale;
mod unhealthy_parameters;
