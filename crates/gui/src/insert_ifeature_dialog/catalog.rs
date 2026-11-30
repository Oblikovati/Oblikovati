// SPDX-License-Identifier: GPL-2.0-only
//! Built-in catalog iFeature definitions opened directly from command search (#3918).
use super::modals::LoadedIFeature;
use super::types::{GuiInsertIFeaturePositionRow, GuiInsertIFeatureSizeRow};
use crate::GuiCommandState;
use std::path::{Path, PathBuf};

pub(super) fn resolve_initial_catalog_dir(
    state: &GuiCommandState,
    document: u64,
) -> Option<PathBuf> {
    if let Ok(env_dir) = std::env::var("OBK_IFEATURE_DIR") {
        let path = PathBuf::from(env_dir);
        if path.is_dir() {
            return Some(path);
        }
    }
    state
        .document_storage
        .get(&document)
        .and_then(|storage| storage.path.as_deref())
        .and_then(|path| Path::new(path).parent())
        .map(Path::to_path_buf)
}

/// Load a built-in catalog iFeature entry by name (e.g. `Boss_round`).
pub(super) fn load_catalog_ifeature(name: &str) -> Option<LoadedIFeature> {
    if !name.eq_ignore_ascii_case("Boss_round") {
        return None;
    }
    Some(LoadedIFeature {
        path: "catalog:Boss_round".to_owned(),
        filename: "Boss_round".to_owned(),
        display_name: "Boss_round".to_owned(),
        kind_label: "Catalog iFeature".to_owned(),
        selected_features: vec![
            "Boss1".to_owned(),
            "Fillet1".to_owned(),
            "Fillet2".to_owned(),
        ],
        size_parameters: vec![
            GuiInsertIFeatureSizeRow {
                name: "Height".to_owned(),
                value: "0.500 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Height".to_owned(),
            },
            GuiInsertIFeatureSizeRow {
                name: "Diameter".to_owned(),
                value: "1.000 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Diameter".to_owned(),
            },
            GuiInsertIFeatureSizeRow {
                name: "Draft".to_owned(),
                value: "5.0 deg".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Draft".to_owned(),
            },
            GuiInsertIFeatureSizeRow {
                name: "Top_radius".to_owned(),
                value: "0.063 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Top_radius".to_owned(),
            },
            GuiInsertIFeatureSizeRow {
                name: "Bottom_radius".to_owned(),
                value: "0.125 in".to_owned(),
                limit: "None".to_owned(),
                prompt: "Enter Bottom_radius".to_owned(),
            },
        ],
        position_geometry: vec![GuiInsertIFeaturePositionRow {
            name: "Sketch Plane".to_owned(),
            prompt: "Pick Sketch Plane".to_owned(),
        }],
    })
}
