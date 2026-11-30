// SPDX-License-Identifier: GPL-2.0-only
//! Route all 14 `drawingDimensions.*` wire methods.
use super::dimension_builders::{
    build_angular, build_arc_length, build_linear, build_radial, find_view,
};
use super::dimension_dto::{
    apply_wire_inspection, apply_wire_tolerance, dimension_info, list_dimensions_result,
    measure_linear, parse_ordinate_args, parse_set_points,
};
use super::{active_drawing, api_error, commit_drawing, require_not_deferred};
use oblikovati_api::{
    Error,
    types::DOCUMENT_PART,
    wire::{
        self, AddAngularDimensionArgs, AddArcLengthDimensionArgs, AddDimensionSetArgs,
        AddLinearDimensionArgs, AddOrdinateDimensionsArgs, AddRadialDimensionArgs,
        DeleteDimensionArgs, DimensionResult, DimensionSetResult, ListRetrievableDimensionsArgs,
        RetrievableDimensionInfo, RetrievableDimensionsResult, RetrieveDimensionsArgs,
        RetrievedDimensionsResult, SetDimensionInspectionArgs, SetDimensionTextStyleArgs,
        SetDimensionToleranceArgs,
    },
};
use oblikovati_model::drawing::{
    DrawingBaseViewDefinition, DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let (owner, drawing_ref) = active_drawing(files)?;
    let mut drawing = drawing_ref.clone();
    if method == wire::METHOD_DRAWING_DIMENSIONS_LIST {
        if !request.is_empty() {
            crate::decode::<oblikovati_api::json::EmptyObject>(method, request)?;
        }
        return crate::encode(&list_dimensions_result(&drawing));
    }
    if method == wire::METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE {
        let args: ListRetrievableDimensionsArgs = crate::decode(method, request)?;
        return list_retrievable(files, owner, &drawing, &args.view_name);
    }
    require_not_deferred(files, owner, "dimensions")?;
    match method {
        wire::METHOD_DRAWING_DIMENSIONS_ADD_LINEAR => {
            let args: AddLinearDimensionArgs = crate::decode(method, request)?;
            let dim = build_linear(&drawing, &args)?;
            commit_one(files, owner, drawing, dim)
        }
        wire::METHOD_DRAWING_DIMENSIONS_ADD_RADIAL => {
            let args: AddRadialDimensionArgs = crate::decode(method, request)?;
            let dim = build_radial(&drawing, &args)?;
            commit_one(files, owner, drawing, dim)
        }
        wire::METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR => {
            let args: AddAngularDimensionArgs = crate::decode(method, request)?;
            let dim = build_angular(&drawing, &args)?;
            commit_one(files, owner, drawing, dim)
        }
        wire::METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH => {
            let args: AddArcLengthDimensionArgs = crate::decode(method, request)?;
            let dim = build_arc_length(&drawing, &args)?;
            commit_one(files, owner, drawing, dim)
        }
        wire::METHOD_DRAWING_DIMENSIONS_ADD_BASELINE => {
            let args: AddDimensionSetArgs = crate::decode(method, request)?;
            add_set(files, owner, drawing, &args, true)
        }
        wire::METHOD_DRAWING_DIMENSIONS_ADD_CHAIN => {
            let args: AddDimensionSetArgs = crate::decode(method, request)?;
            add_set(files, owner, drawing, &args, false)
        }
        wire::METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE => {
            let args: AddOrdinateDimensionsArgs = crate::decode(method, request)?;
            add_ordinate(files, owner, drawing, &args)
        }
        wire::METHOD_DRAWING_DIMENSIONS_DELETE => {
            let args: DeleteDimensionArgs = crate::decode(method, request)?;
            let removed = drawing
                .delete_drawing_dimension(drawing.active_sheet(), &args.name)
                .map_err(api_error)?;
            if !removed {
                return Err(Error(format!(
                    "drawing: no dimension named {:?}",
                    args.name
                )));
            }
            let reply = crate::encode(&list_dimensions_result(&drawing))?;
            commit_drawing(files, owner, "Delete Dimension", drawing)?;
            Ok(reply)
        }
        wire::METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE => {
            let args: SetDimensionTextStyleArgs = crate::decode(method, request)?;
            edit_dimension(files, owner, drawing, &args.name, |dim| {
                if let Some(prefix) = args.prefix {
                    dim.prefix = *prefix;
                }
                if let Some(suffix) = args.suffix {
                    dim.suffix = *suffix;
                }
                if let Some(override_text) = args.override_text {
                    dim.override_displayed_value = !override_text.is_empty();
                    dim.displayed_value_override = *override_text;
                }
                if let Some(hide) = args.hide_value {
                    dim.hide_dimension_value = *hide;
                }
                if let Some(dual) = args.dual_unit {
                    dim.dual_unit = *dual;
                }
                Ok(())
            })
        }
        wire::METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE => {
            let args: SetDimensionToleranceArgs = crate::decode(method, request)?;
            edit_dimension(files, owner, drawing, &args.name, |dim| {
                apply_wire_tolerance(dim, &args.tolerance)
            })
        }
        wire::METHOD_DRAWING_DIMENSIONS_SET_INSPECTION => {
            let args: SetDimensionInspectionArgs = crate::decode(method, request)?;
            edit_dimension(files, owner, drawing, &args.name, |dim| {
                apply_wire_inspection(dim, &args.inspection)
            })
        }
        wire::METHOD_DRAWING_DIMENSIONS_RETRIEVE => {
            let args: RetrieveDimensionsArgs = crate::decode(method, request)?;
            retrieve(files, owner, drawing, &args)
        }
        _ => Err(Error(format!(
            "method {method:?}: expected a drawing dimension route"
        ))),
    }
}

