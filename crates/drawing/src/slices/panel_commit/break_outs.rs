// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a break-out: a new one, or one that the browser opens again (#4434).

use super::{PanelInput, Values, view_changes::changed_view};
use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingBreakOutDepthMode as Depth, DrawingBreakOutSpec,
        DrawingDocument, are_related_views,
    },
    slices::{
        view_panel::model_kind,
        view_sketches::{closed_profile, sketch_of},
        wire::{find_view, wire_err},
    },
    view_frame::{ViewFrame, dot},
};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::DomainError;

/// Two views show a depth when the angle between them is more than a small one.
const SAME_SIDE: f64 = 0.999; // tol:angular — the cosine of 2.6 degrees

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let refusal = |cause| wire_err("breakOut", cause);
    let view = changed_view(doc, input, mode)?;
    let spec = spec_of(doc, input, &view)?;
    let sheet = doc.active_sheet();
    let name = view.name.as_str();
    if mode == ToolLaunchMode::Create {
        let added = doc.add_view_break_out(sheet, name, spec).map_err(refusal)?;
        return Ok(format!("Added {added} to view {name}"));
    }
    let changed = format!("Changed {} of view {name}", spec.name);
    doc.replace_view_break_out(sheet, name, spec)
        .map_err(refusal)?;
    Ok(changed)
}

fn spec_of(
    doc: &DrawingDocument,
    input: &PanelInput,
    view: &DrawingBaseViewDefinition,
) -> Result<DrawingBreakOutSpec, DomainError> {
    let sketch = own_profile(input, view)?;
    with_depth(doc, input, view, through_part(input, view, sketch)?)
}

/// The break-out before the panel gives its depth.
fn through_part(
    input: &PanelInput,
    view: &DrawingBaseViewDefinition,
    sketch: &str,
) -> Result<DrawingBreakOutSpec, DomainError> {
    let all_parts = cuts_all_parts(input)?;
    Ok(DrawingBreakOutSpec {
        name: input.item_name().to_owned(),
        boundary: closed_profile(view, sketch)?,
        source_sketch: sketch.to_owned(),
        depth_mode: Depth::ThroughPart,
        depth_mm: 0.0,
        depth_point_mm: None,
        depth_view: None,
        depth_sketch: None,
        target_part: None,
        section_all_parts: all_parts,
        components_within_section_cut: input.is_checked("within")?,
    })
}

/// The border of the break-out is a sketch of the view that it cuts.
fn own_profile<'a>(
    input: &'a PanelInput,
    view: &DrawingBaseViewDefinition,
) -> Result<&'a str, DomainError> {
    let (owner, sketch) = input.sketch("profile")?;
    if owner == view.name {
        return Ok(sketch);
    }
    let expected = format!("a sketch of view {:?}, got one of {owner:?}", view.name);
    Err(wire_err("profile", expected))
}

fn cuts_all_parts(input: &PanelInput) -> Result<bool, DomainError> {
    let all_parts = input.is_checked("all_parts")?;
    if input.shows_assembly() && !all_parts {
        let expected = "a check, because a break-out cuts all the parts of an assembly";
        return Err(wire_err("Section All Parts", expected));
    }
    Ok(all_parts)
}

fn with_depth(
    doc: &DrawingDocument,
    input: &PanelInput,
    view: &DrawingBaseViewDefinition,
    spec: DrawingBreakOutSpec,
) -> Result<DrawingBreakOutSpec, DomainError> {
    let shown = input.shown("depth")?;
    let mode = Depth::ALL.into_iter().find(|mode| mode.label() == shown);
    let mode = mode.unwrap_or_default();
    let spec = DrawingBreakOutSpec {
        depth_mode: mode,
        ..spec
    };
    match mode {
        Depth::ThroughPart => Ok(spec),
        Depth::FromPoint => from_point(input, view, spec),
        Depth::ToSketch => to_sketch(doc, input, view, spec),
        Depth::ToHole => to_hole(doc, input, view, spec),
    }
}

fn from_point(
    input: &PanelInput,
    view: &DrawingBaseViewDefinition,
    spec: DrawingBreakOutSpec,
) -> Result<DrawingBreakOutSpec, DomainError> {
    let [x, y] = input.point("depth_point")?;
    Ok(DrawingBreakOutSpec {
        depth_mm: input.number("depth_mm", "a number of millimetres")?,
        depth_point_mm: Some([x - view.center_x_mm, y - view.center_y_mm]),
        ..spec
    })
}

