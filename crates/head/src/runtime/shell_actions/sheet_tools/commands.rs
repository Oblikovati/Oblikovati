// SPDX-License-Identifier: GPL-2.0-only
//! The drawing commands that collect clicks on the sheet and then make one call of the API.

use super::{
    dimension,
    pick::{Need, Shape, SheetPick},
};
use crate::runtime::shell_actions::requests::WireRequest;
use oblikovati_api::wire::{
    AddChamferNoteArgs, AddDimensionSetArgs, AddHoleNotesArgs, AddHoleTableArgs, AddPartsListArgs,
    AddRevisionTableArgs, AddViewCropArgs, AlignViewArgs,
    METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE, METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES,
    METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE, METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST,
    METHOD_DRAWING_ANNOTATIONS_ADD_REV_TABLE, METHOD_DRAWING_DIMENSIONS_ADD_CHAIN,
    METHOD_DRAWING_VIEWS_ADD_CROP, METHOD_DRAWING_VIEWS_ALIGN, RevisionTableRow,
};
use oblikovati_foundation::{PlanarCurve, SheetScene};

pub(super) const GENERAL_DIMENSION: &str = "Drawing.GeneralDimension";

pub(super) struct SheetCommand {
    pub(super) id: &'static str,
    /// What each click selects, with the prompt for it.
    pub(super) steps: &'static [(Need, &'static str)],
    /// The last step takes clicks until the user presses Enter.
    pub(super) repeats: bool,
    /// The command starts again after its result, until the user presses Escape.
    pub(super) stays: bool,
    pub(super) request: fn(&Picked<'_>) -> Result<WireRequest, String>,
}

/// The revision of a sheet that has none yet.
const FIRST_REVISION: &str = "1";

const SET_STEPS: &[(Need, &str)] = &[
    (Need::Point, "Select the origin point of the dimensions"),
    (
        Need::Point,
        "Select the next point, or press Enter to finish",
    ),
];
const PLACE_STEP: &[(Need, &str)] = &[(Need::Place, "Click a location on the sheet")];

const fn point_set(
    id: &'static str,
    request: fn(&Picked<'_>) -> Result<WireRequest, String>,
) -> SheetCommand {
    SheetCommand {
        id,
        steps: SET_STEPS,
        repeats: true,
        stays: true,
        request,
    }
}

const fn one_shot(
    id: &'static str,
    steps: &'static [(Need, &'static str)],
    request: fn(&Picked<'_>) -> Result<WireRequest, String>,
) -> SheetCommand {
    SheetCommand {
        id,
        steps,
        repeats: false,
        stays: false,
        request,
    }
}

/// The commands that bring a view in line in one way.
pub(super) const ALIGN_VIEW: &str = "Drawing.AlignView";
pub(super) const ALIGN_HORIZONTAL: &str = "Drawing.AlignHorizontal";
pub(super) const ALIGN_VERTICAL: &str = "Drawing.AlignVertical";
pub(super) const ALIGN_IN_POSITION: &str = "Drawing.AlignInPosition";

pub(super) const CROP_VIEW: &str = "Drawing.CropView";

const ALIGN_STEPS: &[(Need, &str)] = &[
    (Need::View, "Select the view to align"),
    (Need::View, "Select base view"),
];

