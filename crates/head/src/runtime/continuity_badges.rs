// SPDX-License-Identifier: GPL-2.0-only
//! Edge Continuity Badges: marks on the edges that two surfaces share. A mark tells if the
//! surfaces have the requested continuity at its place (#4405).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Inspect.EdgeContinuityBadges";
const TITLE: &str = "Edge Continuity Badges";
const REQUESTED: &str = "requested";
const LEVELS: [&str; 3] = ["G0", "G1", "G2"];
/// Class-A work needs the same curvature on the two sides.
const FIRST_LEVEL: usize = 2;
pub(super) const PASS: [f32; 4] = [0.2, 0.75, 0.3, 1.0];
pub(super) const MISS: [f32; 4] = [0.95, 0.25, 0.2, 1.0];
/// Sizes in pixels, thus the zoom does not change them. The line of the small circle fills it.
const DOT: [[i32; 2]; 5] = [[-1, -1], [1, -1], [1, 1], [-1, 1], [-1, -1]];
const TRIANGLE: [[i32; 2]; 4] = [[0, -6], [6, 5], [-6, 5], [0, -6]];
/// The values of two stations do not cover each other when they are this far apart (pixels).
const LABEL_SPACE: f64 = 40.0;

/// The pixels, the color, and the text of a line in the view.
type Line = (Vec<[i32; 2]>, [f32; 4], String);

/// A place on a shared edge, with the difference that is too large for each level.
struct Mark {
    at: [f64; 3],
    misses: [Option<String>; 3],
}

struct BadgeEdge {
    summary: Mark,
    stations: Vec<Mark>,
}

/// The marks of the document in front.
pub(super) struct ContinuityBadges {
    shown: bool,
    requested: usize,
    key: Option<(DocumentId, u64)>,
    edges: Vec<BadgeEdge>,
}

impl Default for ContinuityBadges {
    fn default() -> Self {
        Self {
            shown: false,
            requested: FIRST_LEVEL,
            key: None,
            edges: Vec::new(),
        }
    }
}

impl BadgeEdge {
    /// The words are different for an edge that passes, thus the user does not need the color.
    fn summary_text(&self, requested: usize) -> String {
        let level = LEVELS[requested];
        if let Some(miss) = &self.summary.misses[requested] {
            return format!("misses {level}: {miss}");
        }
        let reached = self.summary.misses.iter().rposition(Option::is_none);
        match reached.filter(|reached| *reached > requested) {
            Some(better) => format!("{level} met ({})", LEVELS[better]),
            None => format!("{level} met"),
        }
    }
}

fn badge_panel(requested: usize) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(COMMAND, TITLE);
    let choice = PanelControlSpec::EnumChoice {
        id: REQUESTED.into(),
        label: "Requested Continuity".into(),
        options: LEVELS.map(str::to_owned).to_vec(),
        selected: LEVELS[requested].into(),
        radio: false,
    };
    panel.sections.push(PanelSection {
        id: "main".into(),
        title: "Live Diagnostics".into(),
        collapsed: false,
        controls: vec![choice],
    });
    panel
}

