// SPDX-License-Identifier: GPL-2.0-only
//! The pointer of the selection tools: a click, or a box that the user drags (#4405).

use super::{
    BodyKind, PickChange, Takes,
    options::{BOX, LASSO, ON_RELEASE},
    pixel_window::{Pixel, PixelWindow, is_inside},
};
use crate::runtime::{
    DesktopRuntime, input_routing::released_button, model_selection::tool_clicks::ToolPick,
    sketch_marks::DRAG_START_PIXELS,
};
use oblikovati_gui::{GuiBrowserChoice, GuiCommandState, GuiSelectionWindow};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

/// A button that is down over the free view.
#[derive(Clone, Copy, Debug)]
pub(super) struct BoxPress {
    button: ViewportButton,
    at: Pixel,
    /// The press itself was the pick, thus the release without a drag picks nothing more.
    is_done: bool,
}

fn is_drag(from: Pixel, to: Pixel) -> bool {
    (0..2).any(|axis| (to[axis] - from[axis]).abs() >= DRAG_START_PIXELS)
}

fn pressed_button(event: &ViewportEvent) -> Option<BoxPress> {
    match event {
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: true,
            position,
            ..
        }) => Some(BoxPress {
            button: *button,
            at: *position,
            is_done: false,
        }),
        _ => None,
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give the buttons to the running tool. True when no other part of the window may read the
    /// event. The middle button also turns the view, thus it always goes on.
    pub(in crate::runtime) fn try_route_pick_tool(&mut self, event: &ViewportEvent) -> bool {
        if self.try_step_picks(event) {
            return true;
        }
        if let Some(press) = pressed_button(event) {
            return self.press_for_pick(press);
        }
        self.extend_lasso(event);
        let released = released_button(event);
        let press = self.frame.pick_tools.press.zip(released);
        let Some((press, (button, at))) = press.filter(|(it, (button, _))| it.button == *button)
        else {
            return false;
        };
        self.frame.pick_tools.press = None;
        if let Err(reason) = self.release_pick(press, at) {
            self.status_message = reason;
        }
        self.frame.pick_tools.tool.is_some() && button != ViewportButton::Middle
    }

    fn press_for_pick(&mut self, press: BoxPress) -> bool {
        self.frame.pick_tools.press = None;
        if self.frame.pick_tools.tool.is_none() || !self.can_pick_at(press.at) {
            return false;
        }
        let options = &self.frame.pick_tools.options;
        let is_done = !options.is_on(ON_RELEASE) && self.takes_objects();
        self.frame.pick_tools.press = Some(BoxPress { is_done, ..press });
        self.frame.pick_tools.lasso = vec![press.at];
        if is_done && let Err(reason) = self.change_pick_at(press.at, self.change_of(press.button))
        {
            self.status_message = reason;
        }
        press.button != ViewportButton::Middle
    }

    /// The tool has the options for the pointer.
    fn takes_objects(&self) -> bool {
        self.frame.pick_tools.takes() == Some(Takes::Bodies(BodyKind::Normal))
    }

    fn draws_lasso(&self) -> bool {
        let tools = &self.frame.pick_tools;
        let is_drawn = tools
            .press
            .is_some_and(|press| press.button != ViewportButton::Middle);
        is_drawn && tools.options.is_on(LASSO)
    }

    fn extend_lasso(&mut self, event: &ViewportEvent) {
        if let ViewportEvent::Input(ViewportInput::Motion { position, .. }) = event
            && self.draws_lasso()
        {
            self.frame.pick_tools.lasso.push(*position);
        }
    }

    /// The panel of Pick Object tells what the left button does.
    fn change_of(&self, button: ViewportButton) -> PickChange {
        match button {
            ViewportButton::Middle => PickChange::Add,
            ViewportButton::Right => PickChange::Unpick,
            _ => self.frame.pick_tools.options.left_button(),
        }
    }

    /// Without a tool, a drag selects bodies. This comes after all other parts of the window, thus
    /// a drag that starts on a handle or on a label belongs to it. The click goes on.
    pub(in crate::runtime) fn begin_free_box(&mut self, event: &ViewportEvent) -> bool {
        let press = pressed_button(event).filter(|press| press.button == ViewportButton::Left);
        let press = press.filter(|press| !self.pick_tool_runs() && self.can_pick_at(press.at));
        if press.is_some() {
            self.frame.pick_tools.press = press;
        }
        false
    }

    fn can_pick_at(&self, at: Pixel) -> bool {
        !self.frame.navigation.is_running
            && self.view_is_free()
            && !self.locator_view_is_covered(at)
    }

    /// No panel, no sketch, and no other pick waits for the pointer in the open part.
    fn view_is_free(&self) -> bool {
        let is_part = self.is_active_part();
        let in_sketch = self.is_sketch_authoring_active(self.workspace.active_document_id());
        let has_panel = self.part_panel.is_active()
            || (self.is_head_owned_contextual_panel()
                && !self.pick_panel_is_open()
                && !self.set_lister_is_open()
                && !self.transform_panel_is_open())
            || self.workspace.repl().active_tool().is_some();
        let waits = self.frame.pick.session.is_some()
            || self.section_view_awaits_plane()
            || self.model_measure_runs();
        is_part && !in_sketch && !has_panel && !waits && self.clicks_are_free()
    }

    /// A click with this button, for a tool that has the picks of a selection tool in its panel.
    pub(in crate::runtime) fn pick_with_button(
        &mut self,
        button: ViewportButton,
        at: Pixel,
    ) -> Result<(), String> {
        self.change_pick_at(at, self.change_of(button))
    }

    fn release_pick(&mut self, press: BoxPress, at: Pixel) -> Result<(), String> {
        let takes = self.frame.pick_tools.takes();
        let has_box = !self.takes_objects() || self.frame.pick_tools.options.is_on(BOX);
        if is_drag(press.at, at) {
            // The middle button turned the view.
            if press.button == ViewportButton::Middle || !has_box {
                return Ok(());
            }
            let hit = self.boxed_items(takes, PixelWindow::of_drag(press.at, at))?;
            let hit = self.with_companions(hit)?;
            let change = takes.map_or(PickChange::Replace, |_| self.change_of(press.button));
            self.change_picks(hit, change);
            return Ok(());
        }
        if press.is_done {
            return Ok(());
        }
        self.change_pick_at(press.at, self.change_of(press.button))
    }

    /// Without a tool, a box takes the bodies that Selection Options allows.
    fn boxed_items(
        &mut self,
        takes: Option<Takes>,
        window: PixelWindow,
    ) -> Result<Vec<String>, String> {
        if let Some(takes) = takes {
            return self.items_in(takes, window);
        }
        let hit = self.items_in(Takes::Bodies(BodyKind::Normal), window)?;
        self.allowed_bodies(hit)
    }

    /// Without a tool, the window did the work of the click at the press.
    fn change_pick_at(&mut self, at: Pixel, change: PickChange) -> Result<(), String> {
        let Some(takes) = self.frame.pick_tools.takes() else {
            return Ok(());
        };
        let hit = self.items_at(takes, at)?;
        self.change_hit(hit, change)
    }

    fn change_hit(&mut self, hit: Vec<String>, change: PickChange) -> Result<(), String> {
        if self.asks_for_set(&hit, change)? {
            return Ok(());
        }
        let hit = self.with_companions(hit)?;
        if hit.is_empty() {
            self.status_message = "Nothing to pick at this place".into();
        } else {
            self.change_picks(hit, change);
        }
        Ok(())
    }

    pub(in crate::runtime) fn pick_tool_runs(&self) -> bool {
        self.frame.pick_tools.tool.is_some()
    }

    /// A click that the window gives to the tool, and not the pointer itself. A row of the browser
    /// is a body for a tool that takes bodies; `None` for each other row.
    pub(in crate::runtime) fn toggle_tool_pick(
        &mut self,
        pick: ToolPick<'_>,
    ) -> Option<Result<(), String>> {
        let row = match pick {
            ToolPick::Pixel(at, _) => return Some(self.change_pick_at(at, PickChange::Toggle)),
            ToolPick::Row(row) => row,
        };
        let Some(Takes::Bodies(kind)) = self.frame.pick_tools.takes() else {
            return None;
        };
        let hit = match row {
            GuiBrowserChoice::Body { key, .. } => self.body_rows(kind, |body| body.key == *key),
            GuiBrowserChoice::ToggleFeatureSelection(feature) => {
                self.body_rows(kind, |body| body.feature_id == feature.0)
            }
            _ => return None,
        };
        Some(hit.and_then(|hit| self.change_hit(hit, PickChange::Toggle)))
    }

    fn items_at(&mut self, takes: Takes, at: Pixel) -> Result<Vec<String>, String> {
        match takes {
            Takes::Bodies(BodyKind::Component) => {
                let hit = self.body_at(BodyKind::Component, at)?;
                match hit.is_empty() {
                    true => self.construction_at(at),
                    false => Ok(hit),
                }
            }
            Takes::Bodies(kind) => self.body_at(kind, at),
            Takes::Chain => self.chain_at(at),
            Takes::SurfaceCurves => self.surface_curve_at(at),
            Takes::Vertices(group) => self.vertices_at(group, at),
            Takes::FaceLoop => self.face_loop_at(at),
            Takes::EdgeLoop => self.edge_loop_at(at),
            Takes::Locators => Ok(self.locator_at(at)),
        }
    }

    /// A box takes no loops, because one loop goes around the complete body.
    fn items_in(&mut self, takes: Takes, window: PixelWindow) -> Result<Vec<String>, String> {
        match takes {
            Takes::Bodies(kind) => self.bodies_in(kind, window),
            Takes::Vertices(group) if self.frame.pick_tools.options.is_on(LASSO) => {
                let lasso = self.frame.pick_tools.lasso.clone();
                self.vertices_in(group, |lines| is_in_lasso(&lasso, lines))
            }
            Takes::Vertices(group) => self.vertices_in(group, |lines| window.takes(lines)),
            Takes::SurfaceCurves => self.surface_curves_in(window),
            Takes::Chain => Err("Click one object for a chain".into()),
            Takes::Locators => Ok(self.locators_in(window)),
            Takes::FaceLoop | Takes::EdgeLoop => Err("Click one edge or face for a loop".into()),
        }
    }

    /// Show the box while the button is down.
    pub(in crate::runtime) fn apply_pick_window(&self, commands: &mut GuiCommandState) {
        if self.draws_lasso() {
            commands.selection_lasso = self.frame.pick_tools.lasso.clone();
            return;
        }
        let press = self.frame.pick_tools.press;
        let press = press.filter(|press| press.button != ViewportButton::Middle);
        let Some((from, to)) = press.map(|press| press.at).zip(self.sketch_cursor()) else {
            return;
        };
        if is_drag(from, to) {
            commands.selection_window = Some(GuiSelectionWindow {
                corners: [from, to],
                crossing: to[0] < from[0],
            });
        }
    }
}

/// All corners are inside the line that the user drew.
fn is_in_lasso(lasso: &[Pixel], lines: &[[Pixel; 2]]) -> bool {
    !lines.is_empty() && lines.iter().flatten().all(|at| is_inside(*at, lasso))
}