const fn aligned(
    id: &'static str,
    request: fn(&Picked<'_>) -> Result<WireRequest, String>,
) -> SheetCommand {
    one_shot(id, ALIGN_STEPS, request)
}

const COMMANDS: &[SheetCommand] = &[
    SheetCommand {
        id: GENERAL_DIMENSION,
        steps: &[
            (Need::Geometry, "Select model or sketch geometry"),
            (
                Need::GeometryOrPlace,
                "Select additional geometry or a dimension location",
            ),
            (Need::Place, "Select a dimension location"),
        ],
        repeats: false,
        stays: true,
        request: dimension::request,
    },
    point_set("Drawing.ChainDimension", chain),
    one_shot("Drawing.PartsList", PLACE_STEP, |it| {
        let [xmm, ymm] = it.location()?.0;
        let args = AddPartsListArgs {
            xmm,
            ymm,
            ..Default::default()
        };
        WireRequest::new(METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST, &args)
    }),
    one_shot("Drawing.RevisionTable", PLACE_STEP, revision_table),
    one_shot(
        "Drawing.HoleTable",
        &[
            (Need::View, "Select the view with the holes"),
            (
                Need::Place,
                "Click a location on the sheet to place the hole table",
            ),
        ],
        |it| {
            let ([xmm, ymm], view_name) = (it.location()?.0, it.view_name(0)?);
            let args = AddHoleTableArgs {
                view_name,
                xmm,
                ymm,
                ..Default::default()
            };
            WireRequest::new(METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE, &args)
        },
    ),
    one_shot(
        "Drawing.HoleThreadNote",
        &[(Need::View, "Select the view with the holes")],
        |it| {
            let view_name = it.view_name(0)?;
            let args = AddHoleNotesArgs {
                view_name,
                ..Default::default()
            };
            WireRequest::new(METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES, &args)
        },
    ),
    SheetCommand {
        id: "Drawing.ChamferNote",
        steps: &[
            (Need::Geometry, "Select the chamfered edge"),
            (Need::Geometry, "Select a reference edge"),
        ],
        repeats: false,
        stays: true,
        request: chamfer_note,
    },
    one_shot(
        ALIGN_VIEW,
        &[
            (Need::View, "Select the view to align"),
            (Need::View, "Select the view to align it with"),
        ],
        align,
    ),
    aligned(ALIGN_HORIZONTAL, |it| align_as(it, "horizontal")),
    aligned(ALIGN_VERTICAL, |it| align_as(it, "vertical")),
    aligned(ALIGN_IN_POSITION, |it| align_as(it, "inPosition")),
    SheetCommand {
        id: CROP_VIEW,
        steps: &[
            (Need::View, "Select a view or view sketch"),
            (Need::Place, "Select first corner of the crop"),
            (Need::Place, "Select second corner of the crop"),
        ],
        repeats: false,
        stays: true,
        request: crop,
    },
];

pub(super) fn command(id: &str) -> Option<&'static SheetCommand> {
    COMMANDS.iter().find(|command| command.id == id)
}

/// The clicks of a finished command, with the sheet that they are on.
pub(super) struct Picked<'a> {
    pub(super) scene: &'a SheetScene,
    pub(super) picks: &'a [SheetPick],
    /// The direction of the next length, when the user chose it in the menu.
    pub(super) direction: Option<&'static str>,
}

impl Picked<'_> {
    /// The last click, which is a location, and the clicks before it.
    pub(super) fn location(&self) -> Result<([f64; 2], &[SheetPick]), String> {
        match self.picks.split_last() {
            Some((last, before)) if last.shape == Shape::Place => Ok((last.at, before)),
            _ => Err(format!(
                "expected a location on the sheet, got {:?}",
                self.picks.last()
            )),
        }
    }

    pub(super) fn view_name(&self, index: usize) -> Result<String, String> {
        Ok(self.view(index)?.0.clone())
    }

    fn view(&self, index: usize) -> Result<&(String, [[f64; 2]; 2]), String> {
        let pick = self.picks.get(index);
        let view = pick.and_then(|pick| self.scene.views.get(pick.view?));
        view.ok_or_else(|| format!("expected geometry of a view, got {pick:?}"))
    }

    /// The key of a straight edge in the API: its position in the straight edges of its view.
    fn edge_key(&self, pick: &SheetPick) -> Result<String, String> {
        let expected = || format!("expected a click on a straight edge, got {:?}", pick.shape);
        let Shape::Line(ends) = pick.shape else {
            return Err(expected());
        };
        let own = self.scene.curves.iter();
        let own = own.filter(|(view, _)| Some(*view) == pick.view);
        let mut lines = own.filter_map(|(_, curve)| match curve {
            PlanarCurve::Segment { start, end } => Some([*start, *end]),
            _ => None,
        });
        let index = lines.position(|line| line == ends).ok_or_else(expected)?;
        Ok(format!("e{}", index + 1))
    }

    /// The points of one view. A dimension set cannot measure between views.
    fn points(&self) -> Result<Vec<Option<Vec<f64>>>, String> {
        let first = self.picks.first().and_then(|pick| pick.view);
        if self.picks.iter().any(|pick| pick.view != first) {
            return Err("expected points of one view, got points of different views".into());
        }
        let points = self.picks.iter().map(|pick| Some(pick.at.to_vec()));
        Ok(points.collect())
    }
}

