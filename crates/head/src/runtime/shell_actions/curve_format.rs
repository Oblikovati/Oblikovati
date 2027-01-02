// SPDX-License-Identifier: GPL-2.0-only
//! The Geometry Format window: the format of the selected sketch curves, and of the next ones
//! (#4430).

use super::requests::WireRequest;
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    types::{Color, OVERRIDE_COLOR_SOURCE, SketchEntityFormat, SketchLineType},
    wire::{METHOD_SKETCH_SET_CUSTOM_LINE_TYPE, SetSketchCustomLineTypeArgs},
};
use oblikovati_foundation::DocumentSketchId;
use oblikovati_gui::{
    GuiCurveFormatAction as Ask, GuiCurveFormatWindow, GuiLineTypeRow, GuiShellAction,
    GuiSketchLineStyle, GuiStyleVaries,
};
use oblikovati_workspace::DocumentFiles;
use std::path::Path;

const COMMAND: &str = "Sketch.Format";
/// The ribbon button. The check box runs the same command, thus each makes one undo step.
const SHOW_FORMAT: &str = "Sketch.ShowFormat";
const STANDARD_FILE: &str = "Standard line types";
/// The types that the sketch knows without a definition file.
const STANDARD_TYPES: [[&str; 2]; 6] = [
    ["CENTER", "Center ____ _ ____ _ ____"],
    ["DASHED", "Dashed __ __ __ __ __"],
    ["HIDDEN", "Hidden _ _ _ _ _ _ _"],
    ["PHANTOM", "Phantom _____ _ _ _____"],
    ["DOT", "Dot . . . . . . . ."],
    ["DASHDOT", "Dash dot __ . __ . __"],
];

/// A line type and the file that defines it; a standard type has an empty path.
#[derive(Clone)]
struct LoadedLineType {
    row: GuiLineTypeRow,
    path: String,
}

/// The definition file that the user read last.
struct DefinitionFile {
    path: String,
    rows: Vec<GuiLineTypeRow>,
}

/// An open sketch. Sketches of different documents can have the same number.
type OpenSketch = (Option<u64>, DocumentSketchId);

