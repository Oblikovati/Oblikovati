// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly Cucumber step modules covering all 32 `features/assembly/*` suites (#4302).

pub(crate) mod helpers;

mod assembly_bill_of_materials;
mod assembly_browser_tree;
mod assembly_component_copy;
mod assembly_component_mirror;
mod assembly_component_pattern;
mod assembly_component_placement;
mod assembly_constraint_dialog;
mod assembly_constraint_set;
mod assembly_document_basics;
mod assembly_document_creation;
mod assembly_document_loading;
mod assembly_document_saving;
mod assembly_finish;
mod assembly_free_move;
mod assembly_in_place_component;
mod assembly_joint_dialog;
mod assembly_root_context_menu;
mod assembly_simplify;
mod common_occurrence_context_menu;
mod common_relationship_conflict;
mod common_relationship_drive;
mod common_relationship_edit;
mod common_relationship_other_half;
mod common_relationship_placement;
mod common_relationship_suppression;
mod common_relationship_visibility;
mod component_copy_view;
mod component_copy_window;
mod external_window_focus;
mod geometry_refs;
mod occurrence_browser_tree;
mod occurrence_enabled;
mod occurrence_grounding;
mod occurrence_selection;
mod occurrence_suppression;
mod occurrence_visibility;
pub(crate) mod shared_dialog;
