// SPDX-License-Identifier: GPL-2.0-only
//! What the view and the browser show of the locators (#4405).

use super::{label_move::text_width, paint::DrawnMap, rows::locator_row};
use crate::runtime::{
    DesktopRuntime,
    continuity_badges::{MISS, PASS, has_label_space, station_label, station_shape},
    part_panels::bounds_contain,
};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiAccessibleRole, GuiAccessibleWidget, GuiBrowserLocator, GuiCommandState};
use oblikovati_workspace::{DocumentFiles, ShownLocator};

const VALUE: [f32; 4] = [0.95, 0.85, 0.35, 1.0];
/// The color of a selected item in the view.
pub(in crate::runtime) const PICKED: [f32; 4] = [0.18, 0.83, 0.75, 1.0];
/// A needle outside the display thresholds.
const FADED: [f32; 4] = [0.55, 0.55, 0.55, 1.0];
const PROBLEM: [f32; 4] = [0.95, 0.25, 0.2, 1.0];
/// Half of the size of the mark of a measured place, in pixels.
const MARK: i32 = 4;
/// Where the list of the locators without a value starts, and the height of a line, in pixels.
const PROBLEM_AT: [i32; 2] = [360, 120];
const PROBLEM_LINE: i32 = 20;
/// From the place of an annotation to its text, in pixels, until the user moves the text.
const LABEL_LINE: i32 = 18;
const NOTE_OFFSET: [i32; 2] = [32, -32];

/// The pixels, the color, and the text of a line in the view.
type Line = (Vec<[i32; 2]>, [f32; 4], String);
/// The name, the text, the place, and the measured place of a label.
pub(super) type Label = (String, String, [f64; 3], [f64; 3]);

/// The curves, the grey curves, the marks, and the marker.
type Shapes = ([Vec<Vec<[f64; 3]>>; 2], Vec<[f64; 3]>, Option<[f64; 3]>);

/// What the part measured, as `ShownLocator` of the part tells.
pub(super) struct DrawnLocator {
    pub(super) row: GuiBrowserLocator,
    pub(super) labels: Vec<Label>,
    pub(super) is_note: bool,
    pub(super) lines: Vec<Vec<[f64; 3]>>,
    /// The needles outside the display thresholds.
    pub(super) grey: Vec<Vec<[f64; 3]>>,
    marks: Vec<[f64; 3]>,
    /// The place that the user can move along its curve.
    pub(super) marker: Option<[f64; 3]>,
    check: (Vec<Station>, Vec<EdgeResult>),
    /// The lines of a comb, each with whether the check passes there.
    comb: Vec<CombLine>,
    pub(super) map: DrawnMap,
}

type CombLine = (Vec<[f64; 3]>, bool);
/// A place, and the value that is too large there.
type Station = ([f64; 3], Option<String>);
/// A place on an edge, the text of its result, and whether it passes.
type EdgeResult = ([f64; 3], String, bool);

fn told(cause: impl std::fmt::Display) -> String {
    cause.to_string()
}

impl DrawnLocator {
    fn of(it: ShownLocator) -> Self {
        let row = locator_row((it.id, it.name), !it.hidden, it.details, it.problem);
        let shapes = ([it.lines, it.grey], it.marks, it.marker);
        let check = ((it.stations, it.edges), it.comb);
        let bar = it.paint.legend;
        let bar = bar.map(|bar| (bar.title, bar.colors, bar.limits));
        let map = DrawnMap::new(it.id, (it.paint.triangles, it.paint.hatches), bar);
        Self::new(row, (it.labels, it.is_note), shapes, check).with_map(map)
    }

    fn with_map(self, map: DrawnMap) -> Self {
        Self { map, ..self }
    }

