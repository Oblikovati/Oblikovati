// SPDX-License-Identifier: GPL-2.0-only
//! Read a view into its panel, thus OK without a change keeps the view as it is (#4399).

use super::{notes, view_links};
use crate::{
    model::{
        DetailCutoutShape, DetailFenceShape, DrawingBaseViewDefinition, DrawingDetailSpec,
        DrawingDocument, DrawingSectionSpec, HALF_SECTION, SectionDepthMode,
    },
    slices::{
        DrawingCommandKind,
        spec_table::spec_for,
        spec_view_fields::label_of_style,
        tool::DrawingInteractiveTool,
        view_panel::shown_scale,
        wire::{find_view, orientation_name, style_name, wire_err},
    },
};
use oblikovati_api::types::{
    DRAWING_VIEW_AUXILIARY, DRAWING_VIEW_BASE, DRAWING_VIEW_DETAIL, DRAWING_VIEW_PROJECTED,
    DRAWING_VIEW_SECTION, FROM_BASE_VIEW_STYLE,
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DomainError, FeatureId};
use std::collections::BTreeMap;

type Values = BTreeMap<String, PanelValue>;

pub(in crate::slices) fn view_tool(
    doc: &DrawingDocument,
    ordinal: u64,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let (sheet, view) = view_at(doc, ordinal)?;
    let kind = match view.kind {
        DRAWING_VIEW_BASE => DrawingCommandKind::BaseView,
        DRAWING_VIEW_PROJECTED => DrawingCommandKind::ProjectedView,
        DRAWING_VIEW_SECTION => DrawingCommandKind::SectionView,
        DRAWING_VIEW_DETAIL => DrawingCommandKind::DetailView,
        DRAWING_VIEW_AUXILIARY => DrawingCommandKind::AuxiliaryView,
        other => {
            return Err(wire_err(
                "editView",
                format!("a view with a panel, got {other:?}"),
            ));
        }
    };
    let target_id = FeatureId::new(ordinal)?;
    let mode = ToolLaunchMode::Edit { target_id };
    let tool = DrawingInteractiveTool::new(spec_for(kind), mode);
    Ok(Box::new(tool.with_values(view_values(doc, sheet, view)?)))
}

/// The view at a one-based position that counts through all sheets, with the index of its sheet.
pub(super) fn view_at(
    doc: &DrawingDocument,
    ordinal: u64,
) -> Result<(usize, &DrawingBaseViewDefinition), DomainError> {
    let sheets = doc.sheets().iter().enumerate();
    let views = sheets.flat_map(|(index, sheet)| sheet.views.iter().map(move |view| (index, view)));
    let found = (1..).zip(views).find(|(position, _)| *position == ordinal);
    let missing = || {
        wire_err(
            "editView",
            format!("a view of the drawing, got number {ordinal}"),
        )
    };
    found.map(|(_, view)| view).ok_or_else(missing)
}

fn view_values(
    doc: &DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
) -> Result<Values, DomainError> {
    let mut values = shared_values(doc, sheet, view)?;
    let Some(parent) = view.parent_view.as_deref() else {
        values.extend(base_values(view));
        return Ok(values);
    };
    values.extend(child_values(view, parent));
    add_shape(&mut values, view, find_view(doc, sheet, parent)?);
    Ok(values)
}

/// The cutting line, the fence, or the edge that the view has on its parent.
fn add_shape(
    values: &mut Values,
    view: &DrawingBaseViewDefinition,
    parent: &DrawingBaseViewDefinition,
) {
    let on_sheet = |[x, y]: [f64; 2]| [x + parent.center_x_mm, y + parent.center_y_mm];
    if let Some(section) = &view.section {
        let kind = view.section_type.as_deref();
        section_values(values, (section, kind), on_sheet);
    } else if let Some(detail) = &view.detail {
        fence_values(values, detail, on_sheet);
    } else {
        // The view keeps only its direction; its edge is not a value that the panel can change.
        values.insert("edge".into(), selection("edge:kept".into()));
    }
}

/// The fields that the panel of each kind of view has.
fn shared_values(
    doc: &DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
) -> Result<Values, DomainError> {
    let views = &doc.sheets()[sheet].views;
    let model = view.resolved_model_reference(views, doc.model_reference());
    let shows_tangent = PanelValue::Toggle(view.display_tangent_edges);
    let mut values = Values::from([
        ("model".into(), PanelValue::Text(model.into())),
        ("label".into(), PanelValue::Toggle(view.show_label())),
        ("tangent".into(), shows_tangent),
        ("name".into(), own_name(view)),
    ]);
    values.extend(label_values(view)?);
    values.extend(view_links::values_of(view));
    let style = label_of_style(style_name(view.resolved_style(views)));
    values.extend(style.map(|label| ("style".into(), choice(label))));
    Ok(values)
}

