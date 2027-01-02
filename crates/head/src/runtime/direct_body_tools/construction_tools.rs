// SPDX-License-Identifier: GPL-2.0-only
//! Construction Plane and Construction Point: they make work features at the places that the user
//! clicks or types, and they go on until Escape or another command (#4405).

mod frames;
pub(in crate::runtime) mod names;
mod places;

use super::{
    construction_vector::typed_place,
    object_pivot::{in_part, in_plane, reset_button, toggle},
};
use crate::runtime::{
    DesktopRuntime, shell_actions::requests::WireRequest, view_tools::TypedNumbers,
};
use frames::{COLLINEAR, Frame, Place};
use names::Naming;
use oblikovati_api::{
    types::{
        WORK_PLANE_FIXED, WORK_PLANE_SLICE, WORK_PLANE_VIEW, WORK_POINT_POSITION, WorkPlaneKind,
    },
    wire::{
        CreateWorkPlaneArgs, CreateWorkPointArgs, METHOD_WORK_PLANES_CREATE,
        METHOD_WORK_POINTS_CREATE,
    },
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::DocumentFiles;

pub(super) const SHOW_NAME: &str = "Show Name";
const CREATION: &str = "Creation type";
const RESET: &str = "Reset";
const POINT_PROMPT: &str = "Select object / Use mouse or enter the point position (x,y,z) (ABS):";

struct Tool {
    command: &'static str,
    name: &'static str,
    prefix: &'static str,
    makes_plane: bool,
}

const TOOLS: [Tool; 2] = [
    Tool {
        command: "Surface.ConstructionPlane",
        name: "Construction Plane",
        prefix: "cplane#",
        makes_plane: true,
    },
    Tool {
        command: "Surface.ConstructionPoint",
        name: "Construction Point",
        prefix: "cpoint#",
        makes_plane: false,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Creation {
    View,
    Slice,
    ThreePoints,
    Geometry,
    World,
}

impl Creation {
    const ALL: [Self; 5] = [
        Self::View,
        Self::Slice,
        Self::ThreePoints,
        Self::Geometry,
        Self::World,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::View => "View",
            Self::Slice => "Slice",
            Self::ThreePoints => "3 Pt",
            Self::Geometry => "Geom",
            Self::World => "World",
        }
    }

    /// The kind that the plane keeps in the file.
    const fn kind(self) -> WorkPlaneKind {
        match self {
            Self::View => WORK_PLANE_VIEW,
            Self::Slice => WORK_PLANE_SLICE,
            Self::ThreePoints | Self::Geometry | Self::World => WORK_PLANE_FIXED,
        }
    }

    const fn prompt(self, points: usize) -> &'static str {
        match (self, points) {
            (Self::View, _) => "Click or enter the origin (X Y Z) (ABS):",
            (Self::Slice, 0) => "Drag a line, or enter its start (X Y Z) (ABS):",
            (Self::Slice, _) => "Enter the end of the line (X Y Z) (ABS):",
            (Self::ThreePoints, 0) => "Click or enter the origin (X Y Z) (ABS):",
            (Self::ThreePoints, 1) => "Click or enter a point on the X axis (X Y Z) (ABS):",
            (Self::ThreePoints, _) => "Click or enter a point in the plane (X Y Z) (ABS):",
            (Self::Geometry, _) => "Pick a point on a surface, a planar curve or a plane.",
            (Self::World, _) => "Press OK to make a plane at the origin.",
        }
    }
}

/// What the next point goes on. Control gives a curve, and Alt gives a surface (#4430).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Snap {
    #[default]
    Free,
    Curve,
    Surface,
}

/// The running tool, and the choices in its panel.
pub(in crate::runtime) struct ConstructionTool {
    run: Option<(&'static Tool, DocumentId)>,
    shows_name: bool,
    creation: Creation,
    snap: Snap,
    /// The places in cm for the next object.
    points: Vec<Place>,
    /// The last place, from which a relative entry goes.
    last: Option<Place>,
    /// Where the left button started the line of a slice.
    pressed: Option<[i32; 2]>,
    /// The plane at the origin is made, thus OK does not make a second one.
    has_world: bool,
}

impl Default for ConstructionTool {
    fn default() -> Self {
        Self {
            run: None,
            shows_name: false,
            creation: Creation::View,
            snap: Snap::Free,
            points: Vec::new(),
            last: None,
            pressed: None,
            has_world: false,
        }
    }
}

impl ConstructionTool {
    fn of(tool: &'static Tool, document: DocumentId) -> Self {
        Self {
            run: Some((tool, document)),
            shows_name: tool.makes_plane,
            ..Self::default()
        }
    }