fn commit_one<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    dim: DrawingDimensionDefinition,
) -> Result<Vec<u8>, Error> {
    let sheet = drawing.active_sheet();
    let name = drawing
        .add_drawing_dimension(sheet, dim)
        .map_err(api_error)?;
    let stored = drawing
        .dimensions_on_sheet(sheet)
        .into_iter()
        .find(|d| d.name == name)
        .cloned()
        .ok_or_else(|| Error(format!("drawing: added dimension {name:?} missing")))?;
    let reply = crate::encode(&DimensionResult {
        dimension: dimension_info(&stored),
    })?;
    commit_drawing(files, owner, "Add Dimension", drawing)?;
    Ok(reply)
}

fn edit_dimension<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    name: &str,
    mutate: impl FnOnce(&mut DrawingDimensionDefinition) -> Result<(), Error>,
) -> Result<Vec<u8>, Error> {
    let sheet = drawing.active_sheet();
    let mut dim = drawing
        .dimensions_on_sheet(sheet)
        .into_iter()
        .find(|d| d.name == name)
        .cloned()
        .ok_or_else(|| Error(format!("drawing: no dimension named {name:?}")))?;
    mutate(&mut dim)?;
    drawing
        .update_drawing_dimension(sheet, dim)
        .map_err(api_error)?;
    let reply = crate::encode(&list_dimensions_result(&drawing))?;
    commit_drawing(files, owner, "Edit Dimension", drawing)?;
    Ok(reply)
}

fn add_set<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    args: &AddDimensionSetArgs,
    is_baseline: bool,
) -> Result<Vec<u8>, Error> {
    let view = find_view(&drawing, &args.view_name)?.clone();
    let (kind, spelling, pts) = parse_set_points(args)?;
    let sheet = drawing.active_sheet();
    let set_id = if is_baseline {
        Some(drawing.next_baseline_set_id(sheet))
    } else {
        None
    };
    let mut created = Vec::new();
    for i in 1..pts.len() {
        let a = if is_baseline { pts[0] } else { pts[i - 1] };
        let b = pts[i];
        let value_mm = measure_linear(kind, a, b, view.scale);
        let offset = if is_baseline { 10.0 * (i as f64) } else { 10.0 };
        let mut dim = DrawingDimensionDefinition::new(
            "",
            &view.name,
            kind,
            a,
            b,
            [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5 + offset],
            value_mm,
        );
        dim.wire_type = Some(spelling.into());
        dim.baseline_set_id = set_id.clone();
        let name = drawing
            .add_drawing_dimension(sheet, dim)
            .map_err(api_error)?;
        if let Some(stored) = drawing
            .dimensions_on_sheet(sheet)
            .into_iter()
            .find(|d| d.name == name)
        {
            created.push(dimension_info(stored));
        }
    }
    commit_drawing(files, owner, "Add Dimension", drawing)?;
    crate::encode(&DimensionSetResult {
        dimensions: Some(created),
    })
}

