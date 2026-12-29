// SPDX-License-Identifier: GPL-2.0-only
//! Measure panel widths for the current ribbon appearance.
use super::*;

impl RibbonPanelLayout {
    pub(super) fn use_appearance(
        &mut self,
        appearance: crate::ribbon_command_layout::RibbonAppearance,
    ) {
        if self.measured_appearance != Some(appearance) {
            self.widths.clear();
            self.pending_layout = true;
            self.measured_appearance = Some(appearance);
        }
    }
    pub(super) fn record_width(&mut self, tab: RibbonTab, panel: RibbonPanel, width: f32) {
        let old = self.widths.insert((tab, panel), width);
        self.pending_layout |= old != Some(width);
    }
    pub(super) fn use_available_width(&mut self, available: f32) {
        let previous = self.full_row_available.replace(available);
        if previous.is_some_and(|width| width != available) {
            self.widths
                .retain(|(_, panel), _| *panel != RibbonPanel::PartWorkFeatures);
        }
    }
    pub(super) fn expanded_count(
        &self,
        tab: RibbonTab,
        panels: &[RibbonPanel],
        collapsed: f32,
        collapsed_widths: &[f32],
        available: f32,
    ) -> usize {
        let widths = self.panel_widths(tab, panels);
        let required = panels.iter().position(|panel| panel.stays_expanded());
        let args = (&widths[..], collapsed, collapsed_widths);
        if required.is_some() {
            return crate::ribbon_fit::expanded_panel_count_reserving(
                &widths, 8., collapsed, available, required,
            );
        }
        expanded_count_unreserved(tab, panels, args, available)
    }
    /// Show also the panels behind the first button that fit in the free room.
    pub(super) fn fill_row(
        &self,
        (tab, panels): (RibbonTab, &[RibbonPanel]),
        shown: &mut [bool],
        buttons: &[f32],
        (available, scale): (f32, f32),
    ) {
        let full = self.panel_widths(tab, panels);
        let sizes: Vec<(f32, f32)> = full.into_iter().zip(buttons.iter().copied()).collect();
        let allowed = crate::ribbon_fit::FREE_ROOM * scale;
        crate::ribbon_fit::fill_free_room(shown, &sizes, 8., available, allowed);
    }
    fn panel_widths(&self, tab: RibbonTab, panels: &[RibbonPanel]) -> Vec<f32> {
        panels
            .iter()
            .map(|p| self.panel_width(tab, *p).unwrap_or(0.))
            .collect()
    }
    /// The width of the panel with its commands, as soon as one frame drew it.
    pub(super) fn panel_width(&self, tab: RibbonTab, panel: RibbonPanel) -> Option<f32> {
        self.widths.get(&(tab, panel)).copied()
    }
}

fn expanded_count_unreserved(
    tab: RibbonTab,
    panels: &[RibbonPanel],
    (widths, collapsed, collapsed_widths): (&[f32], f32, &[f32]),
    available: f32,
) -> usize {
    use crate::ribbon_fit::{expanded_panel_count, expanded_panel_count_with_collapsed};
    if tab == RibbonTab::Manage
        && let Some(insert) = panels.iter().position(|p| *p == RibbonPanel::ManageInsert)
    {
        let fit = |w: &[f32]| expanded_panel_count(w, 8., collapsed, available);
        return fit(widths).max(fit(&widths[..=insert]));
    }
    if tab == RibbonTab::Model {
        return expanded_panel_count_with_collapsed(widths, collapsed_widths, 8., available);
    }
    expanded_panel_count(widths, 8., collapsed, available)
}

/// Give each new panel its width before the row uses it. A panel without a width that is a small
/// button would stay a small button, also beside free space (#4429).
pub(super) fn measure_new_panels(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    panels: &[RibbonPanel],
    layout: &mut RibbonPanelLayout,
) {
    let is_new = |panel: &&RibbonPanel| layout.panel_width(tab, **panel).is_none();
    let new: Vec<RibbonPanel> = panels.iter().filter(is_new).copied().collect();
    if new.is_empty() {
        return;
    }
    let flags = imgui::WindowFlags::NO_INPUTS | imgui::WindowFlags::NO_SCROLLBAR;
    // One pixel clips all controls, and their layout stays the same as on the ribbon.
    let region =
        crate::widget_abi::child_region(context.ui, "##ribbon-measure", [1.; 2], 0., flags);
    if region.visible {
        measure_panel_list(context, tab, &new, layout);
    }
}

