// SPDX-License-Identifier: GPL-2.0-only

//! The Measure command: clicks in the open sketch give a report in a panel (#4430).

use crate::runtime::DesktopRuntime;
use oblikovati_gui::{GuiCommandState, GuiMeasureChoice, GuiMeasurePanel};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "Inspect.Measure";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Start Measure in the open 2D sketch, or on the model without such a sketch. False for each
    /// other command.
    pub(in crate::runtime) fn try_start_measure(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        if self.active_sketch_index().is_none() {
            return self.start_model_measure().map(|()| true);
        }
        if self.workspace.repl().active_tool().is_some() {
            self.escape_active_interaction();
        }
        let started = self.workspace.start_sketch_measure();
        started.map_err(|cause| cause.to_string())?;
        // Measure has no tool panel; a menu that was open would come back after it.
        self.frame.viewport_menu.close();
        self.status_message = "Measure: select a point or a curve".into();
        self.refresh_measure_report();
        Ok(true)
    }

    /// Give a click in the open sketch to Measure; false when it does not run.
    pub(in crate::runtime) fn measure_click(&mut self, position: [i32; 2]) -> bool {
        if !self.workspace.sketch_measure_runs() {
            return false;
        }
        match self.sketch_position(position) {
            Ok((point, radius)) => self.measure_sketch_place(point, radius),
            Err(reason) => self.status_message = reason,
        }
        true
    }

    fn measure_sketch_place(&mut self, point: [f64; 2], radius: f64) {
        match self.workspace.pick_for_sketch_measure(point, radius) {
            Ok(_) => self.refresh_measure_report(),
            Err(cause) => self.status_message = cause.to_string(),
        }
    }

    /// Read the report again after a pick or after a change of the document.
    pub(in crate::runtime) fn refresh_measure_report(&mut self) {
        self.frame.measure_rows = match self.workspace.sketch_measure_report() {
            Ok(rows) => rows,
            Err(cause) => {
                // An undo can remove a picked item. The report must not show its old sizes.
                self.workspace.clear_sketch_measure();
                self.status_message = format!("Measure: {cause}");
                Vec::new()
            }
        };
        self.report_measured_items();
    }

    /// Escape and the button Done end Measure; false when it does not run.
    pub(in crate::runtime) fn end_measure(&mut self) -> bool {
        self.frame.measure_rows.clear();
        let on_model = self.frame.model_measure.take().is_some();
        self.workspace.end_sketch_measure() || on_model
    }

    pub(super) fn use_measure_panel(&mut self, choice: GuiMeasureChoice) -> Result<(), String> {
        match choice {
            GuiMeasureChoice::ClearSelections => {
                self.workspace.clear_sketch_measure();
                if self.frame.model_measure.is_some() {
                    self.clear_model_items();
                }
            }
            GuiMeasureChoice::Done => drop(self.end_measure()),
        }
        self.status_message = "Ready".into();
        self.refresh_measure_report();
        Ok(())
    }

    pub(in crate::runtime) fn apply_measure(&self, commands: &mut GuiCommandState) {
        let runs = self.workspace.sketch_measure_runs();
        let in_sketch = runs.then(|| GuiMeasurePanel {
            rows: self.frame.measure_rows.clone(),
            on_model: false,
        });
        commands.measure_panel = in_sketch.or_else(|| {
            let rows = self.measured_rows()?;
            Some(GuiMeasurePanel {
                rows,
                on_model: true,
            })
        });
    }
}
