// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the views: OK makes a view, or it changes the view that the panel edits (#4399).

use super::{PanelInput, notes, sheet_position, view_links, view_values::view_at};
use crate::{
    model::{
        DetailFenceShape, DrawingBaseViewDefinition, DrawingBaseViewEdit,
        DrawingDetailPropertiesEdit, DrawingDocument, DrawingSectionPropertiesEdit,
        ProjectedDirection, SectionDepthMode, stepped_line,
    },
    slices::{
        DrawingCommandSlice,
        spec_view_fields::STYLES,
        view_panel::{self, DETAIL_SCALE},
        wire::{
            decode_json, encode_json, find_view, next_view_name, parse_orientation, parse_style,
            wire_err,
        },
        wire_views_ext::auxiliary_view,
    },
};
use oblikovati_api::{
    types::{DRAFTING_ANSI, DrawingViewStyle, FROM_BASE_VIEW_STYLE},
    wire::{
        AddBaseViewArgs, AddDetailViewArgs, AddProjectedViewArgs, AddSectionViewArgs,
        METHOD_DRAWING_VIEWS_ADD_BASE, METHOD_DRAWING_VIEWS_ADD_DETAIL,
        METHOD_DRAWING_VIEWS_ADD_PROJECTED, METHOD_DRAWING_VIEWS_ADD_SECTION, ViewResult,
    },
};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::DomainError;

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    if let ToolLaunchMode::Edit { target_id } = mode {
        return edit_target_view(doc, target_id.raw(), input);
    }
    let sheet = doc.active_sheet();
    let added = match input.spec.command_id.as_str() {
        "Drawing.BaseView" => return add_base_with_projections(doc, sheet, input),
        "Drawing.ProjectedView" => return add_projections(doc, sheet, input),
        "Drawing.SectionView" => add_section(doc, input)?,
        "Drawing.DetailView" => add_detail(doc, input)?,
        _ => add_auxiliary(doc, input)?,
    };
    change(doc, sheet, &added, input)?;
    Ok(format!("Added view {}", new_name(input)?.unwrap_or(&added)))
}

fn edit_target_view(
    doc: &mut DrawingDocument,
    target_id: u64,
    input: &PanelInput,
) -> Result<String, DomainError> {
    let (sheet, view) = view_at(doc, target_id)?;
    let name = view.name.clone();
    change(doc, sheet, &name, input).map(|()| format!("Changed view {name}"))
}

/// A new base view, and a view in line with it for each other click.
fn add_base_with_projections(
    doc: &mut DrawingDocument,
    sheet: usize,
    input: &PanelInput,
) -> Result<String, DomainError> {
    let mut base = add_base(doc, input)?;
    apply_optional_model(doc, sheet, &base, input)?;
    change(doc, sheet, &base, input)?;
    if let Some(name) = new_name(input)? {
        base = name.to_owned();
    }
    for at in input.points("projected")? {
        let name = add_projected(doc, &base, at)?;
        place(doc, sheet, &name, at)?;
    }
    Ok(format!("Added view {base}"))
}

fn apply_optional_model(
    doc: &mut DrawingDocument,
    sheet: usize,
    base: &str,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let model = input.shown("model")?.trim();
    if !model.is_empty() {
        doc.set_view_model(sheet, base, model)
            .map_err(|e| wire_err("model", e))?;
    }
    Ok(())
}

/// The panel gives its values to each new view; only the first one can have the identifier.
fn add_projections(
    doc: &mut DrawingDocument,
    sheet: usize,
    input: &PanelInput,
) -> Result<String, DomainError> {
    let parent = parent_of(doc, input)?.name.clone();
    let mut names = Vec::new();
    for at in input.points("location")? {
        let keep = names.is_empty();
        names.push(add_one_projection(doc, sheet, &parent, at, input, keep)?);
    }
    if names.is_empty() {
        input.point("location")?;
    }
    Ok(format!("Added view {}", names.join(", ")))
}