fn add_ordinate<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    args: &AddOrdinateDimensionsArgs,
) -> Result<Vec<u8>, Error> {
    let view = find_view(&drawing, &args.view_name)?.clone();
    let parsed = parse_ordinate_args(args)?;
    let sheet = drawing.active_sheet();
    let kind = if parsed.horizontal {
        DrawingDimensionKind::LinearHorizontal
    } else {
        DrawingDimensionKind::LinearVertical
    };
    let mut created = Vec::new();
    for pt in parsed.points {
        let value_mm = measure_linear(kind, parsed.datum, pt, view.scale);
        let mut dim = DrawingDimensionDefinition::new(
            "",
            &view.name,
            kind,
            parsed.datum,
            pt,
            [pt[0], pt[1] + 8.0],
            value_mm,
        );
        dim.wire_type = Some("ordinate".into());
        let name = drawing
            .add_drawing_dimension(sheet, dim)
            .map_err(api_error)?;
        if let Some(stored) = drawing
            .dimensions_on_sheet(sheet)
            .into_iter()
            .find(|d| d.name == name)
        {
            created.push(dimension_info(stored));
        }
    }
    commit_drawing(files, owner, "Add Dimension", drawing)?;
    crate::encode(&DimensionSetResult {
        dimensions: Some(created),
    })
}

fn list_retrievable<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    drawing: &DrawingDocument,
    view_name: &str,
) -> Result<Vec<u8>, Error> {
    let view = find_view(drawing, view_name)?;
    let items = collect_retrievable(files, owner, drawing, view)?;
    crate::encode(&RetrievableDimensionsResult {
        dimensions: Some(items),
    })
}

fn retrieve<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    mut drawing: DrawingDocument,
    args: &RetrieveDimensionsArgs,
) -> Result<Vec<u8>, Error> {
    let view = find_view(&drawing, &args.view_name)?.clone();
    let candidates = collect_retrievable(files, owner, &drawing, &view)?;
    let selected: Vec<RetrievableDimensionInfo> = match args.names.as_deref() {
        Some(names) if !names.is_empty() => candidates
            .into_iter()
            .filter(|c| names.iter().any(|n| n == &c.name))
            .collect(),
        _ => candidates,
    };
    let sheet = drawing.active_sheet();
    let offset = if args.offset_mm != 0.0 {
        args.offset_mm
    } else {
        12.0
    };
    let mut created = Vec::new();
    for (idx, item) in selected.into_iter().enumerate() {
        let y = item.sheet_y + offset + (idx as f64) * 6.0;
        let mut dim = DrawingDimensionDefinition::new(
            "",
            &view.name,
            DrawingDimensionKind::LinearHorizontal,
            [item.sheet_x, item.sheet_y],
            [item.sheet_x + item.value_mm * view.scale, item.sheet_y],
            [item.sheet_x, y],
            item.value_mm,
        );
        dim.wire_type = Some("horizontal".into());
        dim.retrieved_from = Some(item.name);
        let name = drawing
            .add_drawing_dimension(sheet, dim)
            .map_err(api_error)?;
        if let Some(stored) = drawing
            .dimensions_on_sheet(sheet)
            .into_iter()
            .find(|d| d.name == name)
        {
            created.push(dimension_info(stored));
        }
    }
    commit_drawing(files, owner, "Retrieve Dimensions", drawing)?;
    crate::encode(&RetrievedDimensionsResult {
        dimensions: Some(created),
    })
}

fn collect_retrievable<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    drawing: &DrawingDocument,
    view: &DrawingBaseViewDefinition,
) -> Result<Vec<RetrievableDimensionInfo>, Error> {
    let reference = drawing.model_reference();
    let source = match files.drawing_reference(owner, reference) {
        Some(id) => Some(id),
        None => files
            .resolve_parameter_source(reference)
            .map_err(api_error)?,
    };
    let Some(source) = source else {
        return Ok(Vec::new());
    };
    if files.document_type(source).map_err(api_error)? != DOCUMENT_PART {
        return Ok(Vec::new());
    }
    let session = files.workspace().session(source).map_err(api_error)?;
    let params = &session.snapshot().parameters;
    let mut out = Vec::new();
    for (idx, id) in params.ids().iter().enumerate() {
        let Some(record) = params.get(*id) else {
            continue;
        };
        if let Some(oblikovati_model::parameter::ParameterValue::Numeric(q)) =
            &record.last_good_value
            && q.value.is_finite()
            && q.value > 0.0
        {
            out.push(RetrievableDimensionInfo {
                name: record.name.clone(),
                value_mm: q.value * 10.0,
                sheet_x: view.center_x_mm,
                sheet_y: view.center_y_mm + (idx as f64) * 5.0,
            });
        }
    }
    Ok(out)
}