fn measure_panel_list(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    new: &[RibbonPanel],
    layout: &mut RibbonPanelLayout,
) {
    crate::accessibility::without_capture(|| {
        for &panel in new {
            let (width, _) = draw_expanded(context, (tab, panel), [0.; 2], layout, None);
            layout.widths.insert((tab, panel), width);
        }
    });
}

/// A group's panel opens under its button at its measured width; a whole tab spans the window.
pub(super) fn temporary_geometry(
    ui: &Ui,
    tab: RibbonTab,
    layout: &RibbonPanelLayout,
    display: &RibbonDisplayState,
    shown: TemporaryPanel,
    top: f32,
    owners: &RibbonPanelOwners<'_>,
) -> ([f32; 2], [f32; 2]) {
    let notes = is_floating_notes(display, shown);
    let h =
        24. + temporary_content_height(display.appearance, notes) * owners.icons.layout_factor();
    let vp = ui.io().display_size[0];
    let TemporaryPanel::Group(p) = shown else {
        return ([8., top], [vp - 16., h]);
    };
    let w = temporary_group_width((tab, p), layout, display, owners, (notes, vp));
    (temporary_group_origin(display, top, w, vp), [w, h])
}

fn is_floating_notes(display: &RibbonDisplayState, shown: TemporaryPanel) -> bool {
    display.placement == crate::application::ribbon_display::RibbonPlacement::Floating
        && shown == TemporaryPanel::Group(RibbonPanel::PartNotes)
}

fn temporary_group_width(
    (tab, panel): (RibbonTab, RibbonPanel),
    layout: &RibbonPanelLayout,
    display: &RibbonDisplayState,
    owners: &RibbonPanelOwners<'_>,
    (floating_notes, viewport): (bool, f32),
) -> f32 {
    let factor = owners.icons.layout_factor();
    let measured = layout.panel_width(tab, panel).unwrap_or(108.);
    let compact = compact_temporary_width(panel, display, owners, floating_notes, factor);
    let options = options_temporary_width(panel, display, factor);
    (measured.max(compact).max(options) + 32.)
        .max(140.)
        .min(viewport - 16.)
}

fn compact_temporary_width(
    panel: RibbonPanel,
    display: &RibbonDisplayState,
    owners: &RibbonPanelOwners<'_>,
    floating_notes: bool,
    factor: f32,
) -> f32 {
    if display.side_anchor.is_some() && panel == RibbonPanel::PartModify {
        let large = crate::declarative::ribbon::shell::large_in_main(owners.customization);
        return crate::ribbon_panel_contents::compact_modify_width(display.appearance, large)
            * factor;
    }
    if floating_notes {
        return crate::ribbon_panel_contents::FLOATING_NOTES_WIDTH * factor;
    }
    0.
}

fn options_temporary_width(panel: RibbonPanel, display: &RibbonDisplayState, factor: f32) -> f32 {
    if panel != RibbonPanel::ToolOptions {
        return 0.;
    }
    let top = display.placement == crate::application::ribbon_display::RibbonPlacement::Top;
    if top { 430. * factor } else { 280. * factor }
}

fn temporary_group_origin(
    display: &RibbonDisplayState,
    top: f32,
    width: f32,
    viewport: f32,
) -> [f32; 2] {
    if let Some(anchor) = display.side_anchor {
        let x = if anchor.ends_at_x {
            anchor.x - width
        } else {
            anchor.x
        };
        return [x, anchor.y];
    }
    [
        display.temporary_anchor.min(viewport - width - 8.).max(8.),
        top,
    ]
}

pub(super) fn temporary_content_height(
    appearance: crate::ribbon_command_layout::RibbonAppearance,
    floating_notes: bool,
) -> f32 {
    if floating_notes {
        crate::ribbon_panel_contents::FLOATING_NOTES_HEIGHT
    } else {
        appearance.full_row_height()
    }
}
