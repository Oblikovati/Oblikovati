// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Cucumber steps migrated from `crates/bdd-legacy/tests/drawing/` (#4301).

pub mod driver;
pub mod driver_ann;
pub mod driver_dims;
pub mod driver_views;

mod auxiliary_view;
mod base_view;
mod base_view_edit;
mod baseline_dim;
mod baseline_dim_set;
mod break_out;
mod break_view;
mod common;
mod crop_view;
mod detail_view;
mod detail_view_edit;
mod general_dim;
mod general_dim_menu;
mod general_dim_style;
mod general_dim_tol;
mod general_table;
mod general_table_csv;
mod general_table_csv_ext;
mod general_table_format;
mod general_table_layout;
mod leader_text;
mod ordinate_dim;
mod ordinate_dim_set;
mod overlay_view;
mod projected_view;
mod projected_view_ext;
mod section_view;
mod section_view_edit;
mod sheets;
mod sheets_edit;
mod slice_view;
mod text_note;
mod text_note_props;
mod view_shared;
