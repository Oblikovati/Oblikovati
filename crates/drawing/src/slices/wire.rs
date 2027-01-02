// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `drawing.*` wire router and view handlers over [`DrawingDocument`].

use crate::{
    model::{DrawingBaseViewDefinition, DrawingDocument, DrawingViewLabelEdit, SectionDepthMode},
    models::DrawingModels,
    slices::{
        wire_annotations_ext::{try_dispatch_annotations_or_sketches, try_dispatch_read_only_ext},
        wire_annotations_markup::try_dispatch_markup_annotations,
        wire_derived_views::{handle_add_detail, handle_add_projected, handle_add_section},
        wire_dimensions::{handle_list_dimensions, try_dispatch_dimensions},
        wire_dimensions_ext::{handle_list_retrievable, try_dispatch_dimensions_ext},
        wire_sheet_formats::{try_dispatch_sheet_format_query, try_dispatch_sheet_formats},
        wire_sheets::{dispatch_sheet_wire, dispatch_style_or_annotation},
        wire_view_curves::handle_view_curves,
        wire_views_ext::try_dispatch_views_ext,
    },
};
use oblikovati_api::{
    types::{
        BASE_VIEW_BACK, BASE_VIEW_BOTTOM, BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_LEFT,
        BASE_VIEW_RIGHT, BASE_VIEW_TOP, BaseViewOrientation, DRAWING_VIEW_AUXILIARY,
        DRAWING_VIEW_BASE, DRAWING_VIEW_DETAIL, DRAWING_VIEW_DRAFT, DRAWING_VIEW_PROJECTED,
        DRAWING_VIEW_SECTION, DrawingViewStyle, DrawingViewType, FROM_BASE_VIEW_STYLE,
        HIDDEN_LINE_REMOVED_VIEW_STYLE, HIDDEN_LINE_VIEW_STYLE, SHADED_HIDDEN_LINE_VIEW_STYLE,
        SHADED_VIEW_STYLE, WIREFRAME_VIEW_STYLE,
    },
    wire::{
        AddBaseViewArgs, DeleteViewArgs, DrawingViewInfo, ListDrawingViewsResult,
        METHOD_DRAWING_ADD_DEFAULT_BORDER, METHOD_DRAWING_ADD_SHEET,
        METHOD_DRAWING_DIMENSIONS_LIST, METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE,
        METHOD_DRAWING_EDIT_SHEET, METHOD_DRAWING_LIST_SHEETS, METHOD_DRAWING_REMOVE_SHEET,
        METHOD_DRAWING_SET_ACTIVE_SHEET, METHOD_DRAWING_SET_MODEL_REFERENCE,
        METHOD_DRAWING_SET_SHEET_REVISION, METHOD_DRAWING_SET_TITLE_BLOCK,
        METHOD_DRAWING_VIEWS_ADD_BASE, METHOD_DRAWING_VIEWS_ADD_DETAIL,
        METHOD_DRAWING_VIEWS_ADD_PROJECTED, METHOD_DRAWING_VIEWS_ADD_SECTION,
        METHOD_DRAWING_VIEWS_CURVES, METHOD_DRAWING_VIEWS_DELETE, METHOD_DRAWING_VIEWS_LIST,
        METHOD_DRAWING_VIEWS_ROTATE, METHOD_DRAWING_VIEWS_SET_LABEL, RotateViewArgs,
        SetModelReferenceArgs, SetModelReferenceResult, SetViewLabelArgs, ViewResult,
    },
};
use oblikovati_foundation::DomainError;
use serde::{Serialize, de::DeserializeOwned};

/// Canonical drawing view command methods owned by the Drawing Bounded Context.
pub const DRAWING_COMMAND_METHODS: [&str; 9] = [
    METHOD_DRAWING_SET_MODEL_REFERENCE,
    METHOD_DRAWING_VIEWS_ADD_BASE,
    METHOD_DRAWING_VIEWS_ADD_PROJECTED,
    METHOD_DRAWING_VIEWS_ADD_SECTION,
    METHOD_DRAWING_VIEWS_ADD_DETAIL,
    METHOD_DRAWING_VIEWS_LIST,
    METHOD_DRAWING_VIEWS_DELETE,
    METHOD_DRAWING_VIEWS_ROTATE,
    METHOD_DRAWING_VIEWS_SET_LABEL,
];

