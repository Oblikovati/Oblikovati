// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the views: OK makes a view, or it changes the view that the panel edits (#4399).

use super::{PanelInput, view_values::view_at};
use crate::{
    model::{
        DetailFenceShape, DrawingBaseViewDefinition, DrawingBaseViewEdit,
        DrawingDetailPropertiesEdit, DrawingDocument, DrawingSectionPropertiesEdit,
        ProjectedDirection, SectionDepthMode, stepped_line,
    },
    slices::{
        spec_view_fields::STYLES,
        wire::{
            decode_json, dispatch_wire, encode_json, find_view, next_view_name, parse_orientation,
            parse_style, wire_err,
        },
        wire_views_ext::auxiliary_view,
    },
};
use oblikovati_api::{
    types::{DRAFTING_ANSI, DrawingViewStyle},
    wire::{
        AddBaseViewArgs, AddDetailViewArgs, AddProjectedViewArgs, AddSectionViewArgs,
        METHOD_DRAWING_VIEWS_ADD_BASE, METHOD_DRAWING_VIEWS_ADD_DETAIL,
        METHOD_DRAWING_VIEWS_ADD_PROJECTED, METHOD_DRAWING_VIEWS_ADD_SECTION, ViewResult,
    },
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::DomainError;

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    if let ToolLaunchMode::Edit { target_id } = mode {
        let (sheet, view) = view_at(doc, target_id.raw())?;
        let name = view.name.clone();
        return change(doc, sheet, &name, input).map(|()| format!("Changed view {name}"));
    }
    let sheet = doc.active_sheet();
    let added = match input.spec.command_id.as_str() {
        "Drawing.BaseView" => add_base(doc, input),
        "Drawing.ProjectedView" => add_projected(doc, input),
        "Drawing.SectionView" => add_section(doc, input),
        "Drawing.DetailView" => add_detail(doc, input),
        _ => add_auxiliary(doc, input),
    }?;
    change(doc, sheet, &added, input)?;
    Ok(format!("Added view {}", new_name(input)?.unwrap_or(&added)))
}

fn add_base(doc: &mut DrawingDocument, input: &PanelInput) -> Result<String, DomainError> {
    let [center_xmm, center_ymm] = input.point("placement")?;
    let request = AddBaseViewArgs {
        center_xmm,
        center_ymm,
        ..AddBaseViewArgs::default()
    };
    added(doc, METHOD_DRAWING_VIEWS_ADD_BASE, &request)
}

fn add_projected(doc: &mut DrawingDocument, input: &PanelInput) -> Result<String, DomainError> {
    let parent = parent_of(doc, input)?;
    let at = input.point("location")?;
    let direction = ProjectedDirection::from_offset([parent.center_x_mm, parent.center_y_mm], at);
    let request = AddProjectedViewArgs {
        name: String::new(),
        base_view: parent.name.clone(),
        direction: direction.name().to_owned(),
        center_xmm: at[0],
        center_ymm: at[1],
    };
    added(doc, METHOD_DRAWING_VIEWS_ADD_PROJECTED, &request)
}

fn add_section(doc: &mut DrawingDocument, input: &PanelInput) -> Result<String, DomainError> {
    let [[x1, y1], [x2, y2]] = [input.point("start")?, input.point("end")?];
    let [center_xmm, center_ymm] = input.point("location")?;
    let request = AddSectionViewArgs {
        parent_view: parent_of(doc, input)?.name.clone(),
        x1,
        y1,
        x2,
        y2,
        center_xmm,
        center_ymm,
        full_depth: true,
        ..AddSectionViewArgs::default()
    };
    added(doc, METHOD_DRAWING_VIEWS_ADD_SECTION, &request)
}

fn add_detail(doc: &mut DrawingDocument, input: &PanelInput) -> Result<String, DomainError> {
    let [center, rim] = [input.point("center")?, input.point("rim")?];
    let [center_xmm, center_ymm] = input.point("location")?;
    let request = AddDetailViewArgs {
        parent_view: parent_of(doc, input)?.name.clone(),
        boundary_xmm: center[0],
        boundary_ymm: center[1],
        radius_mm: (rim[0] - center[0]).hypot(rim[1] - center[1]),
        center_xmm,
        center_ymm,
        ..AddDetailViewArgs::default()
    };
    added(doc, METHOD_DRAWING_VIEWS_ADD_DETAIL, &request)
}

