// SPDX-License-Identifier: GPL-2.0-only
//! Route the 13 extended `drawingViews.*` wire methods.
use super::{active_drawing, api_error, commit_drawing, require_not_deferred, views_ops};
use oblikovati_api::{
    Error,
    types::DOCUMENT_PART,
    wire::{
        self, AddAuxiliaryViewArgs, AddBreakViewArgs, AddBreakoutViewArgs, AddDetailViewArgs,
        AddDraftViewArgs, AddProjectedViewArgs, AddSectionViewArgs, AddSliceViewArgs,
        AddViewCropArgs, AlignViewArgs, DrawingCurveSegment, ListDrawingViewsResult,
        RemoveViewCropArgs, SetViewDisplayArgs, ViewCurvesArgs, ViewCurvesResult, ViewResult,
    },
};
use oblikovati_model::drawing::{DrawingBaseViewDefinition, DrawingDocument};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn crate::DrawingViewProjectionAccess>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let (owner, drawing_ref) = active_drawing(files)?;
    let mut drawing = drawing_ref.clone();
    if method == wire::METHOD_DRAWING_VIEWS_CURVES {
        let args: ViewCurvesArgs = crate::decode(method, request)?;
        return view_curves(files, backend, replay, owner, &drawing, &args.view);
    }
    require_not_deferred(files, owner, "views")?;
    match method {
        wire::METHOD_DRAWING_VIEWS_ADD_PROJECTED => {
            let args: AddProjectedViewArgs = crate::decode(method, request)?;
            let view = views_ops::build_projected(&drawing, &args)?;
            commit_new_view(files, backend, replay, owner, drawing, view)
        }
        wire::METHOD_DRAWING_VIEWS_ADD_AUXILIARY => {
            let args: AddAuxiliaryViewArgs = crate::decode(method, request)?;
            let view = views_ops::build_auxiliary(&drawing, &args)?;
            commit_new_view(files, backend, replay, owner, drawing, view)
        }
        wire::METHOD_DRAWING_VIEWS_ADD_SECTION => {
            let args: AddSectionViewArgs = crate::decode(method, request)?;
            let view = views_ops::build_section(&drawing, &args)?;
            commit_new_view(files, backend, replay, owner, drawing, view)
        }
        wire::METHOD_DRAWING_VIEWS_ADD_DETAIL => {
            let args: AddDetailViewArgs = crate::decode(method, request)?;
            let view = views_ops::build_detail(&drawing, &args)?;
            commit_new_view(files, backend, replay, owner, drawing, view)
        }
        wire::METHOD_DRAWING_VIEWS_ADD_BREAK => {
            let args: AddBreakViewArgs = crate::decode(method, request)?;
            let view = views_ops::build_break(&drawing, &args)?;
            commit_new_view(files, backend, replay, owner, drawing, view)
        }
        wire::METHOD_DRAWING_VIEWS_ADD_SLICE => {
            let args: AddSliceViewArgs = crate::decode(method, request)?;
            let view = views_ops::build_slice(&drawing, &args)?;
            commit_new_view(files, backend, replay, owner, drawing, view)
        }
        wire::METHOD_DRAWING_VIEWS_ADD_BREAKOUT => {
            let args: AddBreakoutViewArgs = crate::decode(method, request)?;
            let view = views_ops::build_breakout(&drawing, &args)?;
            commit_new_view(files, backend, replay, owner, drawing, view)
        }
        wire::METHOD_DRAWING_VIEWS_ADD_DRAFT => {
            let args: AddDraftViewArgs = crate::decode(method, request)?;
            let view = views_ops::build_draft(&drawing, &args)?;
            commit_new_view(files, backend, replay, owner, drawing, view)
        }
        wire::METHOD_DRAWING_VIEWS_SET_DISPLAY => {
            let args: SetViewDisplayArgs = crate::decode(method, request)?;
            if let Some(display) = args.display_tangent_edges {
                drawing
                    .set_view_display_tangent_edges(drawing.active_sheet(), &args.name, *display)
                    .map_err(api_error)?;
                let reply = list_views(files, backend, replay, owner, &drawing)?;
                commit_drawing(files, owner, "Edit View Display", drawing)?;
                return Ok(reply);
            }
            list_views(files, backend, replay, owner, &drawing)
        }
        wire::METHOD_DRAWING_VIEWS_ALIGN => {
            let args: AlignViewArgs = crate::decode(method, request)?;
            let justification = views_ops::parse_justification(&args.justification)?;
            drawing
                .align_view(
                    drawing.active_sheet(),
                    &args.name,
                    &args.anchor_view,
                    &args.alignment,
                    justification,
                )
                .map_err(api_error)?;
            let reply = list_views(files, backend, replay, owner, &drawing)?;
            commit_drawing(files, owner, "Align View", drawing)?;
            Ok(reply)
        }
        wire::METHOD_DRAWING_VIEWS_ADD_CROP => {
            let args: AddViewCropArgs = crate::decode(method, request)?;
            let spec = views_ops::build_crop_spec(&drawing, &args)?;
            drawing
                .set_view_crop(drawing.active_sheet(), &args.view, spec)
                .map_err(api_error)?;
            let reply = list_views(files, backend, replay, owner, &drawing)?;
            commit_drawing(files, owner, "Crop View", drawing)?;
            Ok(reply)
        }
        wire::METHOD_DRAWING_VIEWS_REMOVE_CROP => {
            let args: RemoveViewCropArgs = crate::decode(method, request)?;
            drawing
                .remove_view_crop(drawing.active_sheet(), &args.view)
                .map_err(api_error)?;
            let reply = list_views(files, backend, replay, owner, &drawing)?;
            commit_drawing(files, owner, "Remove Crop", drawing)?;
            Ok(reply)
        }
        _ => Err(Error(format!(
            "method {method:?}: expected an extended drawing view route"
        ))),
    }
}

