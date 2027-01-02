// SPDX-License-Identifier: GPL-2.0-only
//! Baseline dimensions on the sheet: select geometry, select Continue, and click the place. Each
//! later click on geometry then adds one more dimension, until the user selects Done (#4434).

use super::{
    dimension::{self, Dimension},
    pick::{Need, Shape, SheetPick, distance},
};
use crate::runtime::DesktopRuntime;
use oblikovati_workspace::{BaselineLayout, DocumentFiles};

const DIMENSION: &str = "Drawing.BaselineDimension";
const SET: &str = "Drawing.BaselineSet";
const ORDINATE: &str = "Drawing.OrdinateDimension";
const ORDINATE_SET: &str = "Drawing.OrdinateSet";
const COMMANDS: [&str; 4] = [DIMENSION, SET, ORDINATE, ORDINATE_SET];
const SELECT: &str = "Select model or sketch geometry";
pub(super) const LOCATE: &str = "Select a dimension location";
const ADD_MEMBER: &str = "Click on a location";
const SELECT_MORE: &str = "Select additional model or sketch geometry";
const SELECT_OR_OK: &str = "Select additional geometry or right-click and choose OK";
/// tol:metric — two sheet positions in millimetres that no printer can show apart.
const SAME_MM: f64 = 1e-6;

/// What the running command waits for.
#[derive(Clone, Default)]
enum Stage {
    /// An ordinate belongs to a view.
    View,
    /// Ordinates start at a point that the user selects first.
    Origin,
    #[default]
    Geometry,
    Location,
    /// The dimensions are on the sheet; a click adds one to this layout.
    More(BaselineLayout, [f64; 2]),
}

/// Baseline or ordinate dimensions that the user places.
#[derive(Clone, Default)]
pub(super) struct BaselineRun {
    command: &'static str,
    /// The view of the ordinates, and their origin when the user selected it.
    pub(super) view: Option<String>,
    pub(super) origin: Option<[f64; 2]>,
    /// The options of the menu that the user turned before the set is on the sheet.
    pub(super) turned: Vec<String>,
    /// The members go to a set that is on the sheet.
    is_adding: bool,
    stage: Stage,
}

impl BaselineRun {
    /// A new run for the command `id`; `None` for a different command.
    pub(super) fn of_command(id: &str) -> Option<Self> {
        let command = COMMANDS.into_iter().find(|command| *command == id)?;
        let stage = match command {
            ORDINATE => Stage::View,
            ORDINATE_SET => Stage::Origin,
            _ => Stage::Geometry,
        };
        Some(Self {
            command,
            stage,
            ..Self::default()
        })
    }

    /// A run that adds members to a placed set.
    pub(super) fn adding(layout: BaselineLayout, origin: [f64; 2]) -> Self {
        Self {
            command: SET,
            is_adding: true,
            stage: Stage::More(layout, origin),
            ..Self::default()
        }
    }

    /// The same run for ordinates.
    pub(super) fn of_ordinates(self) -> Self {
        Self {
            command: ORDINATE_SET,
            ..self
        }
    }

    pub(super) fn is_ordinate(&self) -> bool {
        [ORDINATE, ORDINATE_SET].contains(&self.command)
    }

    fn is_set(&self) -> bool {
        [SET, ORDINATE_SET].contains(&self.command)
    }

    /// The new set of ordinates is not on the sheet yet, thus the menu can change its options.
    pub(super) fn chooses_options(&self) -> bool {
        self.command == ORDINATE_SET && !matches!(self.stage, Stage::More(..))
    }

    /// The next click selects the origin of the ordinates.
    pub(super) fn waits_for_origin(&self) -> bool {
        matches!(self.stage, Stage::Origin)
    }

    pub(super) fn step(&self) -> (Need, &'static str) {
        match self.stage {
            Stage::View => (Need::View, "Select a view"),
            Stage::Origin if self.is_set() => (Need::GeometryOrPlace, "Select origin point"),
            Stage::Origin => (Need::GeometryOrPlace, "Select origin location"),
            Stage::Geometry => (Need::Geometry, SELECT),
            Stage::Location => (Need::Place, LOCATE),
            Stage::More(..) if self.is_adding => (Need::Geometry, ADD_MEMBER),
            Stage::More(..) if self.command == ORDINATE => (Need::Geometry, SELECT_OR_OK),
            Stage::More(..) => (Need::Geometry, SELECT_MORE),
        }
    }