fn own_name(view: &DrawingBaseViewDefinition) -> PanelValue {
    PanelValue::Text(view.display_identifier().into())
}

/// The fields that only a view without a parent has.
fn base_values(view: &DrawingBaseViewDefinition) -> [(String, PanelValue); 3] {
    let orientation = capitalized(orientation_name(view.orientation));
    let scale = PanelValue::Expression(shown_scale(view.scale));
    [
        ("orientation".into(), choice(&orientation)),
        ("scale".into(), scale),
        ("placement".into(), location(center(view))),
    ]
}

/// The place of a view with a parent, and the fields that can follow the parent.
fn child_values(view: &DrawingBaseViewDefinition, parent: &str) -> [(String, PanelValue); 5] {
    let has_parent_style = view.style == FROM_BASE_VIEW_STYLE;
    [
        ("scale".into(), PanelValue::Text(shown_scale(view.scale))),
        (
            "scale_link".into(),
            PanelValue::Toggle(view.scale_from_base()),
        ),
        ("style_link".into(), PanelValue::Toggle(has_parent_style)),
        ("parent".into(), selection(format!("view:{parent}"))),
        ("location".into(), location(center(view))),
    ]
}

fn center(view: &DrawingBaseViewDefinition) -> [f64; 2] {
    [view.center_x_mm, view.center_y_mm]
}

fn label_values(
    view: &DrawingBaseViewDefinition,
) -> Result<[(String, PanelValue); 2], DomainError> {
    let runs = notes::runs_value(view.label_runs())?;
    let text = PanelValue::Text(view.label_template());
    Ok([("label_text".into(), text), ("label_runs".into(), runs)])
}

pub(super) fn cut_field_values(section: &DrawingSectionSpec) -> Values {
    let depth = match section.depth_mode {
        SectionDepthMode::Full => "Full",
        SectionDepthMode::Distance => "Distance",
    };
    let distance = section.depth_distance_mm.to_string();
    let values = [
        ("depth", choice(depth)),
        ("depth_mm", PanelValue::Expression(distance)),
        ("include_slice", PanelValue::Toggle(section.include_slice)),
        ("only_cut", PanelValue::Toggle(section.slice_whole_part)),
    ];
    values
        .map(|(id, value)| (id.to_owned(), value))
        .into_iter()
        .collect()
}

fn section_values(
    values: &mut Values,
    (section, section_type): (&DrawingSectionSpec, Option<&str>),
    on_sheet: impl Fn([f64; 2]) -> [f64; 2],
) {
    let line = &section.line_points_mm;
    let kind = match section_type {
        Some(HALF_SECTION) => "Half",
        _ if line.len() > 2 => "Stepped",
        _ => "Full",
    };
    values.extend(
        [
            ("start", location(on_sheet(line[0]))),
            ("end", location(on_sheet(line[line.len() - 1]))),
            ("line", choice(kind)),
            ("reverse", PanelValue::Toggle(section.reversed)),
        ]
        .map(|(id, value)| (id.to_owned(), value)),
    );
    values.extend(cut_field_values(section));
}

fn fence_values(
    values: &mut Values,
    detail: &DrawingDetailSpec,
    on_sheet: impl Fn([f64; 2]) -> [f64; 2],
) {
    let ([x, y], [wide, high]) = (detail.fence_center_mm, detail.fence_extents_mm);
    let rim = match detail.fence_shape {
        DetailFenceShape::Circular => [x + wide, y],
        DetailFenceShape::Rectangular => [x + wide, y + high],
    };
    values.insert("center".into(), location(on_sheet([x, y])));
    values.insert("rim".into(), location(on_sheet(rim)));
    values.extend(detail_field_values(detail));
}

/// The fields of a detail that its own window also has.
pub(super) fn detail_field_values(detail: &DrawingDetailSpec) -> Values {
    let fence = match detail.fence_shape {
        DetailFenceShape::Circular => "Circular",
        DetailFenceShape::Rectangular => "Rectangular",
    };
    let cutout = match detail.cutout_shape {
        DetailCutoutShape::Irregular => "Irregular",
        DetailCutoutShape::Smooth => "Smooth",
    };
    let values = [
        ("fence", choice(fence)),
        ("cutout", choice(cutout)),
        ("attach_fence", PanelValue::Toggle(detail.attach_fence)),
        ("full_boundary", PanelValue::Toggle(detail.full_boundary)),
        (
            "connection_line",
            PanelValue::Toggle(detail.connection_line),
        ),
    ];
    let named = values.map(|(id, value)| (id.to_owned(), value));
    named.into_iter().collect()
}

pub(super) fn choice(label: &str) -> PanelValue {
    PanelValue::Choice(label.to_owned())
}

fn selection(tag: String) -> PanelValue {
    PanelValue::Selection(vec![tag])
}

fn location([x, y]: [f64; 2]) -> PanelValue {
    selection(format!("pt2:{x},{y}"))
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}