fn commit_new_view<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn crate::DrawingViewProjectionAccess>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    owner: u64,
    mut drawing: DrawingDocument,
    view: DrawingBaseViewDefinition,
) -> Result<Vec<u8>, Error> {
    let counts = project_view_counts(files, backend, replay, owner, &drawing, &view)?;
    let info = crate::drawing_views::view_info(&view, counts)?;
    drawing
        .add_view_definition(drawing.active_sheet(), view)
        .map_err(api_error)?;
    commit_drawing(files, owner, "Add View", drawing)?;
    crate::encode(&ViewResult { view: info })
}

fn list_views<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn crate::DrawingViewProjectionAccess>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    owner: u64,
    drawing: &DrawingDocument,
) -> Result<Vec<u8>, Error> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    if sheet.views.is_empty() {
        return crate::encode(&ListDrawingViewsResult { views: None });
    }
    let counts = project_all_view_counts(files, backend, replay, owner, drawing)?;
    let infos = sheet
        .views
        .iter()
        .zip(counts)
        .map(|(view, c)| crate::drawing_views::view_info(view, c))
        .collect::<Result<Vec<_>, _>>()?;
    crate::encode(&ListDrawingViewsResult { views: Some(infos) })
}

fn project_all_view_counts<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn crate::DrawingViewProjectionAccess>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    owner: u64,
    drawing: &DrawingDocument,
) -> Result<Vec<[usize; 2]>, Error> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let name = drawing.model_reference();
    let source = match files.drawing_reference(owner, name) {
        Some(id) => Some(id),
        None => files.resolve_parameter_source(name).map_err(api_error)?,
    };
    let (Some(backend), Some(source)) = (backend, source) else {
        return Ok(sheet
            .views
            .iter()
            .map(|v| {
                if v.draft_size_mm.is_some() {
                    [4, 0]
                } else {
                    [0, 0]
                }
            })
            .collect());
    };
    if files.document_type(source).map_err(api_error)? != DOCUMENT_PART {
        return Ok(sheet
            .views
            .iter()
            .map(|v| {
                if v.draft_size_mm.is_some() {
                    [4, 0]
                } else {
                    [0, 0]
                }
            })
            .collect());
    }
    crate::with_current_drawing_part(files, backend, replay, source, |history, guid, part| {
        sheet
            .views
            .iter()
            .map(|v| {
                if v.draft_size_mm.is_some() {
                    Ok([4, 0])
                } else {
                    backend.counts_current(history, guid, v, part)
                }
            })
            .collect()
    })
    .map_err(Error)
}