    pub(super) fn command(&self) -> &'static str {
        self.command
    }

    pub(super) fn waits_for_place(&self) -> bool {
        matches!(self.stage, Stage::Location)
    }

    /// The row of the menu that goes to the next step, and if the step is ready for it.
    pub(super) fn finish_row(&self, picks: usize) -> (&'static str, bool) {
        match self.stage {
            Stage::Geometry => ("Continue", picks > 0),
            Stage::View | Stage::Origin | Stage::Location => ("Continue", false),
            Stage::More(..) if self.command == ORDINATE => ("OK", true),
            Stage::More(..) => ("Done", true),
        }
    }
}

/// The dimensions that a location gives: their layout, their origin, and their other ends.
pub(super) type Plan = (BaselineLayout, [f64; 2], Vec<[f64; 2]>);

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn running_sheet_command(&self) -> Option<&'static str> {
        let tool = &self.frame.sheet_tool;
        let baseline = tool.baseline.as_ref().map(BaselineRun::command);
        baseline.or(tool.command.map(|command| command.id))
    }

    /// Continue and Done of the menu, and the Enter key; `false` when the command does not run.
    pub(in crate::runtime::shell_actions) fn finish_baseline(&mut self) -> bool {
        let has_picks = !self.frame.sheet_tool.picks.is_empty();
        let Some(run) = &mut self.frame.sheet_tool.baseline else {
            return false;
        };
        match run.stage {
            Stage::Geometry if has_picks => run.stage = Stage::Location,
            Stage::View | Stage::Origin | Stage::Geometry | Stage::Location => {}
            Stage::More(..) => return self.end_sheet_command(),
        }
        self.show_sheet_prompt();
        true
    }

    /// Give a click to the command; `false` when it does not run.
    pub(super) fn give_baseline_pick(&mut self, pick: SheetPick) -> bool {
        let Some(run) = self.frame.sheet_tool.baseline.clone() else {
            return false;
        };
        let given = match run.stage {
            Stage::View => self.select_ordinate_view(pick),
            Stage::Origin => self.select_ordinate_origin(&run, pick),
            Stage::Geometry => self.collect_baseline_pick(&run, pick),
            Stage::Location => self.place_baseline(&run, pick.at),
            Stage::More(layout, origin) => self.extend_baseline(&layout, origin, pick),
        };
        match given {
            Ok(()) => self.show_sheet_prompt(),
            Err(reason) => self.status_message = reason,
        }
        true
    }

    /// Go to the next step with the view and the origin of the ordinates.
    pub(super) fn start_ordinates_at(&mut self, view: String, origin: Option<[f64; 2]>) {
        if let Some(run) = &mut self.frame.sheet_tool.baseline {
            run.view = Some(view);
            run.origin = origin;
            run.stage = match origin {
                Some(_) => Stage::Geometry,
                None => Stage::Origin,
            };
        }
    }

    fn collect_baseline_pick(&mut self, run: &BaselineRun, pick: SheetPick) -> Result<(), String> {
        if let Some(view) = &run.view
            && self.name_of_view(&pick).as_ref() != Some(view)
        {
            return Err(format!("{SELECT}: expected geometry of view {view:?}"));
        }
        let picks = &mut self.frame.sheet_tool.picks;
        if picks.first().is_some_and(|first| first.view != pick.view) {
            return Err(format!("{SELECT}: expected geometry of the same view"));
        }
        picks.push(pick);
        Ok(())
    }

    fn place_baseline(&mut self, run: &BaselineRun, at: [f64; 2]) -> Result<(), String> {
        let (layout, origin, points) = self.plan_baseline(run, at)?;
        self.add_to_baseline(layout, origin, &points)
    }

    fn extend_baseline(
        &mut self,
        layout: &BaselineLayout,
        origin: [f64; 2],
        pick: SheetPick,
    ) -> Result<(), String> {
        if self.name_of_view(&pick).as_ref() != Some(&layout.view) {
            let view = &layout.view;
            return Err(format!("{SELECT_MORE}: expected geometry of view {view:?}"));
        }
        let points = measured_points(&pick, layout.vertical, layout.line_mm);
        self.add_to_baseline(layout.clone(), origin, &points)
    }

    fn add_to_baseline(
        &mut self,
        mut layout: BaselineLayout,
        origin: [f64; 2],
        points: &[[f64; 2]],
    ) -> Result<(), String> {
        let added = self.place_baseline_points(&layout, origin, points)?;
        layout.joins.extend(added);
        self.sync_display_from_workspace()?;
        self.frame.sheet_tool.forget_picks();
        if let Some(run) = &mut self.frame.sheet_tool.baseline {
            run.stage = Stage::More(layout, origin);
        }
        Ok(())
    }

    fn place_baseline_points(
        &mut self,
        layout: &BaselineLayout,
        origin: [f64; 2],
        points: &[[f64; 2]],
    ) -> Result<Vec<String>, String> {
        let is_ord = self
            .frame
            .sheet_tool
            .baseline
            .as_ref()
            .is_some_and(BaselineRun::is_ordinate);
        let added = match is_ord {
            true => self.workspace.place_ordinates(layout, origin, points),
            false => self.workspace.place_baseline(layout, origin, points),
        };
        added.map_err(|cause| cause.to_string())
    }

    /// A location beside the view measures heights, and one above or below it measures widths.
    pub(super) fn plan_baseline(&self, run: &BaselineRun, at: [f64; 2]) -> Result<Plan, String> {
        let picks = &self.frame.sheet_tool.picks;
        let (view, corners) = self.baseline_view_bounds(picks)?;
        let vertical = is_beside(corners, at);
        let mut points: Vec<_> = picks
            .iter()
            .flat_map(|pick| measured_points(pick, vertical, at))
            .collect();
        let origin = run.origin.unwrap_or_else(|| points.remove(0));
        let layout = BaselineLayout {
            view,
            vertical,
            line_mm: at,
            is_set: run.is_set(),
            joins: Vec::new(),
            turned: run.turned.clone(),
        };
        Ok((layout, origin, points))
    }

    fn baseline_view_bounds(&self, picks: &[SheetPick]) -> Result<(String, [[f64; 2]; 2]), String> {
        let first = picks.first().ok_or(SELECT)?;
        let scene = self
            .active_sheet()
            .ok_or("expected a sheet in the window")?;
        let (view, corners) = first
            .view
            .and_then(|view| scene.views.get(view))
            .ok_or("expected geometry of a view")?;
        Ok((view.clone(), *corners))
    }

    pub(super) fn places_baseline(&self) -> bool {
        let run = self.frame.sheet_tool.baseline.as_ref();
        run.is_some_and(|run| run.waits_for_place() || run.waits_for_origin())
    }

    /// The dimensions as they would be at the pointer.
    pub(super) fn baseline_ghosts(&self) -> Vec<Vec<[f64; 2]>> {
        let tool = &self.frame.sheet_tool;
        let run = tool
            .baseline
            .as_ref()
            .filter(|run| run.waits_for_place() && !run.is_ordinate());
        let Some((run, at)) = run.zip(tool.pointer) else {
            return Vec::new();
        };
        let Ok((layout, origin, points)) = self.plan_baseline(run, at) else {
            return Vec::new();
        };
        let kind = ["horizontal", "vertical"][usize::from(layout.vertical)];
        let lines = self.workspace.baseline_preview(&layout, origin, &points);
        let ghost = |(ends, text)| dimension::ghost(Dimension::Linear { kind, ends }, text);
        lines.into_iter().map(ghost).collect()
    }
}

fn is_beside([low, high]: [[f64; 2]; 2], at: [f64; 2]) -> bool {
    let outside = |k: usize| (low[k] - at[k]).max(at[k] - high[k]).max(0.0);
    outside(0) >= outside(1)
}

/// The points of a selection that a dimension can measure. An edge along the measured direction
/// gives its two ends, with the lower end or the left end first. An edge across it gives the end
/// that is near the line of the dimension.
fn measured_points(pick: &SheetPick, vertical: bool, line_mm: [f64; 2]) -> Vec<[f64; 2]> {
    let Shape::Line([a, b]) = pick.shape else {
        return vec![pick.point()];
    };
    let along = usize::from(vertical);
    if (a[along] - b[along]).abs() > SAME_MM {
        return if a[along] < b[along] {
            vec![a, b]
        } else {
            vec![b, a]
        };
    }
    let is_a_near = distance(a, line_mm) <= distance(b, line_mm);
    vec![if is_a_near { a } else { b }]
}