    fn new(
        row: GuiBrowserLocator,
        (labels, is_note): (Vec<Label>, bool),
        ([lines, grey], marks, marker): Shapes,
        (check, comb): ((Vec<Station>, Vec<EdgeResult>), Vec<CombLine>),
    ) -> Self {
        Self {
            row,
            is_note,
            labels,
            lines,
            grey,
            marks,
            marker,
            check,
            comb,
            map: DrawnMap::default(),
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Measure again after each change of the document or of the running tool, and only then.
    pub(in crate::runtime) fn refresh_locators(&mut self) {
        let document = self.workspace.active_document();
        let part = document.filter(|document| document.as_part().is_some());
        let key = part.map(|document| (document.id(), document.generation()));
        if self.frame.locators.key == key {
            return;
        }
        self.frame.locators.key = key;
        self.measure_again(key.map(|(document, _)| document));
        self.follow_deviation_table();
    }

    fn measure_again(&mut self, part: Option<DocumentId>) {
        self.frame.locators.drawn.clear();
        self.frame.locators.revision += 1;
        let front = self.workspace.active_document();
        let kept = front.and_then(|document| document.as_part());
        let has_kept = kept.is_some_and(|part| !part.document().locator_names().is_empty());
        let has_new = self.running_locator_tool().is_some_and(|it| it.is_finished);
        let Some(document) = part.filter(|_| has_kept || has_new) else {
            return;
        };
        match self.measured_locators(document) {
            Ok(drawn) => self.frame.locators.drawn = drawn,
            Err(cause) => self.status_message = format!("Locators: {cause}"),
        }
    }

    fn measured_locators(&mut self, part: DocumentId) -> Result<Vec<DrawnLocator>, String> {
        let evaluated = self.workspace.evaluate_part(part).map_err(told)?;
        let front = self.workspace.active_document().and_then(|it| it.as_part());
        let part = front.ok_or("expected an open part")?.document();
        let tool = self.running_locator_tool().filter(|it| it.is_finished);
        let (change, new) = tool.map_or((None, None), |it| (it.change(), it.draft()));
        let shown = evaluated.shown_locators_during(part, (change, self.held_marker()), new);
        let drawn = shown.map_err(told)?.into_iter().map(DrawnLocator::of);
        Ok(drawn.collect())
    }

    /// Draw what the preview of a tool shows beside its result. It is no locator of the document,
    /// thus it has no row in the browser, and a click does not take it.
    pub(in crate::runtime) fn show_result_display(&mut self, display: Option<ShownLocator>) {
        let locators = &mut self.frame.locators;
        if display.is_none() && locators.preview.is_none() {
            return;
        }
        locators.preview = display.map(DrawnLocator::of);
        locators.revision += 1;
    }

    pub(in crate::runtime) fn apply_locators(&self, commands: &mut GuiCommandState) {
        self.draw_rulers(commands);
        self.draw_view_point(commands);
        self.draw_model_defect(commands);
        let front = self.workspace.active_document_id();
        if self.frame.locators.key.map(|(document, _)| document) != front {
            return;
        }
        if let Some(browser) = &mut commands.browser {
            browser.locators = self.locator_rows();
        }
        for locator in self.visible_locators().chain(&self.frame.locators.preview) {
            self.draw_locator(locator, commands);
        }
        self.draw_problems(&mut commands.backed_labels);
    }

    /// A label of a locator is a text on the model, thus it does not take the click of a tool.
    pub(in crate::runtime) fn locator_view_is_covered(&self, position: [i32; 2]) -> bool {
        let is_label = |widget: &GuiAccessibleWidget| {
            let mut labels = self.visible_locators().flat_map(|it| &it.labels);
            widget.role == GuiAccessibleRole::StaticText
                && (labels.any(|label| label.1 == widget.label)
                    || self.is_ruler_text(&widget.label))
        };
        let widgets = self.frame.accessible_widgets.iter();
        let mut covers = widgets.filter(|widget| bounds_contain(widget.bounds, position));
        self.frame.popup_open || covers.any(|widget| !is_label(widget))
    }

    pub(super) fn visible_locators(&self) -> impl Iterator<Item = &DrawnLocator> {
        let drawn = self.frame.locators.drawn.iter();
        drawn.filter(|locator| locator.row.visible)
    }

    /// The place is not known without the geometry, thus these texts are in a list.
    fn draw_problems(&self, lines: &mut Vec<Line>) {
        let rows = self.visible_locators().map(|locator| &locator.row);
        let texts = rows.filter_map(|row| Some(format!("{}: {}", row.name, row.problem.as_ref()?)));
        let mut at = PROBLEM_AT;
        for text in texts {
            lines.push((vec![at], PROBLEM, text));
            at[1] += PROBLEM_LINE;
        }
    }

    fn draw_locator(&self, locator: &DrawnLocator, commands: &mut GuiCommandState) {
        let color = self.locator_color(locator);
        let lines = &mut commands.gizmo_lines;
        lines.extend(self.path_lines(&locator.grey, FADED));
        lines.extend(self.path_lines(&locator.lines, color));
        for at in locator.marks.iter().filter_map(|at| self.badge_pixel(*at)) {
            for [dx, dy] in [[MARK, MARK], [MARK, -MARK]] {
                let ends = [[at[0] - dx, at[1] - dy], [at[0] + dx, at[1] + dy]];
                lines.push((ends.to_vec(), color, String::new()));
            }
        }
        lines.extend(self.comb_lines(locator));
        self.draw_locator_labels(locator, &mut commands.backed_labels);
        self.draw_check(locator, commands);
    }

    /// A path with a place behind the camera is not drawn.
    fn path_lines(&self, paths: &[Vec<[f64; 3]>], color: [f32; 4]) -> impl Iterator<Item = Line> {
        paths.iter().filter_map(move |path| {
            let pixels = path.iter().map(|at| self.badge_pixel(*at));
            let pixels = pixels.collect::<Option<Vec<_>>>()?;
            Some((pixels, color, String::new()))
        })
    }

    /// The comb of a check has the colors of its marks. A line with an end behind the camera is not drawn.
    fn comb_lines(&self, locator: &DrawnLocator) -> impl Iterator<Item = Line> {
        locator.comb.iter().filter_map(|(path, passes)| {
            let pixels = path.iter().map(|at| self.badge_pixel(*at));
            let pixels = pixels.collect::<Option<Vec<_>>>()?;
            Some((pixels, if *passes { PASS } else { MISS }, String::new()))
        })
    }

    fn locator_color(&self, locator: &DrawnLocator) -> [f32; 4] {
        if self.picked_locators().contains(&locator.row.id) {
            PICKED
        } else {
            VALUE
        }
    }

    /// The parts of a locator that a click can take, without its texts.
    pub(super) fn locator_pixel_lines(&self, locator: &DrawnLocator) -> Vec<[[i32; 2]; 2]> {
        let paths = locator.lines.iter();
        let mut lines: Vec<_> = paths
            .flat_map(|path| path.array_windows())
            .filter_map(|[from, to]| Some([self.badge_pixel(*from)?, self.badge_pixel(*to)?]))
            .collect();
        let stations = locator.check.0.iter().map(|(at, _)| at);
        let marks = locator.marks.iter().chain(stations);
        lines.extend(marks.filter_map(|at| Some([self.badge_pixel(*at)?; 2])));
        let labels = locator.labels.iter();
        lines.extend(labels.filter_map(|label| self.label_pixels(locator, label)));
        lines
    }

    /// The marks of a check are the ones of the continuity badges.
    fn draw_check(&self, locator: &DrawnLocator, commands: &mut GuiCommandState) {
        let (stations, edges) = &locator.check;
        let values = locator.labels.iter();
        let values = values.filter_map(|label| self.label_pixels(locator, label));
        let mut labels: Vec<_> = values.map(|[at, _]| at).collect();
        for (at, text, passes) in edges {
            let at = self.badge_pixel(*at);
            if let Some(at) = at.filter(|at| has_label_space(*at, &labels)) {
                let color = if *passes { PASS } else { MISS };
                let texts = &mut commands.backed_labels;
                texts.push((vec![at], color, text.clone()));
                labels.push(at);
            }
        }
        for station in stations {
            self.draw_station(station, &mut labels, commands);
        }
    }

    fn draw_station(
        &self,
        (at, miss): &Station,
        labels: &mut Vec<[i32; 2]>,
        commands: &mut GuiCommandState,
    ) {
        if let Some(at) = self.badge_pixel(*at) {
            commands.gizmo_lines.push(station_shape(at, miss.is_none()));
            let text = station_label(at, miss.as_deref(), labels);
            commands.backed_labels.extend(text);
        }
    }

    fn draw_locator_labels(&self, locator: &DrawnLocator, lines: &mut Vec<Line>) {
        let color = self.locator_color(locator);
        for label in &locator.labels {
            let Some([at, measured]) = self.label_pixels(locator, label) else {
                continue;
            };
            // A leader goes from a moved label to the place of its value.
            let path = if at == measured {
                vec![at]
            } else {
                vec![at, measured]
            };
            lines.push((path, color, label.1.clone()));
        }
    }

    /// The pixel of a label, also while the user moves it, and the pixel of its measured place.
    pub(super) fn label_pixels(
        &self,
        locator: &DrawnLocator,
        (value, _, at, measured): &Label,
    ) -> Option<[[i32; 2]; 2]> {
        let place = self.held_label_place(locator.row.id, value).unwrap_or(*at);
        let [mut pixel, mut end] = [place, *measured].map(|at| self.badge_pixel(at));
        if locator.is_note && place == *measured {
            // The text and its leader have one size on the screen at each zoom.
            pixel = pixel.map(|pixel| [0, 1].map(|axis| pixel[axis] + NOTE_OFFSET[axis]));
        } else if place == *measured {
            pixel = self.free_label_pixel(locator, value);
            end = pixel;
        }
        Some([pixel?, end?])
    }

    /// The first line below the place of `value` on which no earlier label of the locator is.
    fn free_label_pixel(&self, locator: &DrawnLocator, value: &str) -> Option<[i32; 2]> {
        let mut taken = Vec::new();
        for (name, text, at, measured) in &locator.labels {
            let pixel = self.badge_pixel(*at);
            let is_moved = at != measured;
            let pixel = pixel.map(|it| {
                if is_moved {
                    it
                } else {
                    below(it, text, &taken)
                }
            });
            if name == value {
                return pixel;
            }
            taken.extend(pixel.map(|pixel| (pixel, text.as_str())));
        }
        None
    }
}

/// Move a text down until it covers none of the `taken` ones.
fn below([x, mut y]: [i32; 2], text: &str, taken: &[([i32; 2], &str)]) -> [i32; 2] {
    let covers = |y: i32, ([left, top], other): &([i32; 2], &str)| {
        let is_beside = x >= left + text_width(other) || *left >= x + text_width(text);
        !is_beside && (y - top).abs() < LABEL_LINE
    };
    while let Some((at, _)) = taken.iter().find(|other| covers(y, other)) {
        y = at[1] + LABEL_LINE;
    }
    [x, y]
}

#[cfg(test)]
#[path = "locator_drawing_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "locator_result_display_tests.rs"]
mod result_display_tests;