const ORIENTATIONS: [(&str, BaseViewOrientation); 7] = [
    ("front", BASE_VIEW_FRONT),
    ("back", BASE_VIEW_BACK),
    ("top", BASE_VIEW_TOP),
    ("bottom", BASE_VIEW_BOTTOM),
    ("left", BASE_VIEW_LEFT),
    ("right", BASE_VIEW_RIGHT),
    ("iso", BASE_VIEW_ISO),
];

const STYLES: [(&str, DrawingViewStyle); 6] = [
    ("hiddenLine", HIDDEN_LINE_VIEW_STYLE),
    ("hiddenLineRemoved", HIDDEN_LINE_REMOVED_VIEW_STYLE),
    ("wireframe", WIREFRAME_VIEW_STYLE),
    ("shaded", SHADED_VIEW_STYLE),
    ("shadedHiddenLine", SHADED_HIDDEN_LINE_VIEW_STYLE),
    ("fromBase", FROM_BASE_VIEW_STYLE),
];

const SHEET_WIRE_METHODS: [&str; 8] = [
    METHOD_DRAWING_LIST_SHEETS,
    METHOD_DRAWING_ADD_SHEET,
    METHOD_DRAWING_REMOVE_SHEET,
    METHOD_DRAWING_EDIT_SHEET,
    METHOD_DRAWING_SET_ACTIVE_SHEET,
    METHOD_DRAWING_SET_TITLE_BLOCK,
    METHOD_DRAWING_SET_SHEET_REVISION,
    METHOD_DRAWING_ADD_DEFAULT_BORDER,
];

/// Dispatch a read-only `drawing.*` wire query without mutating [`DrawingDocument`].
pub(crate) fn dispatch_query(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    source_params: &[(String, oblikovati_foundation::Quantity)],
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    if let Some(reply) = try_dispatch_read_only_ext(doc, method, request_json)
        .or_else(|| try_dispatch_sheet_format_query(doc, models, method, request_json))
    {
        return reply;
    }
    dispatch_core_query(doc, models, source_params, method, request_json)
}

fn dispatch_core_query(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    source_params: &[(String, oblikovati_foundation::Quantity)],
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_DRAWING_VIEWS_LIST => handle_list_views(doc, models),
        METHOD_DRAWING_VIEWS_CURVES => handle_view_curves(doc, models, request_json),
        METHOD_DRAWING_DIMENSIONS_LIST => handle_list_dimensions(doc, models),
        METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE => {
            handle_list_retrievable(doc, source_params, request_json)
        }
        _ => crate::slices::wire_sheets::dispatch_read_only(doc, models, method),
    }
}

/// Dispatch one canonical `drawing.*` wire request against a live [`DrawingDocument`].
pub(crate) fn dispatch_wire(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    source_params: &[(String, oblikovati_foundation::Quantity)],
    method: &str,
    request_json: &str,
) -> Result<String, DomainError> {
    if DRAWING_COMMAND_METHODS.contains(&method) {
        return dispatch_view_wire(doc, models, method, request_json);
    }
    if SHEET_WIRE_METHODS.contains(&method) {
        return dispatch_sheet_wire(doc, method, request_json);
    }
    if let Some(reply) = try_dispatch_ext_wire(doc, models, source_params, method, request_json) {
        return reply;
    }
    dispatch_style_or_annotation(doc, models, method, request_json)
}

fn try_dispatch_ext_wire(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    source_params: &[(String, oblikovati_foundation::Quantity)],
    method: &str,
    request_json: &str,
) -> Option<Result<String, DomainError>> {
    try_dispatch_sheet_formats(doc, method, request_json)
        .or_else(|| try_dispatch_views_ext(doc, models, method, request_json))
        .or_else(|| try_dispatch_dimensions(doc, models, method, request_json))
        .or_else(|| try_dispatch_dimensions_ext(doc, models, source_params, method, request_json))
        .or_else(|| try_dispatch_annotations_or_sketches(doc, method, request_json))
        .or_else(|| try_dispatch_markup_annotations(doc, models, method, request_json))
}

