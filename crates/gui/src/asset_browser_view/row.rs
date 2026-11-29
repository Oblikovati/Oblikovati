// SPDX-License-Identifier: GPL-2.0-only
//! Row rendering and library context menu for the Part asset browser.
use super::{AssetRows, THUMBNAIL_SIZES};
use crate::GuiAssetChoice;
use imgui::{SelectableFlags, Ui};

pub(super) fn draw_asset_row(
    ui: &Ui,
    presentation: usize,
    thumbnail: usize,
    asset: &GuiAssetChoice,
    selection: &mut AssetRows<'_>,
) {
    let _id = ui.push_id(&asset.id);
    if presentation == 1
        && let Some([r, g, b]) = asset.swatch
    {
        let size = THUMBNAIL_SIZES[thumbnail].min(ui.content_region_avail()[0].max(16.));
        if ui
            .color_button_config(
                "##swatch",
                [r as f32 / 255., g as f32 / 255., b as f32 / 255., 1.],
            )
            .size([size, size])
            .build()
        {
            *selection.selected = Some(asset.id.clone());
        }
    }
    let is_selected = selection.selected.as_deref() == Some(&asset.id);
    let show_edit = selection.allow_document_edit
        && is_selected
        && asset
            .material_data
            .as_ref()
            .is_some_and(|m| m.document_owned);
    let clicked = if show_edit {
        let edit_w = ui.calc_text_size("Edit")[0] + 12.;
        let width = (ui.content_region_avail()[0] - edit_w - 6.).max(24.);
        crate::widget_abi::selectable_sized(
            ui,
            &asset.name,
            true,
            SelectableFlags::empty(),
            [width, 0.],
        )
    } else {
        ui.selectable_config(&asset.name)
            .selected(is_selected)
            .build()
    };
    if clicked {
        *selection.selected = Some(asset.id.clone());
    }
    selection.library_context_menu(ui, asset);
    if show_edit {
        ui.same_line_with_spacing(0., 6.);
        if ui.small_button("Edit") {
            selection.edit_requested = Some(asset.id.clone());
        }
    }
}