/// The window is open for one sketch. The loaded types stay until the user formats a sketch of a
/// different document.
#[derive(Default)]
pub(in crate::runtime) struct CurveFormatSession {
    sketch: Option<OpenSketch>,
    document: Option<u64>,
    loaded: Vec<LoadedLineType>,
    file: Option<DefinitionFile>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the window. False for each other command.
    pub(in crate::runtime) fn try_curve_format_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        let sketch = self.formatted_sketch();
        let sketch = sketch.ok_or("Geometry Format: expected an open 2D sketch, got none")?;
        if self.frame.curve_format.document != sketch.0 {
            self.frame.curve_format = CurveFormatSession::default();
            self.frame.curve_format.document = sketch.0;
        }
        self.frame.curve_format.sketch = Some(sketch);
        self.frame.curve_format.file = None;
        Ok(true)
    }

    fn formatted_sketch(&self) -> Option<OpenSketch> {
        Some((self.active_document_number(), self.active_sketch()?))
    }

    /// Close the window: the user closed it, or clicked an empty place of the sketch.
    pub(in crate::runtime) fn close_curve_format(&mut self) {
        self.frame.curve_format.sketch = None;
    }

    /// Escape without a tool closes the window, and the curves stay selected; false when the
    /// window is not open.
    pub(in crate::runtime) fn escape_curve_format(&mut self) -> bool {
        let closes =
            self.curve_format_window().is_some() && self.workspace.repl().active_tool().is_none();
        if closes {
            self.close_curve_format();
        }
        closes
    }

    /// The window ends with its sketch, thus the next edit does not start with it.
    pub(in crate::runtime) fn end_format_with_sketch(&mut self) {
        if self.frame.curve_format.sketch != self.formatted_sketch() {
            self.close_curve_format();
        }
    }

    pub(in crate::runtime) fn curve_format_window(&self) -> Option<GuiCurveFormatWindow> {
        let session = &self.frame.curve_format;
        let sketch = session.sketch?;
        if self.formatted_sketch() != Some(sketch) {
            return None;
        }
        let (style, varies) = common_style(&self.shown_formats());
        let modes = self.workspace.sketch_format_modes();
        let (file, available) = listed_types(session.file.as_ref());
        Some(GuiCurveFormatWindow {
            style,
            varies,
            shows_formats: !modes.suppress_format_overrides,
            loaded: self.loaded_type_rows(),
            file,
            available,
        })
    }

    /// The types that the user loaded, then the types that the sketch has in its document. The
    /// document keeps the name and the pattern of a type, and not its description.
    fn loaded_type_rows(&self) -> Vec<GuiLineTypeRow> {
        let loaded = self.frame.curve_format.loaded.iter();
        let mut rows: Vec<_> = loaded.map(|it| it.row.clone()).collect();
        for name in self.workspace.loaded_line_types() {
            if rows.iter().all(|row| row.name != name) {
                rows.push(GuiLineTypeRow {
                    name: name.into(),
                    description: String::new(),
                });
            }
        }
        rows
    }

    /// The formats of the selected curves; without one, the format that the next curve gets.
    fn shown_formats(&self) -> Vec<SketchEntityFormat> {
        let formats = self.workspace.selected_curve_formats();
        if formats.is_empty() {
            return vec![self.workspace.next_curve_format()];
        }
        formats
    }

    /// Use a control of the window; `None` for each other action.
    pub(in crate::runtime) fn curve_format_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        let GuiShellAction::CurveFormat(asked) = action else {
            return None;
        };
        Some(self.use_curve_format(asked))
    }

    fn use_curve_format(&mut self, asked: &Ask) -> Result<(), String> {
        match asked {
            Ask::SetColor(color) => {
                let color = color.map(override_color).unwrap_or_default();
                self.format_curves(|format| format.override_color = color.clone())
            }
            Ask::SetWeight(weight) => {
                let weight = weight.map_or(0.0, millimeters);
                self.format_curves(|format| format.line_weight = weight)
            }
            Ask::SetLineType(name) => self.set_curve_line_type(name.as_deref().unwrap_or_default()),
            Ask::ShowFormats(on) => self.show_curve_formats(*on),
            Ask::ReadLineTypes(path) => self.read_line_types(path),
            Ask::LoadLineType(name) => self.load_line_type(name),
            Ask::Close => {
                self.close_curve_format();
                Ok(())
            }
        }
    }

    fn format_curves(&mut self, change: impl Fn(&mut SketchEntityFormat)) -> Result<(), String> {
        let changed = self.workspace.format_curves(change);
        changed.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace().map(drop)
    }

    /// A type from a file brings its pattern into the sketch, in the same undo step.
    fn set_curve_line_type(&mut self, name: &str) -> Result<(), String> {
        let line_type = SketchLineType(name.to_owned().into());
        let set = |rt: &mut Self| rt.format_curves(|format| format.line_type = line_type.clone());
        let mut loaded = self.frame.curve_format.loaded.iter();
        let Some(loaded) = loaded.find(|loaded| loaded.row.name == name).cloned() else {
            return set(self);
        };
        let sketch = self.active_sketch().ok_or("line type: no open sketch")?;
        let args = SetSketchCustomLineTypeArgs {
            sketch_index: self.sketch_index(sketch)?,
            full_file_name: loaded.path,
            line_type_name: loaded.row.name,
            replace_existing: true,
        };
        let request = WireRequest::new(METHOD_SKETCH_SET_CUSTOM_LINE_TYPE, &args)?;
        self.in_one_step("Geometry Format", |rt| {
            rt.request_reply(&request)?;
            set(rt)
        })
    }

    fn show_curve_formats(&mut self, on: bool) -> Result<(), String> {
        let modes = self.workspace.sketch_format_modes();
        if modes.suppress_format_overrides == on {
            self.try_toggle_sketch_marks(SHOW_FORMAT)?;
        }
        Ok(())
    }

    fn read_line_types(&mut self, path: &str) -> Result<(), String> {
        let refused = |cause: &str| format!("line type file {path:?}: {cause}");
        let content = std::fs::read_to_string(path)
            .map_err(|cause| refused(&format!("expected a file that can be read: {cause}")))?;
        let rows: Vec<_> = self
            .workspace
            .line_types_in(&content)
            .into_iter()
            .map(|(name, description)| GuiLineTypeRow { name, description })
            .collect();
        if rows.is_empty() {
            return Err(refused("expected a definition *NAME,description, got none"));
        }
        self.frame.curve_format.file = Some(DefinitionFile {
            path: path.to_owned(),
            rows,
        });
        Ok(())
    }

    /// Take the type from the definition file. A type with the same name goes out of the list.
    fn load_line_type(&mut self, name: &str) -> Result<(), String> {
        let session = &mut self.frame.curve_format;
        let (_, rows) = listed_types(session.file.as_ref());
        let row = rows.into_iter().find(|row| row.name == name);
        let row = row.ok_or_else(|| {
            format!("line type {name:?}: expected a name from the definition file")
        })?;
        let path = session.file.as_ref().map(|file| file.path.clone());
        session.loaded.retain(|loaded| loaded.row.name != name);
        session.loaded.push(LoadedLineType {
            row,
            path: path.unwrap_or_default(),
        });
        Ok(())
    }
}