fn add_one_projection(
    doc: &mut DrawingDocument,
    sheet: usize,
    parent: &str,
    at: [f64; 2],
    input: &PanelInput,
    keep_name: bool,
) -> Result<String, DomainError> {
    let added = add_projected(doc, parent, at)?;
    place(doc, sheet, &added, at)?;
    let mut looks = looks(doc, sheet, find_view(doc, sheet, &added)?, input)?;
    looks.name = looks.name.filter(|_| keep_name);
    let name = looks.name.unwrap_or(&added).to_owned();
    edit_look(doc, sheet, (&added, &name), (looks, input))?;
    Ok(name)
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

fn add_projected(
    doc: &mut DrawingDocument,
    parent: &str,
    at: [f64; 2],
) -> Result<String, DomainError> {
    let parent = find_view(doc, doc.active_sheet(), parent)?;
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
    let line = input.line("edge")?;
    let at = input.point("location")?;
    let is_third_angle = doc.recipe().standard == DRAFTING_ANSI;
    let (edge, side) =
        super::view_changes::auxiliary_edge_and_side(parent, line, at, is_third_angle);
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
    let reply = DrawingCommandSlice::dispatch_wire(doc, None, method, &request)?;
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
    change_derived_geometry(doc, sheet, &view, input)?;
    reposition_view(doc, sheet, &view, input)?;
    let looks = looks(doc, sheet, &view, input)?;
    let has_letter = view.section.is_some() || view.detail.is_some();
    let new_name = looks
        .name
        .filter(|_| !has_letter)
        .unwrap_or(name)
        .to_owned();
    edit_look(doc, sheet, (name, &new_name), (looks, input))
}

fn reposition_view(
    doc: &mut DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let field = if view.parent_view.is_none() {
        "placement"
    } else {
        "location"
    };
    let at = input.point(field)?;
    if input.is_create || at != [view.center_x_mm, view.center_y_mm] {
        place(doc, sheet, &view.name, at)?;
    }
    Ok(())
}

fn change_derived_geometry(
    doc: &mut DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    input: &PanelInput,
) -> Result<(), DomainError> {
    if view.section.is_some() {
        change_section(doc, sheet, view, input)?;
    }
    if view.detail.is_some() {
        change_fence(doc, sheet, view, input)?;
    }
    Ok(())
}

fn place(
    doc: &mut DrawingDocument,
    sheet: usize,
    name: &str,
    at: [f64; 2],
) -> Result<(), DomainError> {
    doc.place_view(sheet, name, at)
        .map_err(|cause| wire_err("location", cause))
}

fn edit_look(
    doc: &mut DrawingDocument,
    sheet: usize,
    (name, new_name): (&str, &str),
    (looks, input): (DrawingBaseViewEdit, &PanelInput),
) -> Result<(), DomainError> {
    doc.edit_base_view(sheet, name, looks)
        .map_err(|cause| wire_err("view", cause))?;
    if let Some(label) = notes::formatted(input, ["label_text", "label_runs"])? {
        let (text, runs) = label;
        doc.format_view_label(sheet, new_name, (&text, runs))
            .map_err(|cause| wire_err("label", cause))?;
    }
    let shows_tangent = input.is_checked("tangent")?;
    doc.set_view_display_tangent_edges(sheet, new_name, shows_tangent)
        .map_err(|cause| wire_err("tangent", cause))?;
    view_links::commit(doc, sheet, new_name, input)
}

fn name_and_style<'a>(
    view: &DrawingBaseViewDefinition,
    input: &'a PanelInput,
) -> Result<DrawingBaseViewEdit<'a>, DomainError> {
    let name = new_name(input)?;
    refuse_other_name(view, name, input)?;
    Ok(DrawingBaseViewEdit {
        name,
        style: Some(style(input, view)?),
        show_label: Some(input.is_checked("label")?),
        ..DrawingBaseViewEdit::default()
    })
}

fn looks<'a>(
    doc: &DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    input: &'a PanelInput,
) -> Result<DrawingBaseViewEdit<'a>, DomainError> {
    let mut edit = name_and_style(view, input)?;
    let Some(parent) = view.parent_view.as_deref() else {
        let orientation = input.shown("orientation")?.to_ascii_lowercase();
        edit.orientation = Some(parse_orientation(&orientation)?);
        edit.scale = Some(parse_scale(input.shown("scale")?.trim())?);
        return Ok(edit);
    };
    edit.scale = own_scale(view, input, || Ok(find_view(doc, sheet, parent)?.scale))?;
    edit.scale_from_base = Some(edit.scale.is_none());
    Ok(edit)
}

