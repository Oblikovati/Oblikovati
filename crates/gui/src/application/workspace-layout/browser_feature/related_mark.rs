// SPDX-License-Identifier: GPL-2.0-only
//! The mark of the features that a selected feature reads, and of the ones that read it (#4405).
use crate::{GuiBrowserFeature, GuiModelBrowser};
use imgui::Ui;
use oblikovati_foundation::DatumFeatureId as FeatureId;

const INPUT: &str = "Input";
const DEPENDENT: &str = "Dependent";
const OPACITY: f32 = 0.3;
/// The width of the bar at the side of the row.
const BAR: f32 = 3.;

fn relation_of(browser: &GuiModelBrowser, feature: FeatureId) -> Option<&'static str> {
    let related = &browser.related_features;
    if related.inputs.contains(&feature) {
        return Some(INPUT);
    }
    related.dependents.contains(&feature).then_some(DEPENDENT)
}

/// Color the last row. An input has its bar on the left and a dependent on the right, thus the
/// two do not depend on a color.
pub(super) fn draw(ui: &Ui, browser: &GuiModelBrowser, feature: &GuiBrowserFeature) {
    let Some(relation) = relation_of(browser, feature.id) else {
        return;
    };
    let ([left, top], [right, bottom]) = (ui.item_rect_min(), ui.item_rect_max());
    let [r, g, b, _] = ui.style_color(imgui::StyleColor::HeaderActive);
    let list = ui.get_window_draw_list();
    let fill = |from: f32, to: f32, opacity: f32| {
        let row = list.add_rect([from, top], [to, bottom], [r, g, b, opacity]);
        row.filled(true).build();
    };
    fill(left, right, OPACITY);
    match relation {
        INPUT => fill(left, left + BAR, 1.),
        _ => fill(right - BAR, right, 1.),
    }
    let name = format!("{relation} ({})", feature.name);
    let bounds = [left, top, right, bottom];
    crate::declarative::accessible_values::record_annotation(&name, relation, bounds, None);
}

#[cfg(test)]
#[path = "related_mark_tests.rs"]
mod tests;