/// The first row is the revision of the sheet, as in the reference application.
fn revision_table(picked: &Picked<'_>) -> Result<WireRequest, String> {
    let [xmm, ymm] = picked.location()?.0;
    let rows = Some(vec![first_revision_row(&picked.scene.revision)]);
    let args = AddRevisionTableArgs {
        xmm,
        ymm,
        rows,
        ..Default::default()
    };
    WireRequest::new(METHOD_DRAWING_ANNOTATIONS_ADD_REV_TABLE, &args)
}

fn first_revision_row(current: &str) -> RevisionTableRow {
    let revision = match current.is_empty() {
        true => FIRST_REVISION,
        false => current,
    };
    RevisionTableRow {
        revision: revision.into(),
        ..Default::default()
    }
}

fn chain(picked: &Picked<'_>) -> Result<WireRequest, String> {
    let points = picked.points()?;
    let args = AddDimensionSetArgs {
        view_name: picked.view_name(0)?,
        type_: wide_direction(picked.picks).into(),
        points: Some(points),
        ..Default::default()
    };
    WireRequest::new(METHOD_DRAWING_DIMENSIONS_ADD_CHAIN, &args)
}

fn chamfer_note(picked: &Picked<'_>) -> Result<WireRequest, String> {
    let [chamfer, reference] = picked.picks else {
        let got = picked.picks.len();
        return Err(format!(
            "expected a chamfer and a reference edge, got {got} clicks"
        ));
    };
    if chamfer.view != reference.view {
        return Err("expected two edges of one view, got edges of different views".into());
    }
    let args = AddChamferNoteArgs {
        view_name: picked.view_name(0)?,
        edge_a: picked.edge_key(chamfer)?,
        edge_b: picked.edge_key(reference)?,
        ..Default::default()
    };
    WireRequest::new(METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE, &args)
}

/// The members of a set measure along the direction in which the points are far apart.
fn wide_direction(picks: &[SheetPick]) -> &'static str {
    let width = |k: usize| {
        let values = || picks.iter().map(|pick| pick.at[k]);
        values().fold(f64::MIN, f64::max) - values().fold(f64::MAX, f64::min)
    };
    if width(0) >= width(1) {
        "horizontal"
    } else {
        "vertical"
    }
}

/// Views that are beside each other share their height, and views above each other their width.
fn align(picked: &Picked<'_>) -> Result<WireRequest, String> {
    let [name, anchor] = [picked.view(0)?, picked.view(1)?];
    let middle = |k: usize, [min, max]: [[f64; 2]; 2]| 0.5 * (min[k] + max[k]);
    let gap = |k: usize| (middle(k, name.1) - middle(k, anchor.1)).abs();
    if gap(0) >= gap(1) {
        align_as(picked, "horizontal")
    } else {
        align_as(picked, "vertical")
    }
}

fn align_as(picked: &Picked<'_>, alignment: &str) -> Result<WireRequest, String> {
    let args = AlignViewArgs {
        name: picked.view_name(0)?,
        anchor_view: picked.view_name(1)?,
        alignment: alignment.into(),
        justification: String::new(),
    };
    WireRequest::new(METHOD_DRAWING_VIEWS_ALIGN, &args)
}

fn crop(picked: &Picked<'_>) -> Result<WireRequest, String> {
    let [_, SheetPick { at: a, .. }, SheetPick { at: b, .. }] = picked.picks else {
        let got = picked.picks.len();
        return Err(format!(
            "expected a view and two corners of the crop, got {got} clicks"
        ));
    };
    let args = AddViewCropArgs {
        view: picked.view_name(0)?,
        shape: "rectangle".into(),
        x0: a[0].min(b[0]),
        y0: a[1].min(b[1]),
        x1: a[0].max(b[0]),
        y1: a[1].max(b[1]),
        ..Default::default()
    };
    WireRequest::new(METHOD_DRAWING_VIEWS_ADD_CROP, &args)
}