fn dispatch_view_wire(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    match method {
        METHOD_DRAWING_SET_MODEL_REFERENCE => handle_set_model_ref(doc, json),
        METHOD_DRAWING_VIEWS_ADD_BASE => handle_add_base_view(doc, models, json),
        METHOD_DRAWING_VIEWS_ADD_PROJECTED => handle_add_projected(doc, models, json),
        METHOD_DRAWING_VIEWS_ADD_SECTION => handle_add_section(doc, models, json),
        METHOD_DRAWING_VIEWS_ADD_DETAIL => handle_add_detail(doc, models, json),
        METHOD_DRAWING_VIEWS_LIST => handle_list_views(doc, models),
        METHOD_DRAWING_VIEWS_DELETE => handle_delete_view(doc, models, json),
        METHOD_DRAWING_VIEWS_ROTATE => handle_rotate_view(doc, models, json),
        _ => handle_set_view_label(doc, models, json),
    }
}

fn handle_set_model_ref(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: SetModelReferenceArgs = decode_json(METHOD_DRAWING_SET_MODEL_REFERENCE, json)?;
    doc.set_model_reference(&args.full_document_name)
        .map_err(|e| wire_err("modelRef", e))?;
    encode_json(&SetModelReferenceResult {
        model_reference: doc.model_reference().into(),
    })
}

fn handle_add_base_view(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddBaseViewArgs = decode_json(METHOD_DRAWING_VIEWS_ADD_BASE, json)?;
    let def = build_base_view_def(doc, &args)?;
    let counts = project_counts(&doc.sheets()[doc.active_sheet()].views, &def, models)?;
    doc.add_base_view_definition(doc.active_sheet(), def.clone())
        .map_err(|e| wire_err("addBase", e))?;
    encode_json(&ViewResult {
        view: to_view_info(&def, counts),
    })
}

fn build_base_view_def(
    doc: &DrawingDocument,
    args: &AddBaseViewArgs,
) -> Result<DrawingBaseViewDefinition, DomainError> {
    let orient = parse_orientation(&args.orientation)?;
    let style = parse_style(&args.style)?;
    let name = next_view_name(doc, &args.name);
    let scale = if args.scale <= 0.0 { 1.0 } else { args.scale };
    let mut def =
        DrawingBaseViewDefinition::new(&name, orient, scale, [args.center_xmm, args.center_ymm])
            .map_err(|e| wire_err("addBase", e))?;
    def.style = style;
    Ok(def)
}

pub(super) fn next_view_name(doc: &DrawingDocument, requested: &str) -> String {
    if !requested.is_empty() {
        return requested.into();
    }
    let views = &doc.sheets()[doc.active_sheet()].views;
    // After a delete, the number of views can be the number of a view that is still there.
    let mut number = views.len() + 1;
    let is_used = |name: String| {
        let mut names = views
            .iter()
            .flat_map(|view| view.overlays.iter().map(|it| &it.name).chain([&view.name]));
        names.any(|used| *used == name)
    };
    while is_used(format!("VIEW:{number}")) {
        number += 1;
    }
    format!("VIEW:{number}")
}

pub(super) fn handle_list_views(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
) -> Result<String, DomainError> {
    let sheet = &doc.sheets()[doc.active_sheet()];
    if sheet.views.is_empty() {
        return encode_json(&ListDrawingViewsResult { views: None });
    }
    let mut views = Vec::with_capacity(sheet.views.len());
    for v in &sheet.views {
        views.push(to_view_info(v, project_counts(&sheet.views, v, models)?));
    }
    encode_json(&ListDrawingViewsResult { views: Some(views) })
}

fn handle_delete_view(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: DeleteViewArgs = decode_json(METHOD_DRAWING_VIEWS_DELETE, json)?;
    doc.remove_view(doc.active_sheet(), &args.name)
        .map_err(|e| wire_err("deleteView", e))?;
    handle_list_views(doc, models)
}

