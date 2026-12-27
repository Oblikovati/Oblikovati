// SPDX-License-Identifier: GPL-2.0-only
//! Place Component: the user chooses a file, and each click in the view places one component
//! (#4433). The preview is a drawing only; the assembly changes at the click.

use crate::runtime::DesktopRuntime;
use oblikovati_api::{types::Matrix, wire::*};
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_gui::{GuiCommandState, GuiPlacementAction};
use oblikovati_workspace::DocumentFiles;

const PREVIEW_COLOR: [f32; 4] = [0.35, 0.8, 0.95, 1.0];
/// The window draws each line in each frame. A larger component shows only its box.
const MOST_PREVIEW_LINES: usize = 4_000;

type Segments = Vec<[[f64; 3]; 2]>;
/// The rows of a rotation in steps of 90 degrees, thus each number is exact.
type Turn = [[f64; 3]; 3];

/// Where the Place Component command is.
#[derive(Default)]
pub(in crate::runtime) enum Placement {
    #[default]
    Idle,
    Choosing,
    Placing(Box<WaitingComponent>),
}

/// The component that follows the cursor.
pub(in crate::runtime) struct WaitingComponent {
    assembly: DocumentId,
    document: DocumentId,
    name: String,
    outline: Segments,
    turn: Turn,
    /// The command opened the file, and no component uses it yet.
    unused: bool,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn try_place_command(&mut self, command: &str) -> Result<bool, String> {
        if command != "Assembly.Place" {
            return Ok(false);
        }
        if !self.is_active_kind(DocumentKind::Assembly) {
            return Err(format!("{command}: expected an open assembly in front"));
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.placement = Placement::Choosing;
        self.status_message = "Place Component".into();
        Ok(true)
    }

    pub(in crate::runtime) fn placement_action(&mut self, action: &GuiPlacementAction) {
        let done = match action {
            GuiPlacementAction::File(path) => self.start_placement(path),
            GuiPlacementAction::Turn(axis) => self.turn_component(*axis),
            GuiPlacementAction::GroundAtOrigin => self.place_grounded(),
            GuiPlacementAction::End => {
                self.escape_placement();
                Ok(())
            }
        };
        if let Err(reason) = done {
            self.status_message = reason;
        }
    }

    fn start_placement(&mut self, path: &str) -> Result<(), String> {
        let assembly = self
            .workspace
            .active_document_id()
            .ok_or_else(|| format!("place {path:?}: expected an assembly"))?;
        let before: Vec<_> = self.workspace.documents().keys().copied().collect();
        let (document, name, outline) = self.open_placement_document(path)?;
        self.status_message = placement_prompt(&name);
        let waiting = WaitingComponent::new(
            assembly,
            document,
            name,
            outline,
            !before.contains(&document),
        );
        self.frame.placement = Placement::Placing(Box::new(waiting));
        Ok(())
    }

    fn open_placement_document(
        &mut self,
        path: &str,
    ) -> Result<(DocumentId, String, Segments), String> {
        let document = self
            .workspace
            .open_component_file(path)
            .map_err(|cause| cause.to_string())?;
        let outline = self
            .workspace
            .document_outline(document)
            .map_err(|cause| cause.to_string())?;
        let name = component_stem(path).unwrap_or_else(|| {
            self.workspace
                .document(document)
                .map_or_else(String::new, |it| it.display_name().to_owned())
        });
        Ok((document, name, preview_lines(outline)))
    }

    /// The component that waits for a click in the assembly in front.
    fn waiting_component(&self) -> Option<&WaitingComponent> {
        let Placement::Placing(waiting) = &self.frame.placement else {
            return None;
        };
        let in_front = self.workspace.active_document_id() == Some(waiting.assembly);
        in_front.then_some(waiting)
    }

    pub(in crate::runtime) fn places_component(&self) -> bool {
        self.waiting_component().is_some()
    }

    fn turn_component(&mut self, axis: u8) -> Result<(), String> {
        let Placement::Placing(waiting) = &mut self.frame.placement else {
            return Err(format!(
                "turn about axis {axis}: expected a component to place"
            ));
        };
        waiting.turn = turned(waiting.turn, axis)?;
        Ok(())
    }

    pub(in crate::runtime) fn place_component_at(&mut self, pixel: [i32; 2]) -> Result<(), String> {
        let place = self.point_beside(pixel, self.current_camera.target)?;
        self.place_waiting(place).map(drop)
    }

    fn place_grounded(&mut self) -> Result<(), String> {
        self.as_one_step("Place Component", |runtime| {
            let id = runtime.place_waiting([0.0; 3])?;
            let args = GroundOccurrenceArgs { id, grounded: true };
            runtime
                .call_assembly_wire(METHOD_ASSEMBLY_GROUND, &args)
                .map(drop)
        })
    }

    /// Place one component; the command stays active for the next one.
    fn place_waiting(&mut self, place: [f64; 3]) -> Result<u64, String> {
        let waiting = self
            .waiting_component()
            .ok_or("place: expected a component that follows the cursor")?;
        let (document, turn, stem) = (waiting.document, waiting.turn, waiting.name.clone());
        let name = next_occurrence_name(&stem, &self.placed_components()?)?;
        let args = PlaceOccurrenceArgs {
            document: document.raw(),
            name,
            transform: placed_at(turn, place),
        };
        let placed: OccurrenceResult = self.assembly_reply(METHOD_ASSEMBLY_PLACE, &args)?;
        if let Placement::Placing(waiting) = &mut self.frame.placement {
            waiting.unused = false;
        }
        self.status_message = placement_prompt(&stem);
        Ok(placed.occurrence.id)
    }

    /// End the command; false when it was not active. The placed components stay.
    pub(in crate::runtime) fn escape_placement(&mut self) -> bool {
        let Some(closed) = self.leave_placement() else {
            return false;
        };
        self.status_message = closed.err().unwrap_or_else(|| "Ready".into());
        true
    }

    /// Another command ends the placement, and it writes its own status.
    pub(in crate::runtime) fn report_closed_placement(&mut self) {
        if let Some(Err(reason)) = self.leave_placement() {
            self.status_message = reason;
        }
    }

    fn leave_placement(&mut self) -> Option<Result<(), String>> {
        match std::mem::take(&mut self.frame.placement) {
            Placement::Idle => None,
            Placement::Placing(waiting) if waiting.unused => {
                let closed = self.workspace.close_document(waiting.document, true);
                Some(closed.map(drop).map_err(|cause| cause.to_string()))
            }
            _ => Some(Ok(())),
        }
    }

    pub(in crate::runtime) fn apply_placement(&self, commands: &mut GuiCommandState) {
        commands.choosing_component = matches!(self.frame.placement, Placement::Choosing);
        let (Some(waiting), Some(cursor)) = (self.waiting_component(), self.sketch_cursor()) else {
            return;
        };
        let Ok(place) = self.point_beside(cursor, self.current_camera.target) else {
            return;
        };
        let at = placed_at(waiting.turn, place);
        self.push_placement_outline(commands, &waiting.outline, &at);
    }

    fn push_placement_outline(
        &self,
        commands: &mut GuiCommandState,
        outline: &Segments,
        at: &Matrix,
    ) {
        let extent = self.frame.pick.extent.unwrap_or_default();
        let pixel = |p| self.current_camera.model_pixel(moved(at, p), extent).ok()?;
        for [from, to] in outline {
            if let (Some(from), Some(to)) = (pixel(*from), pixel(*to)) {
                commands
                    .gizmo_lines
                    .push((vec![from, to], PREVIEW_COLOR, String::new()));
            }
        }
    }
}

impl WaitingComponent {
    fn new(
        assembly: DocumentId,
        document: DocumentId,
        name: String,
        outline: Segments,
        unused: bool,
    ) -> Self {
        Self {
            assembly,
            document,
            name,
            outline,
            turn: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            unused,
        }
    }
}

fn component_stem(path: &str) -> Option<String> {
    if path.starts_with("doc:") {
        return None;
    }
    std::path::Path::new(path)
        .file_stem()
        .and_then(std::ffi::OsStr::to_str)
        .map(str::trim)
        .filter(|stem| !stem.is_empty())
        .map(str::to_owned)
}

fn next_occurrence_name(stem: &str, taken: &[OccurrenceInfo]) -> Result<String, String> {
    (1_u64..)
        .map(|number| format!("{stem}:{number}"))
        .find(|name| taken.iter().all(|row| row.name != *name))
        .ok_or_else(|| format!("place {stem:?}: expected a free name"))
}

fn placement_prompt(name: &str) -> String {
    format!("Click to place {name}")
}

/// A turn by 90 degrees about X (0), Y (1), or Z (2) of the assembly.
fn turned(turn: Turn, axis: u8) -> Result<Turn, String> {
    if axis > 2 {
        return Err(format!("turn about axis {axis}: expected 0, 1, or 2"));
    }
    let next = usize::from(axis + 1) % 3;
    let last = usize::from(axis + 2) % 3;
    let mut rows = turn;
    // The subtraction keeps a zero positive.
    rows[next] = turn[last].map(|cell| 0.0 - cell);
    rows[last] = turn[next];
    Ok(rows)
}

fn placed_at(turn: Turn, place: [f64; 3]) -> Matrix {
    let mut cells = [0.0; 16];
    for (row, (axes, at)) in turn.into_iter().zip(place).enumerate() {
        cells[row * 4..row * 4 + 3].copy_from_slice(&axes);
        cells[row * 4 + 3] = at;
    }
    cells[15] = 1.0;
    Matrix { cells }
}

fn moved(at: &Matrix, [x, y, z]: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|row| {
        let cells = &at.cells[row * 4..row * 4 + 4];
        cells[0] * x + cells[1] * y + cells[2] * z + cells[3]
    })
}

pub(in crate::runtime) fn preview_lines(outline: Segments) -> Segments {
    if outline.len() <= MOST_PREVIEW_LINES {
        return outline;
    }
    let points = outline.iter().flatten();
    let start = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    let bounds = points.fold(start, |[low, high], point| {
        [
            std::array::from_fn(|i| low[i].min(point[i])),
            std::array::from_fn(|i| high[i].max(point[i])),
        ]
    });
    box_edges(bounds)
}

/// The twelve edges: from each corner along each axis where the corner is at the low end.
fn box_edges(bounds: [[f64; 3]; 2]) -> Segments {
    let corner = |bits: usize| std::array::from_fn(|axis| bounds[bits >> axis & 1][axis]);
    let mut edges = Segments::new();
    for bits in 0..8 {
        let free = (0..3).filter(|axis| bits >> axis & 1 == 0);
        edges.extend(free.map(|axis| [corner(bits), corner(bits | 1 << axis)]));
    }
    edges
}