fn add_auxiliary(doc: &mut DrawingDocument, input: &PanelInput) -> Result<String, DomainError> {
    let parent = parent_of(doc, input)?;
    let [a, b] = input.line("edge")?;
    let at = input.point("location")?;
    // A line has no direction, thus the view is upright for each order of its ends.
    let [a, b] = if (b[0], b[1]) < (a[0], a[1]) {
        [b, a]
    } else {
        [a, b]
    };
    let edge = [b[0] - a[0], b[1] - a[1]];
    let to_view = [at[0] - parent.center_x_mm, at[1] - parent.center_y_mm];
    let left_of_edge = edge[0] * to_view[1] - edge[1] * to_view[0];
    // In the third angle a view is on the side from which it looks; in the first angle it is not.
    let is_third_angle = doc.recipe().standard == DRAFTING_ANSI;
    let side = if (left_of_edge < 0.0) == is_third_angle {
        -1.0
    } else {
        1.0
    };
    let view = auxiliary_view(&next_view_name(doc, ""), parent, edge, side, at)?;
    let name = view.name.clone();
    doc.add_view_definition(doc.active_sheet(), view)
        .map_err(|cause| wire_err("addAuxiliary", cause))?;
    Ok(name)
}

fn added(
    doc: &mut DrawingDocument,
    method: &str,
    request: &impl serde::Serialize,
) -> Result<String, DomainError> {
    let request = encode_json(request)?;
    let reply = dispatch_wire(doc, None, &[], method, &request)?;
    let reply: ViewResult = decode_json(method, &reply)?;
    Ok(reply.view.name)
}

pub(super) fn parent_of<'a>(
    doc: &'a DrawingDocument,
    input: &PanelInput,
) -> Result<&'a DrawingBaseViewDefinition, DomainError> {
    find_view(doc, doc.active_sheet(), input.view("parent")?)
}

/// Give a view all values of the panel. A new view and an edited view use the same path.
fn change(
    doc: &mut DrawingDocument,
    sheet: usize,
    name: &str,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let view = find_view(doc, sheet, name)?.clone();
    if view.section.is_some() {
        change_section(doc, sheet, &view, input)?;
    }
    if view.detail.is_some() {
        change_fence(doc, sheet, &view, input)?;
    }
    let is_base = view.parent_view.is_none();
    let at = input.point(if is_base { "placement" } else { "location" })?;
    let is_new = input.is_create;
    // A view that is not moved keeps a location that the API gave it out of the line.
    if is_new || at != [view.center_x_mm, view.center_y_mm] {
        doc.place_view(sheet, name, at)
            .map_err(|cause| wire_err("location", cause))?;
    }
    let looks = looks(doc, sheet, &view, input)?;
    doc.edit_base_view(sheet, name, looks)
        .map_err(|cause| wire_err("view", cause))
}

fn looks<'a>(
    doc: &DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    input: &'a PanelInput,
) -> Result<DrawingBaseViewEdit<'a>, DomainError> {
    let name = new_name(input)?;
    refuse_other_name(view, name, input)?;
    let mut edit = DrawingBaseViewEdit {
        name,
        style: Some(style(input)?),
        ..DrawingBaseViewEdit::default()
    };
    let scale = input.shown("scale")?.trim();
    match view.parent_view.as_deref() {
        None => {
            let orientation = input.shown("orientation")?.to_ascii_lowercase();
            edit.orientation = Some(parse_orientation(&orientation)?);
            edit.scale = Some(parse_scale(scale)?);
        }
        Some(parent) if scale.is_empty() && view.detail.is_some() => {
            edit.scale = Some(2.0 * find_view(doc, sheet, parent)?.scale);
            edit.scale_from_base = Some(false);
        }
        Some(_) if scale.is_empty() => edit.scale_from_base = Some(true),
        Some(_) => {
            edit.scale = Some(parse_scale(scale)?);
            edit.scale_from_base = Some(false);
        }
    }
    Ok(edit)
}

fn new_name(input: &PanelInput) -> Result<Option<&str>, DomainError> {
    let name = input.shown("name")?.trim();
    Ok((!name.is_empty()).then_some(name))
}