    pub(in crate::runtime) fn stop(&mut self) {
        *self = Self::default();
    }

    pub(in crate::runtime) fn is_running(&self) -> bool {
        self.run.is_some()
    }

    pub(in crate::runtime) fn typed(&self, line: &str) -> Option<TypedNumbers> {
        self.run.and_then(|_| TypedNumbers::read(line))
    }

    fn prompt(&self, tool: &Tool) -> String {
        let text = match tool.makes_plane {
            true => self.creation.prompt(self.points.len()),
            false => POINT_PROMPT,
        };
        format!("{}: {text}", tool.name)
    }

    /// Take one edit of the panel; `false` for a field that is not in it.
    fn edit(&mut self, name: &str, value: &PanelValue) -> bool {
        match value {
            _ if name == RESET => {
                if let Some((tool, document)) = self.run {
                    *self = Self::of(tool, document);
                }
            }
            PanelValue::Toggle(is_on) if name == SHOW_NAME => self.shows_name = *is_on,
            PanelValue::Choice(label) if name == CREATION => return self.choose(label),
            _ => return false,
        }
        true
    }

    fn choose(&mut self, label: &str) -> bool {
        let mut all = Creation::ALL.into_iter();
        let Some(creation) = all.find(|creation| creation.label() == label) else {
            return false;
        };
        self.creation = creation;
        self.points.clear();
        self.pressed = None;
        self.has_world = false;
        true
    }

    fn panel(&self, tool: &Tool) -> PropertyPanelSpec {
        let title = format!("{} Options", tool.name);
        let mut controls = vec![toggle(SHOW_NAME, self.shows_name)];
        if tool.makes_plane {
            controls.push(PanelControlSpec::EnumChoice {
                id: CREATION.into(),
                label: CREATION.into(),
                options: Creation::ALL.map(|it| it.label().into()).into(),
                selected: self.creation.label().into(),
                radio: true,
            });
        }
        controls.push(reset_button());
        one_section([tool.command, "construction"], title, controls)
    }
}

/// A panel with one section, which has the title of the panel.
pub(super) fn one_section(
    [command, section]: [&str; 2],
    title: String,
    controls: Vec<PanelControlSpec>,
) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(command, title.clone());
    panel.sections = vec![PanelSection {
        id: section.into(),
        title,
        collapsed: false,
        controls,
    }];
    panel
}

fn plane_request(creation: Creation, [origin, x, y]: Frame) -> Result<WireRequest, String> {
    let args = CreateWorkPlaneArgs {
        kind: creation.kind().0.into(),
        origin: Some(origin.to_vec()),
        x_axis: Some(x.to_vec()),
        y_axis: Some(y.to_vec()),
        ..Default::default()
    };
    WireRequest::new(METHOD_WORK_PLANES_CREATE, &args)
}