fn apart(a: [i32; 2], b: [i32; 2]) -> f64 {
    f64::from(a[0] - b[0]).hypot(f64::from(a[1] - b[1]))
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The same command again removes the marks.
    pub(super) fn try_badge_command(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        if !self.is_active_part() {
            return Err(format!("{COMMAND}: expected an active part"));
        }
        let shown = !self.frame.continuity_badges.shown;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.show_badges(shown);
        if shown {
            let requested = self.frame.continuity_badges.requested;
            self.shell.open_property_panel(badge_panel(requested));
        }
        Ok(true)
    }

    fn show_badges(&mut self, shown: bool) {
        self.frame.continuity_badges = ContinuityBadges {
            shown,
            requested: self.frame.continuity_badges.requested,
            ..ContinuityBadges::default()
        };
        self.status_message = format!("{TITLE}: {}", if shown { "on" } else { "off" });
        self.refresh_badges();
    }

    /// Measure the edges again after each change of the document.
    pub(super) fn refresh_badges(&mut self) {
        let document = self.workspace.active_document();
        let part = document.filter(|document| document.as_part().is_some());
        let key = part.map(|document| (document.id(), document.generation()));
        let badges = &mut self.frame.continuity_badges;
        if !badges.shown || badges.key == key {
            return;
        }
        badges.key = key;
        badges.edges.clear();
        if let Some((id, _)) = key {
            self.measure_badges(id);
        }
    }

    fn measure_badges(&mut self, part: DocumentId) {
        let found = match self.workspace.evaluate_part(part) {
            Ok(evaluated) => evaluated.shared_edges(),
            Err(cause) => {
                self.status_message = format!("{TITLE}: {cause}");
                return;
            }
        };
        let edges = found.edges.iter().map(|edge| {
            let worst = edge.worst();
            let stations = edge.stations.iter();
            let stations = stations.map(|it| mark(it.at, |level| it.miss(level)));
            BadgeEdge {
                summary: mark(worst.at, |level| worst.miss(level)),
                stations: stations.collect(),
            }
        });
        self.frame.continuity_badges.edges = edges.collect();
        self.tell_badge_problem(found.problems.first());
    }

    fn tell_badge_problem(&mut self, problem: Option<&String>) {
        if let Some(problem) = problem {
            self.status_message = format!("{TITLE}: an edge has no result: {problem}");
        } else if self.frame.continuity_badges.edges.is_empty() {
            self.status_message = "No shared edges within tolerance".into();
        }
    }

    pub(super) fn apply_continuity_badges(&self, commands: &mut GuiCommandState) {
        let badges = &self.frame.continuity_badges;
        let front = self.workspace.active_document_id();
        if !badges.shown || badges.key.map(|(document, _)| document) != front {
            return;
        }
        for edge in &badges.edges {
            self.draw_badge_edge(edge, badges.requested, commands);
        }
    }

    fn draw_badge_edge(&self, edge: &BadgeEdge, requested: usize, commands: &mut GuiCommandState) {
        let lines = &mut commands.gizmo_lines;
        let mut labels = Vec::new();
        if let Some(at) = self.badge_pixel(edge.summary.at) {
            let passes = edge.summary.misses[requested].is_none();
            let color = if passes { PASS } else { MISS };
            lines.push((vec![at], color, edge.summary_text(requested)));
            labels.push(at);
        }
        for station in &edge.stations {
            if let Some(at) = self.badge_pixel(station.at) {
                let miss = station.misses[requested].as_deref();
                lines.push(station_shape(at, miss.is_none()));
                lines.extend(station_label(at, miss, &mut labels));
            }
        }
    }

    pub(super) fn badge_pixel(&self, at: [f64; 3]) -> Option<[i32; 2]> {
        let extent = self.frame.pick.extent.unwrap_or_default();
        let at = self.view_mirror().shown_point(at);
        self.current_camera.model_pixel(at, extent).ok().flatten()
    }

    pub(super) fn badge_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|spec| spec.command_id == COMMAND)
    }

    /// The marks follow the panel at once. `false` when another panel is open.
    pub(super) fn edit_badge_panel(&mut self, field: &str, value: &PanelValue) -> bool {
        if !self.badge_panel_is_open() {
            return false;
        }
        if let PanelValue::Choice(label) = value
            && field == REQUESTED
            && let Some(level) = LEVELS.iter().position(|level| level == label)
        {
            self.frame.continuity_badges.requested = level;
            self.shell.update_property_panel(badge_panel(level));
        }
        true
    }

    /// OK keeps the marks in the view. `false` when another panel is open.
    pub(super) fn commit_badge_panel(&mut self, keep_open: bool) -> bool {
        let is_open = self.badge_panel_is_open();
        if is_open && !keep_open {
            self.shell.close_property_panel();
        }
        is_open
    }

    /// Cancel removes the marks.
    pub(super) fn cancel_badge_panel(&mut self) {
        if self.badge_panel_is_open() {
            self.show_badges(false);
        }
    }
}

fn mark(at: [f64; 3], miss: impl Fn(usize) -> Option<String>) -> Mark {
    Mark {
        at,
        misses: std::array::from_fn(miss),
    }
}

/// A filled circle where the surfaces have the continuity, and a hollow triangle where not.
pub(super) fn station_shape(at: [i32; 2], passes: bool) -> Line {
    let place = |corner: &[i32; 2]| [at[0] + corner[0], at[1] + corner[1]];
    let (shape, color): (&[[i32; 2]], _) = if passes {
        (&DOT, PASS)
    } else {
        (&TRIANGLE, MISS)
    };
    (shape.iter().map(place).collect(), color, String::new())
}

/// Whether a new label at `at` does not cover one of the `labels`.
pub(super) fn has_label_space(at: [i32; 2], labels: &[[i32; 2]]) -> bool {
    labels.iter().all(|label| apart(*label, at) >= LABEL_SPACE)
}

/// The value of a station that fails. A station near an earlier label shows only its triangle.
pub(super) fn station_label(
    at: [i32; 2],
    miss: Option<&str>,
    labels: &mut Vec<[i32; 2]>,
) -> Option<Line> {
    let text = miss.filter(|_| has_label_space(at, labels))?;
    labels.push(at);
    Some((vec![at], MISS, text.to_owned()))
}

#[cfg(test)]
#[path = "continuity_badges_tests.rs"]
mod tests;