/// The scale of a view with a parent; `None` when the view follows its parent. An empty field of a
/// detail means the usual enlargement.
fn own_scale(
    view: &DrawingBaseViewDefinition,
    input: &PanelInput,
    parent_scale: impl FnOnce() -> Result<f64, DomainError>,
) -> Result<Option<f64>, DomainError> {
    let scale = input.shown("scale")?.trim();
    if input.is_checked("scale_link")? {
        return Ok(None);
    }
    if scale.is_empty() && view.detail.is_some() {
        return Ok(Some(DETAIL_SCALE * parent_scale()?));
    }
    parse_scale(scale).map(Some)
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

fn style(
    input: &PanelInput,
    view: &DrawingBaseViewDefinition,
) -> Result<DrawingViewStyle, DomainError> {
    if view.parent_view.is_some() && input.is_checked("style_link")? {
        return Ok(FROM_BASE_VIEW_STYLE);
    }
    style_named(input.shown("style")?)
}

/// The style with this label in the list of a panel.
pub(super) fn style_named(label: &str) -> Result<DrawingViewStyle, DomainError> {
    let found = STYLES.iter().find(|(own, _)| *own == label);
    let (_, name) =
        found.ok_or_else(|| wire_err("style", format!("a style of the list, got {label:?}")))?;
    parse_style(name)
}

fn parse_scale(text: &str) -> Result<f64, DomainError> {
    let expected = || format!("a positive number or a ratio, got {text:?}");
    view_panel::parse_scale(text).ok_or_else(|| wire_err("scale", expected()))
}

fn change_section(
    doc: &mut DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let line = cutting_line(doc, sheet, view, input)?;
    let edit = DrawingSectionPropertiesEdit {
        reversed: Some(input.is_checked("reverse")?),
        line_points_mm: Some(line),
        ends_at_line: Some(input.shown("line")? == "Half"),
        ..cut_values(input)?
    };
    doc.edit_section_properties(sheet, &view.name, edit)
        .map_err(|cause| wire_err("section", cause))
}

/// How deep the view looks behind the cut, and if it shows only the cut.
pub(super) fn cut_values(input: &PanelInput) -> Result<DrawingSectionPropertiesEdit, DomainError> {
    let depth_mode = match input.shown("depth")? {
        "Full" => SectionDepthMode::Full,
        _ => SectionDepthMode::Distance,
    };
    Ok(DrawingSectionPropertiesEdit {
        depth_mode: Some(depth_mode),
        depth_distance_mm: Some(input.length("depth_mm")?),
        include_slice: Some(input.is_checked("include_slice")?),
        slice_whole_part: Some(input.is_checked("only_cut")?),
        ..DrawingSectionPropertiesEdit::default()
    })
}

/// The line from the centre of the parent. A line that the user did not change keeps all its steps.
fn cutting_line(
    doc: &DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    input: &PanelInput,
) -> Result<Vec<[f64; 2]>, DomainError> {
    let parent = find_view(doc, sheet, view.parent_view.as_deref().unwrap_or_default())?;
    let center = [parent.center_x_mm, parent.center_y_mm];
    let shift = |[x, y]: [f64; 2]| [x - center[0], y - center[1]];
    let [start, end] = [input.point("start")?, input.point("end")?].map(shift);
    let bends = bends(input)?;
    if !bends.is_empty() {
        return Ok(bends_line(start, end, bends, center));
    }
    if input.shown("line")? != "Stepped" {
        return Ok(vec![start, end]);
    }
    Ok(super::view_changes::kept_stepped_line(view, start, end)
        .unwrap_or_else(|| stepped_line(start, end)))
}

fn bends_line(
    start: [f64; 2],
    end: [f64; 2],
    bends: Vec<[f64; 2]>,
    center: [f64; 2],
) -> Vec<[f64; 2]> {
    let shifted = bends
        .into_iter()
        .map(|[x, y]| [x - center[0], y - center[1]]);
    [start, end].into_iter().chain(shifted).collect()
}

fn change_fence(
    doc: &mut DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let [center, rim] = [input.point("center")?, input.point("rim")?];
    let [dx, dy] = [0, 1].map(|k| (rim[k] - center[k]).abs());
    let edit = super::detail_edit::detail_values(input)?;
    let extents = match edit.fence_shape {
        Some(DetailFenceShape::Rectangular) => [dx, dy],
        _ => [dx.hypot(dy); 2],
    };
    let edit = DrawingDetailPropertiesEdit {
        fence_extents_mm: Some(extents),
        ..edit
    };
    doc.edit_detail_properties(sheet, &view.name, edit)
        .map_err(|cause| wire_err("detail", cause))
}

/// The points of a new cutting line after its first two.
fn bends(input: &PanelInput) -> Result<Vec<[f64; 2]>, DomainError> {
    let Some(PanelValue::Text(points)) = input.picks.get("bends") else {
        return Ok(Vec::new());
    };
    let points = points.split(';').filter(|point| !point.is_empty());
    points
        .map(|point| {
            let refusal = || wire_err("bends", format!("a position as x,y, got {point:?}"));
            sheet_position(point).ok_or_else(refusal)
        })
        .collect()
}
