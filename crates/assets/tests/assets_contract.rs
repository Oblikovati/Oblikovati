// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 contract test suite for `oblikovati-assets` (parallel execution via `autotests = true`).
#![allow(unused_crate_dependencies)]

#[allow(dead_code)]
#[path = "assets_contract/assets/support.rs"]
mod assets_support;

#[path = "assets_contract/asset_assignment_edits.rs"]
mod asset_assignment_edits;
#[path = "assets_contract/assets.rs"]
mod assets;
#[path = "assets_contract/color_schemes.rs"]
mod color_schemes;
#[path = "assets_contract/document_assets.rs"]
mod document_assets;
#[path = "assets_contract/editor_metadata_contract.rs"]
mod editor_metadata_contract;
#[path = "assets_contract/project_assets.rs"]
mod project_assets;
#[path = "assets_contract/slice_codec_wire_contract.rs"]
mod slice_codec_wire_contract;
#[path = "assets_contract/surface_editor.rs"]
mod surface_editor;