fn handle_rotate_view(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: RotateViewArgs = decode_json(METHOD_DRAWING_VIEWS_ROTATE, json)?;
    let sheet = doc.active_sheet();
    doc.rotate_view(sheet, &args.name, args.angle_deg)
        .map_err(|e| wire_err("rotateView", e))?;
    let view = find_view(doc, sheet, &args.name)?;
    encode_json(&ViewResult {
        view: to_view_info(
            view,
            project_counts(&doc.sheets()[doc.active_sheet()].views, view, models)?,
        ),
    })
}

fn handle_set_view_label(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetViewLabelArgs = decode_json(METHOD_DRAWING_VIEWS_SET_LABEL, json)?;
    let sheet = doc.active_sheet();
    doc.set_view_label(sheet, &args.name, to_label_edit(&args))
        .map_err(|e| wire_err("setLabel", e))?;
    let view = find_view(doc, sheet, &args.name)?;
    encode_json(&ViewResult {
        view: to_view_info(
            view,
            project_counts(&doc.sheets()[doc.active_sheet()].views, view, models)?,
        ),
    })
}

fn to_label_edit(args: &SetViewLabelArgs) -> DrawingViewLabelEdit<'_> {
    let position_mm = args
        .label_xmm
        .as_deref()
        .copied()
        .zip(args.label_ymm.as_deref().copied())
        .map(|(x, y)| [x, y]);
    DrawingViewLabelEdit {
        text: args.text.as_deref().map(String::as_str),
        show_label: args.show_label.as_deref().copied(),
        show_name: args.show_name.as_deref().copied(),
        show_scale: args.show_scale.as_deref().copied(),
        position_mm,
    }
}

pub(super) fn find_view<'a>(
    doc: &'a DrawingDocument,
    sheet: usize,
    name: &str,
) -> Result<&'a DrawingBaseViewDefinition, DomainError> {
    doc.sheets()[sheet]
        .views
        .iter()
        .find(|v| v.name == name)
        .ok_or_else(|| wire_err("view", format!("existing view {name:?}")))
}

pub(super) fn parse_orientation(raw: &str) -> Result<BaseViewOrientation, DomainError> {
    if raw.is_empty() {
        return Ok(BASE_VIEW_FRONT);
    }
    ORIENTATIONS
        .iter()
        .find(|(k, _)| *k == raw)
        .map(|(_, v)| *v)
        .ok_or_else(|| wire_err("orientation", format!("canonical orientation, got {raw:?}")))
}

pub(super) fn parse_style(raw: &str) -> Result<DrawingViewStyle, DomainError> {
    if raw.is_empty() {
        return Ok(HIDDEN_LINE_VIEW_STYLE);
    }
    STYLES
        .iter()
        .find(|(k, _)| *k == raw)
        .map(|(_, v)| *v)
        .ok_or_else(|| wire_err("style", format!("canonical style, got {raw:?}")))
}

pub(super) fn project_counts(
    views: &[DrawingBaseViewDefinition],
    view: &DrawingBaseViewDefinition,
    models: &DrawingModels<'_>,
) -> Result<[usize; 2], DomainError> {
    if view.draft_size_mm.is_some() {
        return Ok([4, 0]);
    }
    let shown = models.project(views, view)?;
    Ok(shown.map_or([0, 0], |shown| [shown.visible_count, shown.hidden_count]))
}

pub(super) fn to_view_info(
    view: &DrawingBaseViewDefinition,
    counts: [usize; 2],
) -> DrawingViewInfo {
    let mut info = base_view_info(view, counts);
    populate_view_display_and_alignment(&mut info, view);
    populate_section(&mut info, view);
    info.letter = letter(view).to_owned();
    let breaks = view.breaks.iter().map(|own| own.name.clone());
    info.break_names = (!view.breaks.is_empty()).then(|| breaks.collect());
    info
}

