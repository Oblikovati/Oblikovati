// SPDX-License-Identifier: GPL-2.0-only
//! Extended drawing API routes: derived views, dimensions, annotations, and sheet sketches.
use oblikovati_api::{Error, wire};
use oblikovati_model::drawing::DrawingDocument;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

mod annotations;
mod dimension_builders;
mod dimension_dto;
mod dimensions;
mod sketches;
mod views;
mod views_ops;

/// The 13 remaining `drawingViews.*` wire methods beyond base/list/delete/rotate/setLabel.
pub const EXTENDED_DRAWING_VIEW_METHODS: [&str; 13] = [
    wire::METHOD_DRAWING_VIEWS_ADD_PROJECTED,
    wire::METHOD_DRAWING_VIEWS_ADD_AUXILIARY,
    wire::METHOD_DRAWING_VIEWS_ADD_SECTION,
    wire::METHOD_DRAWING_VIEWS_ADD_DETAIL,
    wire::METHOD_DRAWING_VIEWS_ADD_BREAK,
    wire::METHOD_DRAWING_VIEWS_ADD_SLICE,
    wire::METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
    wire::METHOD_DRAWING_VIEWS_ADD_DRAFT,
    wire::METHOD_DRAWING_VIEWS_SET_DISPLAY,
    wire::METHOD_DRAWING_VIEWS_ALIGN,
    wire::METHOD_DRAWING_VIEWS_ADD_CROP,
    wire::METHOD_DRAWING_VIEWS_REMOVE_CROP,
    wire::METHOD_DRAWING_VIEWS_CURVES,
];

/// All 14 `drawingDimensions.*` wire methods.
pub const DRAWING_DIMENSION_METHODS: [&str; 14] = [
    wire::METHOD_DRAWING_DIMENSIONS_LIST,
    wire::METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
    wire::METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
    wire::METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR,
    wire::METHOD_DRAWING_DIMENSIONS_ADD_BASELINE,
    wire::METHOD_DRAWING_DIMENSIONS_ADD_CHAIN,
    wire::METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE,
    wire::METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH,
    wire::METHOD_DRAWING_DIMENSIONS_DELETE,
    wire::METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE,
    wire::METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE,
    wire::METHOD_DRAWING_DIMENSIONS_SET_INSPECTION,
    wire::METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE,
    wire::METHOD_DRAWING_DIMENSIONS_RETRIEVE,
];

/// The 8 remaining `drawingAnnotations.*` wire methods.
pub const EXTENDED_DRAWING_ANNOTATION_METHODS: [&str; 8] = [
    wire::METHOD_DRAWING_ANNOTATIONS_ADD_CO_G,
    wire::METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS,
    wire::METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST,
    wire::METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON,
    wire::METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE,
    wire::METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES,
    wire::METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE,
    wire::METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE,
];

/// All 4 `drawingSketches.*` wire methods.
pub const DRAWING_SKETCH_METHODS: [&str; 4] = [
    wire::METHOD_DRAWING_SKETCHES_LIST,
    wire::METHOD_DRAWING_SKETCHES_ADD,
    wire::METHOD_DRAWING_SKETCHES_ADD_ENTITY,
    wire::METHOD_DRAWING_SKETCHES_ADD_HATCH,
];

/// Return whether `method` is handled by this extended drawing API module.
pub(crate) fn handles(method: &str) -> bool {
    EXTENDED_DRAWING_VIEW_METHODS.contains(&method)
        || DRAWING_DIMENSION_METHODS.contains(&method)
        || EXTENDED_DRAWING_ANNOTATION_METHODS.contains(&method)
        || DRAWING_SKETCH_METHODS.contains(&method)
}

/// Dispatch an extended drawing API call against the active drawing document.
pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn crate::DrawingViewProjectionAccess>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if EXTENDED_DRAWING_VIEW_METHODS.contains(&method) {
        return views::apply(files, backend, replay, method, request);
    }
    if DRAWING_DIMENSION_METHODS.contains(&method) {
        return dimensions::apply(files, method, request);
    }
    if EXTENDED_DRAWING_ANNOTATION_METHODS.contains(&method) {
        return annotations::apply(files, method, request);
    }
    if DRAWING_SKETCH_METHODS.contains(&method) {
        return sketches::apply(files, method, request);
    }
    Err(Error(format!(
        "method {method:?}: expected an extended drawing API route"
    )))
}

pub(super) fn active_drawing<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<(u64, &DrawingDocument), Error> {
    crate::drawing_sheets::active_drawing(files)
}

pub(super) fn require_not_deferred<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    context: &str,
) -> Result<(), Error> {
    if files
        .deferred_drawing_views(owner)
        .map_err(api_error)?
        .is_some()
    {
        return Err(Error(format!(
            "drawing {owner}: reopen with updates enabled before editing {context}"
        )));
    }
    Ok(())
}

pub(super) fn commit_drawing<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    command: &str,
    drawing: DrawingDocument,
) -> Result<(), Error> {
    files
        .commands(owner)
        .map_err(api_error)?
        .run(command, |snapshot, _| {
            snapshot.drawing = Some(drawing);
            Ok::<(), Error>(())
        })
        .map_err(api_error)
}

pub(super) fn api_error(cause: impl std::fmt::Display) -> Error {
    Error(cause.to_string())
}
