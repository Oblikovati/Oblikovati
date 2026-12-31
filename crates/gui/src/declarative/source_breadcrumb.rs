// SPDX-License-Identifier: GPL-2.0-only
//! The feature and its source sketch: the user goes from one to the other (feature-properties:156).

use crate::{
    GuiAccessibleRole, GuiCommandState, GuiModelBrowser, GuiShellAction,
    accessible_controls::AccessibleControls, widget_abi,
};
use imgui::{Condition, Ui};
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};

const BAR: &str = "##source-breadcrumb";
const BAR_NAME: &str = "Source Breadcrumb";
const UNDERLINE: f32 = 2.0;

/// The two steps of the breadcrumb, with their names in the browser.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuiSourceBreadcrumb {
    pub feature: (DatumFeatureId, String),
    pub sketch: (DocumentSketchId, String),
}

/// One step of the breadcrumb.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SourceStep {
    Feature,
    Sketch,
}

impl GuiSourceBreadcrumb {
    /// The breadcrumb of a feature; `None` for a feature without a sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn sketch_of(browser: &oblikovati_gui::GuiModelBrowser, id: u64) -> Option<String> {
    ///     let feature = oblikovati_foundation::DatumFeatureId(id);
    ///     let steps = oblikovati_gui::GuiSourceBreadcrumb::of_feature(browser, feature)?;
    ///     Some(steps.sketch.1)
    /// }
    /// ```
    pub fn of_feature(browser: &GuiModelBrowser, id: DatumFeatureId) -> Option<Self> {
        let mut sketches = browser.sketches.iter();
        let sketch = sketches.find(|row| row.consumed_by == Some(id))?;
        let feature = browser.features.iter().find(|row| row.id == id)?;
        Some(Self {
            feature: (id, feature.name.clone()),
            sketch: (sketch.id, sketch.name.clone()),
        })
    }

    /// The breadcrumb of the open sketch; `None` when no feature uses the sketch.
    fn of_open_sketch(state: &GuiCommandState) -> Option<Self> {
        let browser = state.browser.as_ref()?;
        let open = state.active_sketch?;
        let sketch = browser.sketches.iter().find(|row| row.id == open)?;
        let steps = Self::of_feature(browser, sketch.consumed_by?)?;
        Some(Self {
            sketch: (open, sketch.name.clone()),
            ..steps
        })
    }
}

/// Draw the steps in one line, and return the step that the user chose.
pub(crate) fn draw_steps(
    ui: &Ui,
    steps: &GuiSourceBreadcrumb,
    active: SourceStep,
) -> Option<SourceStep> {
    let feature = draw_step(ui, &steps.feature.1, active == SourceStep::Feature);
    ui.same_line();
    ui.plain_text(">");
    ui.same_line();
    let sketch = draw_step(ui, &steps.sketch.1, active == SourceStep::Sketch);
    let clicks = [(feature, SourceStep::Feature), (sketch, SourceStep::Sketch)];
    let mut chosen = clicks.into_iter().filter(|(clicked, _)| *clicked);
    chosen
        .next()
        .map(|(_, step)| step)
        .filter(|it| *it != active)
}

fn draw_step(ui: &Ui, name: &str, is_active: bool) -> bool {
    let size = ui.calc_text_size(name);
    let row = ui.choice_row_config(format!("{name}##source-step"));
    let clicked = row.tab_role().selected(is_active).size(size).build();
    if is_active {
        let ([left, _], [right, bottom]) = (ui.item_rect_min(), ui.item_rect_max());
        let line = ui.get_window_draw_list();
        let color = crate::theme::brand_accent(ui);
        let ends = ([left, bottom], [right, bottom]);
        line.add_line(ends.0, ends.1, color)
            .thickness(UNDERLINE)
            .build();
    }
    clicked
}

/// The bar of a sketch that a feature uses; `corner` is the corner of the document area.
pub(crate) fn draw_over_sketch(
    ui: &Ui,
    state: &GuiCommandState,
    corner: [f32; 2],
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(steps) = GuiSourceBreadcrumb::of_open_sketch(state) else {
        return;
    };
    widget_abi::window_position(ui, corner, Condition::Always);
    let bar = ui.window(BAR).always_auto_resize(true).no_decoration();
    let bar = bar.focus_on_appearing(false).save_settings(false);
    bar.build(|| {
        crate::accessibility::record_current_window(ui, GuiAccessibleRole::Toolbar, BAR_NAME);
        if draw_steps(ui, &steps, SourceStep::Sketch).is_some() {
            let feature = GuiShellAction::OpenFeatureEdit(steps.feature.0);
            actions.extend([GuiShellAction::FinishSketch, feature]);
        }
    });
}