fn point_request(at: Place) -> Result<WireRequest, String> {
    let args = CreateWorkPointArgs {
        kind: WORK_POINT_POSITION.0.into(),
        at: Some(at.to_vec()),
        ..Default::default()
    };
    WireRequest::new(METHOD_WORK_POINTS_CREATE, &args)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command, or when the front
    /// document is no part.
    pub(in crate::runtime) fn try_construction_tool_command(&mut self, command: &str) -> bool {
        let front = self.workspace.active_document();
        let part = front.filter(|document| document.as_part().is_some());
        let part = part.map(|document| document.id());
        let tool = TOOLS.iter().find(|tool| tool.command == command);
        let Some((tool, part)) = tool.zip(part) else {
            return false;
        };
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.construction_tool = ConstructionTool::of(tool, part);
        self.status_message = self.frame.construction_tool.prompt(tool);
        let panel = self.frame.construction_tool.panel(tool);
        self.shell.open_property_panel(panel);
        true
    }

    fn open_construction_tool(&self) -> Option<&'static Tool> {
        let (tool, _) = self.frame.construction_tool.run?;
        let spec = self.shell.property_panel().active_spec()?;
        (spec.command_id == tool.command).then_some(tool)
    }

    pub(in crate::runtime) fn construction_panel_is_open(&self) -> bool {
        self.open_construction_tool().is_some()
    }

    /// `false` when another panel is open.
    pub(in crate::runtime) fn edit_construction_panel(
        &mut self,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        let Some(tool) = self.open_construction_tool() else {
            return false;
        };
        let is_known = self.frame.construction_tool.edit(field, value);
        if is_known {
            let panel = self.frame.construction_tool.panel(tool);
            self.shell.update_property_panel(panel);
            self.status_message = self.frame.construction_tool.prompt(tool);
        }
        is_known
    }

    /// Each click and each typed line already made its object, thus OK only ends the tool. The
    /// plane at the origin has no click.
    pub(in crate::runtime) fn commit_construction_panel(&mut self, keep_open: bool) -> bool {
        let Some(tool) = self.open_construction_tool() else {
            return false;
        };
        let state = &self.frame.construction_tool;
        let is_due = tool.makes_plane && state.creation == Creation::World && !state.has_world;
        let done = match is_due {
            true => self.make_world_plane(),
            false => Ok(()),
        };
        match done {
            Err(reason) => self.status_message = format!("{}: {reason}", tool.name),
            Ok(()) if keep_open => {}
            Ok(()) => {
                self.shell.close_property_panel();
                self.frame.construction_tool.stop();
            }
        }
        true
    }

    fn make_world_plane(&mut self) -> Result<(), String> {
        let frame = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        self.place_construction(&plane_request(Creation::World, frame)?)?;
        self.frame.construction_tool.has_world = true;
        Ok(())
    }

    pub(in crate::runtime) fn end_construction_tool(&mut self) -> bool {
        let runs = self.frame.construction_tool.is_running();
        if runs {
            self.frame.construction_tool.stop();
            self.status_message = "Ready".into();
        }
        runs
    }

    /// The numbers are in mm along the axes of the active construction plane.
    pub(in crate::runtime) fn type_in_construction_tool(
        &mut self,
        typed: &TypedNumbers,
    ) -> Result<(), String> {
        let plane = self.working_plane();
        let last = self.frame.construction_tool.last;
        let last = last.map(|last| in_plane(last, plane.as_ref()));
        let place = typed_place(typed, last)?;
        self.take_place(in_part(place, plane.as_ref()))
    }

    /// A place is the object itself, or one of the places that its plane needs.
    fn take_place(&mut self, place: Place) -> Result<(), String> {
        let (tool, _) = self.frame.construction_tool.run.ok_or("expected a tool")?;
        let request = match self.frame.construction_tool.creation {
            _ if !tool.makes_plane => point_request(place).map(Some),
            Creation::View => {
                let [right, up] = self.view_directions()?;
                plane_request(Creation::View, [place, right, up]).map(Some)
            }
            Creation::Slice => self.take_slice_end(place),
            Creation::ThreePoints => self.take_corner(place),
            other => Err(other.prompt(0).into()),
        }?;
        self.frame.construction_tool.last = Some(place);
        if let Some(request) = request {
            return self.place_construction(&request);
        }
        self.status_message = self.frame.construction_tool.prompt(tool);
        Ok(())
    }

    fn take_slice_end(&mut self, end: Place) -> Result<Option<WireRequest>, String> {
        match self.frame.construction_tool.points.pop() {
            Some(start) => self.slice_request([start, end]).map(Some),
            None => {
                self.frame.construction_tool.points.push(end);
                Ok(None)
            }
        }
    }

    /// A refused place leaves the earlier places, thus the user can pick a better one.
    fn take_corner(&mut self, place: Place) -> Result<Option<WireRequest>, String> {
        let points = &mut self.frame.construction_tool.points;
        match points.as_slice() {
            [] => points.push(place),
            [origin] => {
                let is_same = oblikovati_foundation::Vec3::dist(*origin, place) <= SAME_CM;
                if is_same {
                    return Err(COLLINEAR.into());
                }
                points.push(place);
            }
            [origin, on_x, ..] => {
                let frame = frames::of_three_points([*origin, *on_x, place]);
                return plane_request(Creation::ThreePoints, frame.ok_or(COLLINEAR)?).map(Some);
            }
        }
        Ok(None)
    }

    fn place_construction(&mut self, request: &WireRequest) -> Result<(), String> {
        let (tool, _) = self.frame.construction_tool.run.ok_or("expected a tool")?;
        let naming = Naming {
            prefix: Some(tool.prefix),
            is_shown: self.frame.construction_tool.shows_name,
        };
        let name = self.create_named(tool.name, request, &naming)?;
        self.frame.construction_tool.points.clear();
        let prompt = self.frame.construction_tool.prompt(tool);
        self.status_message = format!("{name} is made. {prompt}");
        Ok(())
    }
}

/// Two places in cm that are nearer are the same place.
const SAME_CM: f64 = 1e-6; // tol:weld

#[cfg(test)]
#[path = "construction_tools_tests.rs"]
mod tests;