/// The name of the definition file and its types. Before the user reads a file, these are the
/// standard types.
fn listed_types(file: Option<&DefinitionFile>) -> (String, Vec<GuiLineTypeRow>) {
    if let Some(file) = file {
        let name = Path::new(&file.path).file_name();
        let name = name.map(|name| name.to_string_lossy().into_owned());
        return (name.unwrap_or_default(), file.rows.clone());
    }
    let rows = STANDARD_TYPES.map(|[name, description]| GuiLineTypeRow {
        name: name.into(),
        description: description.into(),
    });
    (STANDARD_FILE.into(), rows.into())
}

/// The style of the first format, and the parts that are different in another one.
pub(super) fn common_style(formats: &[SketchEntityFormat]) -> (GuiSketchLineStyle, GuiStyleVaries) {
    let styles: Vec<_> = formats.iter().map(style_of).collect();
    let first = styles.first().cloned().unwrap_or_default();
    let varies = GuiStyleVaries {
        color: styles.iter().any(|style| style.color != first.color),
        line_type: styles
            .iter()
            .any(|style| style.line_type != first.line_type),
        weight: styles.iter().any(|style| style.weight != first.weight),
    };
    (first, varies)
}

fn style_of(format: &SketchEntityFormat) -> GuiSketchLineStyle {
    let color = &format.override_color;
    let is_own = color.source == OVERRIDE_COLOR_SOURCE;
    GuiSketchLineStyle {
        color: is_own.then_some([color.r, color.g, color.b]),
        line_type: (!format.line_type.0.is_empty()).then(|| format.line_type.0.to_string()),
        weight: (format.line_weight > 0.0).then_some(format.line_weight as f32),
        scale: None,
    }
}

pub(super) fn override_color([r, g, b]: [u8; 3]) -> Color {
    Color {
        r,
        g,
        b,
        opacity: 1.0,
        source: OVERRIDE_COLOR_SOURCE,
    }
}

/// The list has short decimal numbers; the document must have 0.61, not the nearest binary number
/// of 32 bits.
pub(super) fn millimeters(weight: f32) -> f64 {
    (f64::from(weight) * 1000.0).round() / 1000.0
}

// The list of the test modules is at its size limit.
#[cfg(test)]
#[path = "curve_format_tests.rs"]
mod tests;