fn base_view_info(view: &DrawingBaseViewDefinition, counts: [usize; 2]) -> DrawingViewInfo {
    DrawingViewInfo {
        name: view.name.clone(),
        type_: view_type_name(view.kind).into(),
        projected: view.kind == DRAWING_VIEW_PROJECTED,
        base_view: view.parent_view.clone().unwrap_or_default(),
        orientation: orientation_name(view.orientation).into(),
        style: style_name(view.style).into(),
        scale: view.scale,
        center_xmm: view.center_x_mm,
        center_ymm: view.center_y_mm,
        rotation_deg: view.rotation_deg,
        visible_count: counts[0] as i64,
        hidden_count: counts[1] as i64,
        ..DrawingViewInfo::default()
    }
}

/// The letter of a section or a detail view on its parent and in its caption.
fn letter(view: &DrawingBaseViewDefinition) -> &str {
    let section = view.section.as_ref().map(|own| own.identifier.as_str());
    let detail = view.detail.as_ref().map(|own| own.identifier.as_str());
    section.or(detail).unwrap_or_default()
}

fn populate_section(info: &mut DrawingViewInfo, view: &DrawingBaseViewDefinition) {
    let Some(section) = &view.section else {
        return;
    };
    info.section_reverse = section.reversed;
    info.section_type = view.section_type.clone().unwrap_or_default();
    if section.depth_mode == SectionDepthMode::Distance {
        info.section_depth_mm = section.depth_distance_mm;
    }
}

fn populate_view_display_and_alignment(
    info: &mut DrawingViewInfo,
    view: &DrawingBaseViewDefinition,
) {
    info.crop_count = i64::from(view.crop.is_some());
    info.display_tangent_edges = view.display_tangent_edges;
    populate_view_alignment(info, view);
    info.label = if view.show_label() {
        view.label()
    } else {
        String::new()
    };
    [info.label_xmm, info.label_ymm] = view.label_position_mm();
    (info.show_label, info.show_name, info.show_scale) =
        (view.show_label(), view.show_name(), view.show_scale());
}

fn populate_view_alignment(info: &mut DrawingViewInfo, view: &DrawingBaseViewDefinition) {
    // A projected view is in line with its parent until the user breaks the line.
    let parent = view
        .parent_view
        .as_ref()
        .filter(|_| view.kind == DRAWING_VIEW_PROJECTED && !view.alignment_broken);
    let anchor = view.aligned_to.as_ref().or(parent);
    info.aligned = anchor.is_some();
    info.aligned_to = anchor.cloned().unwrap_or_default();
    info.alignment = view.alignment.clone().unwrap_or_default();
    info.justification = view.justification.clone().unwrap_or_default();
}

fn view_type_name(kind: DrawingViewType) -> &'static str {
    [
        (DRAWING_VIEW_PROJECTED, "projected"),
        (DRAWING_VIEW_SECTION, "section"),
        (DRAWING_VIEW_DETAIL, "detail"),
        (DRAWING_VIEW_AUXILIARY, "auxiliary"),
        (DRAWING_VIEW_DRAFT, "draft"),
        (DRAWING_VIEW_BASE, "base"),
    ]
    .into_iter()
    .find(|(k, _)| *k == kind)
    .map_or("base", |(_, name)| name)
}

pub(super) fn orientation_name(orientation: BaseViewOrientation) -> &'static str {
    ORIENTATIONS
        .iter()
        .find(|(_, k)| *k == orientation)
        .map_or("front", |(n, _)| *n)
}

pub(super) fn style_name(style: DrawingViewStyle) -> &'static str {
    STYLES
        .iter()
        .find(|(_, k)| *k == style)
        .map_or("hiddenLine", |(n, _)| *n)
}

pub(super) fn decode_json<T: DeserializeOwned>(subject: &str, raw: &str) -> Result<T, DomainError> {
    serde_json::from_str(raw).map_err(|e| wire_err(subject, e))
}

pub(super) fn encode_json<T: Serialize>(value: &T) -> Result<String, DomainError> {
    serde_json::to_string(value).map_err(|e| wire_err("encode", e))
}

pub(super) fn wire_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("drawing.wire.{subject}"),
        expected: detail.to_string(),
    }
}
