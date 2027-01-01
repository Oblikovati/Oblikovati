// SPDX-License-Identifier: GPL-2.0-only
//! Canvas Lister: each canvas with its visibility and the state of its file (#4405).
//!
//! The panel keeps the states. It reads the files only when it opens, on Refresh, and after Reload.

use super::{Canvas, DesktopRuntime, WireRequest, sketch_property};
use crate::runtime::object_looks;
use oblikovati_api::wire::{METHOD_SKETCH_EDIT, SketchArgs};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "View.CanvasLister";
const TITLE: &str = "Canvas Lister";
const REFRESH: &str = "Refresh";
const RELOAD: &str = "reload/";
const EMPTY: &str = "No canvases to display";

/// The state of the files of one canvas. The last one needs the user first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum CanvasFiles {
    Kept,
    Linked,
    Outdated,
    Missing,
}

impl CanvasFiles {
    fn text(self) -> &'static str {
        match self {
            Self::Kept => "Kept in the document",
            Self::Linked => "Linked file",
            Self::Outdated => "File out-of-date",
            Self::Missing => "File missing",
        }
    }
}

fn note(id: String, text: String) -> PanelControlSpec {
    PanelControlSpec::Note { id, text }
}

fn button(id: String, label: String) -> PanelControlSpec {
    PanelControlSpec::Button {
        id,
        label,
        enabled: true,
    }
}

fn rows_of(canvas: &Canvas, state: CanvasFiles) -> Vec<PanelControlSpec> {
    let key = canvas.sketch.0;
    let mut rows = vec![
        PanelControlSpec::Toggle {
            id: key.to_string(),
            label: format!("Show {}", canvas.name),
            checked: canvas.visible,
        },
        note(format!("state/{key}"), state.text().into()),
    ];
    if state == CanvasFiles::Outdated {
        rows.push(button(
            format!("{RELOAD}{key}"),
            format!("Reload {}", canvas.name),
        ));
    }
    rows
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_canvas_lister(&mut self) -> Result<(), String> {
        let panel = self.canvas_lister()?;
        self.open_canvas_panel(panel)
    }

    fn canvas_lister(&mut self) -> Result<PropertyPanelSpec, String> {
        let states = self.canvas_file_states()?;
        let canvases = self.canvases();
        let mut controls = Vec::new();
        for canvas in &canvases {
            let own = states
                .iter()
                .filter(|(sketch, _)| *sketch == canvas.sketch.0);
            let worst = own.map(|(_, state)| *state).max();
            controls.extend(rows_of(canvas, worst.unwrap_or(CanvasFiles::Kept)));
        }
        if canvases.is_empty() {
            controls.push(note("empty".into(), EMPTY.into()));
        }
        controls.push(button(REFRESH.into(), REFRESH.into()));
        Ok(object_looks::options_panel([COMMAND, TITLE], controls))
    }

    /// The state of each linked image with the number of its sketch. This reads the files.
    fn canvas_file_states(&mut self) -> Result<Vec<(u64, CanvasFiles)>, String> {
        let states = self.workspace.linked_picture_states();
        let states = states.map_err(|cause| cause.to_string())?.into_iter();
        let states = states.map(|((sketch, _), state)| {
            let state = match () {
                _ if state.is_missing() => CanvasFiles::Missing,
                _ if state.is_outdated() => CanvasFiles::Outdated,
                _ => CanvasFiles::Linked,
            };
            (sketch.0, state)
        });
        Ok(states.collect())
    }

    /// Give a button to the open list; `false` for the check boxes, which wait for OK.
    pub(in crate::runtime) fn edit_canvas_lister(&mut self, field: &str) -> bool {
        let spec = self.shell.property_panel().active_spec();
        if spec.is_none_or(|spec| spec.command_id != COMMAND) {
            return false;
        }
        let reloaded = match field.strip_prefix(RELOAD) {
            Some(key) => self.reload_canvas(key),
            None if field == REFRESH => Ok(()),
            None => return false,
        };
        match reloaded.and_then(|()| self.canvas_lister()) {
            Ok(panel) => self.shell.update_property_panel(panel),
            Err(cause) => self.status_message = cause,
        }
        true
    }

    /// Keep the content that the files of the canvas have now. Only an open sketch can change.
    fn reload_canvas(&mut self, key: &str) -> Result<(), String> {
        let canvases = self.canvases().into_iter();
        let mut canvases = canvases.filter(|it| it.sketch.0.to_string() == key);
        let canvas = canvases
            .next()
            .ok_or_else(|| format!("{TITLE} {key:?}: expected a canvas of the part"))?;
        let images = self.workspace.sketch_images().into_iter();
        let own = images.filter(|(of, image)| of.0 == canvas.sketch.0 && image.linked);
        let own: Vec<u64> = own.map(|(_, image)| image.id.0).collect();
        self.in_one_step("Reload Canvas", |rt| {
            rt.open_canvas_sketch(canvas.index)?;
            for image in own {
                let updated = rt.workspace.update_linked_image(image);
                updated.map_err(|cause| cause.to_string())?;
            }
            rt.leave_edited_sketch()
        })
    }

    fn open_canvas_sketch(&mut self, sketch_index: i64) -> Result<(), String> {
        let args = SketchArgs { sketch_index };
        let request = WireRequest::new(METHOD_SKETCH_EDIT, &args)?;
        self.request_reply(&request).map(drop)
    }

    /// Show and hide the canvases as their check boxes tell, in one undo step.
    pub(super) fn show_listed_canvases(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let canvases = self.canvases().into_iter();
        let wanted = canvases.map(|canvas| {
            let is_shown = object_looks::is_checked(panel, &canvas.sketch.0.to_string());
            (canvas, is_shown)
        });
        let changed = wanted.filter(|(canvas, is_shown)| canvas.visible != *is_shown);
        let requests = changed
            .map(|(canvas, is_shown)| {
                sketch_property(canvas.index, "visible", is_shown.to_string())
            })
            .collect::<Result<Vec<_>, _>>()?;
        if requests.is_empty() {
            return Ok(());
        }
        self.run_as_one_step(TITLE, &requests)
    }
}
