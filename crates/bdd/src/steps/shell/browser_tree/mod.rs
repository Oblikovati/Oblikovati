// SPDX-License-Identifier: GPL-2.0-only
//! The tree of the model browser: the user folds, searches, and chooses its rows with real input.

pub(crate) mod docking;
mod drawing_tree;
mod feature_rows;
mod find_rows;
pub(in crate::steps::shell) mod layout;
mod menus;
mod native_part;
mod origin_steps;
pub(in crate::steps::shell) mod panels;
mod preferences;
mod regions;
mod rows;
mod search;
pub(crate) mod tree;
mod view_colors;

pub(in crate::steps) use drawing_tree::{expect_sheet, has_blank_drawing};
pub(in crate::steps) use layout::view_place;