fn to_sketch(
    doc: &DrawingDocument,
    input: &PanelInput,
    view: &DrawingBaseViewDefinition,
    spec: DrawingBreakOutSpec,
) -> Result<DrawingBreakOutSpec, DomainError> {
    let (source, sketch) = input.sketch("depth_sketch")?;
    let source = depth_view(doc, view, source)?;
    sketch_of(source, sketch)?;
    Ok(DrawingBreakOutSpec {
        depth_view: Some(source.name.clone()),
        depth_sketch: Some(sketch.to_owned()),
        ..spec
    })
}

fn to_hole(
    doc: &DrawingDocument,
    input: &PanelInput,
    view: &DrawingBaseViewDefinition,
    spec: DrawingBreakOutSpec,
) -> Result<DrawingBreakOutSpec, DomainError> {
    let (source, [x, y]) = input.hole("depth_hole")?;
    let source = depth_view(doc, view, source)?;
    Ok(DrawingBreakOutSpec {
        depth_view: Some(source.name.clone()),
        depth_point_mm: Some([x - source.center_x_mm, y - source.center_y_mm]),
        ..spec
    })
}

/// The view that shows how deep a point is: it must look at the model from a different side.
fn depth_view<'a>(
    doc: &'a DrawingDocument,
    view: &DrawingBaseViewDefinition,
    source: &str,
) -> Result<&'a DrawingBaseViewDefinition, DomainError> {
    let sheet = doc.active_sheet();
    let found = find_view(doc, sheet, source)?;
    let frame = |view| ViewFrame::of_view(view).map_err(|cause| wire_err("depth", cause));
    let [own, other] = [frame(view)?, frame(found)?].map(|frame| frame.toward_viewer);
    let is_related = are_related_views(&doc.sheets()[sheet].views, &view.name, source);
    if is_related && dot(own, other).abs() < SAME_SIDE {
        return Ok(found);
    }
    let owner = &view.name;
    let expected = format!("a view in line with {owner:?} from a different side, got {source:?}");
    Err(wire_err("depth", expected))
}

pub(super) fn values_of(
    doc: &DrawingDocument,
    view: &DrawingBaseViewDefinition,
    spec: &DrawingBreakOutSpec,
) -> Values {
    let profile = format!("sketch:{}/{}", view.name, spec.source_sketch);
    let depth_mm = format!("{:.3}", spec.depth_mm);
    let is_within = spec.components_within_section_cut;
    let (depth_field, depth_pick) = depth_pick(doc, view, spec);
    let values = [
        ("profile", picked(profile)),
        ("depth", PanelValue::Choice(spec.depth_mode.label().into())),
        ("depth_mm", PanelValue::Expression(depth_mm)),
        ("all_parts", PanelValue::Toggle(spec.section_all_parts)),
        ("model_kind", PanelValue::Text(model_kind(doc, view).into())),
        ("within", PanelValue::Toggle(is_within)),
        (depth_field, picked(depth_pick)),
    ];
    values.map(|(id, value)| (id.to_owned(), value)).into()
}

fn picked(tag: String) -> PanelValue {
    PanelValue::Selection(vec![tag])
}

/// The selector that the depth mode uses, with the item that it holds.
fn depth_pick(
    doc: &DrawingDocument,
    view: &DrawingBaseViewDefinition,
    spec: &DrawingBreakOutSpec,
) -> (&'static str, String) {
    let source = spec.depth_view.as_deref().unwrap_or_default();
    let views = &doc.sheets()[doc.active_sheet()].views;
    let owner = views.iter().find(|it| it.name == source).unwrap_or(view);
    let offset = spec.depth_point_mm.unwrap_or_default();
    let [x, y] = [offset[0] + owner.center_x_mm, offset[1] + owner.center_y_mm];
    match spec.depth_mode {
        Depth::ThroughPart => ("part", format!("view:{}", view.name)),
        Depth::FromPoint => ("depth_point", format!("pt2:{x},{y}")),
        Depth::ToSketch => {
            let sketch = spec.depth_sketch.as_deref().unwrap_or_default();
            ("depth_sketch", format!("sketch:{source}/{sketch}"))
        }
        Depth::ToHole => ("depth_hole", format!("hole:{source}/{x},{y}")),
    }
}
