// SPDX-License-Identifier: GPL-2.0-only
//! The Line command puts each segment into the sketch as soon as it is complete (#4430).
//!
//! Each segment is one step of Undo. The command continues at the last corner, and it keeps the
//! corners of the chain, thus Close can find the first one.

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, edited_sketch, place, tool_of},
};
use oblikovati_api::wire::CommandLineResult;
use oblikovati_command_core::PanelValue;
use oblikovati_sketch::{Sketch2D, SketchEntityId};
use oblikovati_storage::DocumentFiles;

const LINE: &str = "Sketch.Line";
/// The values of the Line command: its picks, and the corners that are in the sketch.
const POINTS: &str = "points";
const CHAIN: &str = "chain";

impl<F: DocumentFiles> Workspace<F> {
    /// Put the complete segments of the active Line command into the sketch. A refused segment
    /// changes nothing, and the command waits for its end again.
    pub(crate) fn place_line_segments(&mut self, step: CommandLineResult) -> CommandLineResult {
        let Some(values) = self.line_values().filter(|_| step.error.is_empty()) else {
            return step;
        };
        if picks(&values, POINTS).len() < 2 {
            return step;
        }
        let (mut chain, placed) = self.place_segments(&values);
        let error = self.record_line_placement(placed);
        if chain.is_empty() {
            chain = picks(&values, POINTS)[..1].to_vec();
        }
        self.continue_line(chain, CommandLineResult { error, ..step })
    }

    fn record_line_placement(&mut self, placed: Result<(), WorkspaceError>) -> String {
        match placed {
            Ok(()) => {
                self.state.repl.record_commit_message("Line");
                String::new()
            }
            Err(cause) => {
                let error = cause.to_string();
                self.state.repl.record_rejection(&error);
                error
            }
        }
    }

    /// The word Undo in the active Line command removes the last segment from the sketch. `None`
    /// when the line is another input.
    pub(crate) fn undo_line_segment(&mut self, line: &str) -> Option<CommandLineResult> {
        let values = self.line_values()?;
        let mut chain = picks(&values, CHAIN).to_vec();
        if !can_undo_line_chain(line, &chain, &values) {
            return None;
        }
        let start = self.start_as_pick(&chain[0]);
        let error = match self.state.undo_step() {
            Ok(_) => {
                self.pop_undone_corner(&mut chain, start);
                String::new()
            }
            Err(cause) => cause.to_string(),
        };
        let step = CommandLineResult {
            error,
            ..Default::default()
        };
        Some(self.continue_line(chain, step))
    }

    fn pop_undone_corner(&self, chain: &mut Vec<String>, start: Option<String>) {
        chain.pop();
        if chain.len() == 1 && !self.has_corner(&chain[0]) {
            *chain = start.into_iter().collect();
        }
    }

    fn has_corner(&self, corner: &str) -> bool {
        self.start_as_pick(corner).is_some()
    }

    /// The position of `corner`, as a pick that needs no point of the sketch.
    fn start_as_pick(&self, corner: &str) -> Option<String> {
        let id = corner.trim_start_matches('#').parse().ok()?;
        let point = self.edited_geometry()?.point(SketchEntityId(id)).ok()?;
        let [x, y] = point.position;
        Some(format!("{x} cm,{y} cm"))
    }

    fn line_values(&self) -> Option<PanelValues> {
        let tool = self.state.repl.active_tool();
        let line = tool.filter(|tool| tool.command_id() == LINE)?;
        Some(line.commit_values())
    }

    fn continue_line(&mut self, chain: Vec<String>, step: CommandLineResult) -> CommandLineResult {
        let corners = PanelValue::Selection(chain);
        let next = self.state.repl.apply_panel_edit(CHAIN, corners);
        let mut output = step.output.unwrap_or_default();
        output.extend(next.output.into_iter().flatten());
        CommandLineResult {
            output: Some(output),
            error: step.error,
            ..next
        }
    }

    /// Put the segments between the picks into the sketch, one step of Undo for each. Returns the
    /// corners of the chain, also of the segments before a refused one.
    fn place_segments(
        &mut self,
        values: &PanelValues,
    ) -> (Vec<String>, Result<(), WorkspaceError>) {
        let mut chain = picks(values, CHAIN).to_vec();
        for ends in picks(values, POINTS).windows(2) {
            let start = chain.last().unwrap_or(&ends[0]).clone();
            let mut one = values.clone();
            let segment = vec![start, ends[1].clone()];
            one.insert(POINTS.into(), PanelValue::Selection(segment));
            one.insert(CHAIN.into(), PanelValue::Selection(chain.clone()));
            if let Err(cause) = self.place_segment(&one, &mut chain) {
                return (chain, Err(cause));
            }
        }
        (chain, Ok(()))
    }

    fn place_segment(
        &mut self,
        values: &PanelValues,
        chain: &mut Vec<String>,
    ) -> Result<(), WorkspaceError> {
        let document = self
            .state
            .active_document_id()
            .ok_or_else(|| line_refuse("an active document, got none"))?;
        let tool = tool_of(LINE).ok_or_else(|| line_refuse("the command Sketch.Line"))?;
        let made = self.state.on_sketch_owner(document, |state| {
            let sketch = edited_sketch(state, document)?;
            let usual = state.sketch_settings_of(document).over_constrained_behavior;
            place(state, (document, sketch), (tool, values), usual)
        })??;
        self.append_made_corners(chain, made)
    }

    fn append_made_corners(
        &self,
        chain: &mut Vec<String>,
        made: Vec<u64>,
    ) -> Result<(), WorkspaceError> {
        let sketch = self
            .edited_geometry()
            .ok_or_else(|| line_refuse("an open sketch, got none"))?;
        for segment in made.into_iter().map(SketchEntityId) {
            add_corner(chain, sketch, segment)
                .ok_or_else(|| line_refuse(&format!("a line or an arc, got entity {segment:?}")))?;
        }
        Ok(())
    }
}

fn can_undo_line_chain(line: &str, chain: &[String], values: &PanelValues) -> bool {
    line.trim().eq_ignore_ascii_case("undo") && chain.len() >= 2 && picks(values, POINTS).len() <= 1
}

fn line_refuse(text: &str) -> WorkspaceError {
    WorkspaceError::Invalid(format!("line: expected {text}"))
}

/// Add the end of `segment` to the chain, and also its start when the chain is new.
fn add_corner(chain: &mut Vec<String>, sketch: &Sketch2D, segment: SketchEntityId) -> Option<()> {
    let line = sketch.line(segment).map(|line| line.endpoints);
    let ends = line.or_else(|_| sketch.arc(segment).map(|arc| [arc.start, arc.end]));
    let [start, end] = ends.ok()?.map(|corner| format!("#{}", corner.0));
    if chain.is_empty() {
        chain.push(start.clone());
    }
    // An arc has its own direction, thus it can end at the last corner.
    let next = if chain.last() == Some(&end) {
        start
    } else {
        end
    };
    chain.push(next);
    Some(())
}

fn picks<'a>(values: &'a PanelValues, id: &str) -> &'a [String] {
    match values.get(id) {
        Some(PanelValue::Selection(picks)) => picks,
        _ => &[],
    }
}
