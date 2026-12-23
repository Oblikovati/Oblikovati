// SPDX-License-Identifier: GPL-2.0-only
//! The model states and the design views of the active part for the Model Browser (#4308).

use oblikovati_api::wire::{ModelStateInfo, ModelStatesResult, PartDesignViewInfo};
use oblikovati_gui::declarative::view_models::part_views::{
    GuiModelStateMember, GuiModelStateMembers, GuiPartDesignView, GuiPartDesignViews,
};
use std::collections::BTreeMap;

/// `suppression` holds the features that each state turns on or off, by the state.
pub(super) fn model_states(
    reply: ModelStatesResult,
    suppression: &BTreeMap<u64, BTreeMap<u64, bool>>,
) -> Option<GuiModelStateMembers> {
    let rows = reply.model_states.unwrap_or_default();
    let active_id = rows.iter().find(|row| row.active)?.id;
    let changes = suppression.iter();
    Some(GuiModelStateMembers {
        active_id,
        members: rows.into_iter().map(model_state).collect(),
        suppression_overrides: changes
            .flat_map(|(state, values)| values.iter().map(|(id, off)| ((*state, *id), *off)))
            .collect(),
        ..Default::default()
    })
}

fn model_state(info: ModelStateInfo) -> GuiModelStateMember {
    GuiModelStateMember {
        id: info.id,
        name: info.name,
        primary: info.primary,
    }
}

pub(super) fn design_views(rows: Vec<PartDesignViewInfo>) -> GuiPartDesignViews {
    GuiPartDesignViews {
        views: rows.into_iter().map(design_view).collect(),
    }
}

fn design_view(info: PartDesignViewInfo) -> GuiPartDesignView {
    GuiPartDesignView {
        id: info.id,
        name: info.name,
        built_in: info.built_in,
        active: info.active,
        locked: info.locked,
        published: info.published,
        autosave_camera: info.autosave_camera,
        annotation_scale: info.annotation_scale,
        standard_orientation: info.standard_orientation,
        camera: info.camera.map(|camera| *camera),
    }
}