/// Dimensions, notes, and slices keep the name of their view, thus it stays as it is. The name of
/// a section and of a detail is only its letter.
fn refuse_other_name(
    view: &DrawingBaseViewDefinition,
    name: Option<&str>,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let has_letter = view.section.is_some() || view.detail.is_some();
    let is_same = name.is_none_or(|name| name == view.name);
    if input.is_create || has_letter || is_same {
        return Ok(());
    }
    let expected = format!(
        "the name {:?} that other items use, got {name:?}",
        view.name
    );
    Err(wire_err("viewName", expected))
}

fn style(input: &PanelInput) -> Result<DrawingViewStyle, DomainError> {
    let label = input.shown("style")?;
    let found = STYLES.iter().find(|(own, _)| *own == label);
    let (_, name) =
        found.ok_or_else(|| wire_err("style", format!("a style of the list, got {label:?}")))?;
    parse_style(name)
}

/// Read a scale as a number or as a ratio, for example `0.5` or `1:2`.
fn parse_scale(text: &str) -> Result<f64, DomainError> {
    let (up, down) = text.split_once(':').unwrap_or((text, "1"));
    let parts = up
        .trim()
        .parse::<f64>()
        .ok()
        .zip(down.trim().parse::<f64>().ok());
    let scale = parts.map(|(up, down)| up / down);
    let usable = scale.filter(|scale| scale.is_finite() && *scale > 0.0);
    usable.ok_or_else(|| {
        wire_err(
            "scale",
            format!("a positive number or a ratio, got {text:?}"),
        )
    })
}

fn change_section(
    doc: &mut DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let only_cut = input.is_checked("only_cut")?;
    let is_full = input.shown("depth")? == "Full";
    let line = cutting_line(doc, sheet, view, input)?;
    let edit = DrawingSectionPropertiesEdit {
        reversed: Some(input.is_checked("reverse")?),
        depth_mode: Some(if is_full {
            SectionDepthMode::Full
        } else {
            SectionDepthMode::Distance
        }),
        depth_distance_mm: Some(input.length("depth_mm")?),
        include_slice: Some(only_cut),
        slice_whole_part: Some(only_cut),
        line_points_mm: Some(line),
        ends_at_line: Some(input.shown("line")? == "Half"),
        ..DrawingSectionPropertiesEdit::default()
    };
    doc.edit_section_properties(sheet, &view.name, edit)
        .map_err(|cause| wire_err("section", cause))
}

/// The line from the centre of the parent. A line that the user did not change keeps all its steps.
fn cutting_line(
    doc: &DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    input: &PanelInput,
) -> Result<Vec<[f64; 2]>, DomainError> {
    let parent = view.parent_view.as_deref().unwrap_or_default();
    let parent = find_view(doc, sheet, parent)?;
    let from_center = |[x, y]: [f64; 2]| [x - parent.center_x_mm, y - parent.center_y_mm];
    let [start, end] = [input.point("start")?, input.point("end")?].map(from_center);
    if input.shown("line")? != "Stepped" {
        return Ok(vec![start, end]);
    }
    let line = view.section.iter().map(|section| &section.line_points_mm);
    let mut line = line.filter(|line| line.len() > 2);
    let is_same = |line: &&Vec<[f64; 2]>| line[0] == start && line[line.len() - 1] == end;
    let kept = line.find(is_same).cloned();
    Ok(kept.unwrap_or_else(|| stepped_line(start, end)))
}

fn change_fence(
    doc: &mut DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let [center, rim] = [input.point("center")?, input.point("rim")?];
    let [dx, dy] = [0, 1].map(|k| (rim[k] - center[k]).abs());
    let is_circle = input.shown("fence")? == "Circular";
    let (shape, extents) = if is_circle {
        (DetailFenceShape::Circular, [dx.hypot(dy); 2])
    } else {
        (DetailFenceShape::Rectangular, [dx, dy])
    };
    let edit = DrawingDetailPropertiesEdit {
        fence_shape: Some(shape),
        fence_extents_mm: Some(extents),
        ..DrawingDetailPropertiesEdit::default()
    };
    doc.edit_detail_properties(sheet, &view.name, edit)
        .map_err(|cause| wire_err("detail", cause))
}