fn project_view_counts<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn crate::DrawingViewProjectionAccess>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    owner: u64,
    drawing: &DrawingDocument,
    view: &DrawingBaseViewDefinition,
) -> Result<[usize; 2], Error> {
    if let Some([_, _]) = view.draft_size_mm {
        return Ok([4, 0]);
    }
    let name = drawing.model_reference();
    let source = match files.drawing_reference(owner, name) {
        Some(id) => Some(id),
        None => files.resolve_parameter_source(name).map_err(api_error)?,
    };
    let (Some(backend), Some(source)) = (backend, source) else {
        return Ok([0, 0]);
    };
    if files.document_type(source).map_err(api_error)? != DOCUMENT_PART {
        return Ok([0, 0]);
    }
    crate::with_current_drawing_part(files, backend, replay, source, |history, guid, part| {
        backend.counts_current(history, guid, view, part)
    })
    .map_err(Error)
}

fn view_curves<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn crate::DrawingViewProjectionAccess>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    owner: u64,
    drawing: &DrawingDocument,
    view_name: &str,
) -> Result<Vec<u8>, Error> {
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let view = sheet
        .views
        .iter()
        .find(|v| v.name == view_name)
        .ok_or_else(|| Error(format!("drawing: no view named {view_name:?}")))?;
    if let Some([w, h]) = view.draft_size_mm {
        let [cx, cy] = [view.center_x_mm, view.center_y_mm];
        let (hw, hh) = (w * 0.5, h * 0.5);
        let corners = [
            [cx - hw, cy - hh],
            [cx + hw, cy - hh],
            [cx + hw, cy + hh],
            [cx - hw, cy + hh],
        ];
        let segments: Vec<DrawingCurveSegment> = (0..4)
            .map(|i| {
                let a = corners[i];
                let b = corners[(i + 1) % 4];
                DrawingCurveSegment {
                    ax: a[0],
                    ay: a[1],
                    bx: b[0],
                    by: b[1],
                    visible: true,
                    kind: "edge".into(),
                    ..Default::default()
                }
            })
            .collect();
        return crate::encode(&ViewCurvesResult {
            segments: Some(segments),
        });
    }
    let name = drawing.model_reference();
    let source = match files.drawing_reference(owner, name) {
        Some(id) => Some(id),
        None => files.resolve_parameter_source(name).map_err(api_error)?,
    };
    let mut segments = Vec::new();
    if let (Some(backend), Some(source)) = (backend, source)
        && files.document_type(source).map_err(api_error)? == DOCUMENT_PART
    {
        let lines = crate::with_current_drawing_part(
            files,
            backend,
            replay,
            source,
            |history, guid, part| backend.saved_lines_current(history, guid, view, part),
        )
        .map_err(Error)?;
        for line in lines {
            for pair in line.points.windows(2) {
                segments.push(DrawingCurveSegment {
                    ax: pair[0][0],
                    ay: pair[0][1],
                    bx: pair[1][0],
                    by: pair[1][1],
                    visible: !line.hidden,
                    kind: "edge".into(),
                    ..Default::default()
                });
            }
        }
    }
    let out = if segments.is_empty() {
        None
    } else {
        Some(segments)
    };
    crate::encode(&ViewCurvesResult { segments: out })
}
