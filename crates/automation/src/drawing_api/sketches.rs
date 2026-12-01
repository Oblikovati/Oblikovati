// SPDX-License-Identifier: GPL-2.0-only
//! Route all 4 `drawingSketches.*` wire methods.
use super::{active_drawing, api_error, commit_drawing, require_not_deferred};
use oblikovati_api::{
    Error,
    wire::{
        self, AddDrawingSketchArgs, AddDrawingSketchEntityArgs, AddHatchRegionArgs,
        DrawingSketchInfo, DrawingSketchResult, ListDrawingSketchesResult,
    },
};
use oblikovati_model::drawing::{DrawingSheetSketch, DrawingSheetSketchEntity};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let (owner, drawing_ref) = active_drawing(files)?;
    let mut drawing = drawing_ref.clone();
    if method == wire::METHOD_DRAWING_SKETCHES_LIST {
        if !request.is_empty() {
            crate::decode::<oblikovati_api::json::EmptyObject>(method, request)?;
        }
        let sheet = &drawing.sheets()[drawing.active_sheet()];
        let sketches = if sheet.sketches.is_empty() {
            None
        } else {
            Some(
                sheet
                    .sketches
                    .iter()
                    .map(sketch_info)
                    .collect::<Result<Vec<_>, _>>()?,
            )
        };
        return crate::encode(&ListDrawingSketchesResult { sketches });
    }
    require_not_deferred(files, owner, "sketches")?;
    let sheet = drawing.active_sheet();
    match method {
        wire::METHOD_DRAWING_SKETCHES_ADD => {
            let args: AddDrawingSketchArgs = crate::decode(method, request)?;
            let sketch = drawing
                .add_sheet_sketch(sheet, &args.name)
                .map_err(api_error)?;
            let reply = crate::encode(&DrawingSketchResult {
                sketch: sketch_info(&sketch)?,
            })?;
            commit_drawing(files, owner, "Create Sketch", drawing)?;
            Ok(reply)
        }
        wire::METHOD_DRAWING_SKETCHES_ADD_ENTITY => {
            let args: AddDrawingSketchEntityArgs = crate::decode(method, request)?;
            let entity = parse_entity(&args)?;
            let sketch = drawing
                .add_sheet_sketch_entity(sheet, &args.sketch_name, entity)
                .map_err(api_error)?;
            let reply = crate::encode(&DrawingSketchResult {
                sketch: sketch_info(&sketch)?,
            })?;
            commit_drawing(files, owner, "Add Sketch Geometry", drawing)?;
            Ok(reply)
        }
        wire::METHOD_DRAWING_SKETCHES_ADD_HATCH => {
            let args: AddHatchRegionArgs = crate::decode(method, request)?;
            let pattern = if args.pattern.is_empty() {
                "general".to_owned()
            } else {
                args.pattern.clone()
            };
            let entity = DrawingSheetSketchEntity::HatchRegion {
                x_mm: args.xmm,
                y_mm: args.ymm,
                width_mm: args.width_mm,
                height_mm: args.height_mm,
                pattern,
                scale_mm: args.scale_mm,
            };
            let sketch = drawing
                .add_sheet_sketch_hatch(sheet, &args.sketch_name, entity)
                .map_err(api_error)?;
            let reply = crate::encode(&DrawingSketchResult {
                sketch: sketch_info(&sketch)?,
            })?;
            commit_drawing(files, owner, "Add Hatch", drawing)?;
            Ok(reply)
        }
        _ => Err(Error(format!(
            "method {method:?}: expected a drawing sketch route"
        ))),
    }
}

fn parse_entity(args: &AddDrawingSketchEntityArgs) -> Result<DrawingSheetSketchEntity, Error> {
    let pts = args.points.as_deref().unwrap_or_default();
    match args.kind.as_str() {
        "line" => match pts {
            [start, end] => Ok(DrawingSheetSketchEntity::Line {
                start: *start,
                end: *end,
            }),
            _ => Err(Error("drawing sketch line: expected 2 points".into())),
        },
        "circle" => match pts {
            [center, ..] => Ok(DrawingSheetSketchEntity::Circle {
                center: *center,
                radius_mm: args.radius,
            }),
            _ => Err(Error("drawing sketch circle: expected center point".into())),
        },
        "rectangle" => match pts {
            [corner_a, corner_b] => Ok(DrawingSheetSketchEntity::Rectangle {
                corner_a: *corner_a,
                corner_b: *corner_b,
            }),
            _ => Err(Error(
                "drawing sketch rectangle: expected 2 corner points".into(),
            )),
        },
        other => Err(Error(format!(
            "drawing: unknown sketch entity kind {other:?} (want line|circle|rectangle)"
        ))),
    }
}

fn sketch_info(sketch: &DrawingSheetSketch) -> Result<DrawingSketchInfo, Error> {
    Ok(DrawingSketchInfo {
        name: sketch.name.clone(),
        entity_count: i64::try_from(sketch.entity_count()).map_err(api_error)?,
        curve_count: i64::try_from(sketch.curve_count()).map_err(api_error)?,
    })
}
