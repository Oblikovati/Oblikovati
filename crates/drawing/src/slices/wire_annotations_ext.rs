// SPDX-License-Identifier: GPL-2.0-only
//! Extended drawing annotations, tables, title block fields, and sheet-level sketches wire
//! handlers for `#4301` Wave 1.

use crate::{
    model::{
        DrawingAnnotationDefinition, DrawingDocument, DrawingRevisionRow, DrawingSheetSketch,
        DrawingSheetSketchEntity, parse_geometric_characteristic, parse_material_removal,
    },
    models::DrawingModels,
    slices::{
        wire::{decode_json, encode_json, wire_err},
        wire_sheets::annotation_reply,
    },
};
use oblikovati_api::wire::{
    AddCustomTableArgs, AddDatumFeatureArgs, AddDrawingSketchArgs, AddDrawingSketchEntityArgs,
    AddFeatureControlFrameArgs, AddHatchRegionArgs, AddPartsListArgs, AddRevisionCloudArgs,
    AddRevisionTableArgs, AddRevisionTagArgs, AddSurfaceTextureArgs, DrawingSketchInfo,
    DrawingSketchResult, ListDrawingSketchesResult, METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE,
    METHOD_DRAWING_ANNOTATIONS_ADD_DATUM, METHOD_DRAWING_ANNOTATIONS_ADD_FCF,
    METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST, METHOD_DRAWING_ANNOTATIONS_ADD_REV_TABLE,
    METHOD_DRAWING_ANNOTATIONS_ADD_REV_TAG, METHOD_DRAWING_ANNOTATIONS_ADD_REVISION_CLOUD,
    METHOD_DRAWING_ANNOTATIONS_ADD_SURFACE_TEXT, METHOD_DRAWING_SKETCHES_ADD,
    METHOD_DRAWING_SKETCHES_ADD_ENTITY, METHOD_DRAWING_SKETCHES_ADD_HATCH,
    METHOD_DRAWING_SKETCHES_LIST, METHOD_DRAWING_TITLE_BLOCK_FIELDS, TitleBlockField,
    TitleBlockFieldsArgs, TitleBlockFieldsResult,
};
use oblikovati_foundation::DomainError;

/// Dispatch read-only `drawing.titleBlockFields` and `drawingSketches.list`.
pub(super) fn try_dispatch_read_only_ext(
    doc: &DrawingDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_TITLE_BLOCK_FIELDS => handle_title_block_fields(doc, json),
        METHOD_DRAWING_SKETCHES_LIST => handle_list_sketches(doc),
        _ => return None,
    })
}

/// Dispatch extended `drawingAnnotations.*`, `drawingSketches.*`, and `drawing.titleBlockFields`.
pub(super) fn try_dispatch_annotations_or_sketches(
    doc: &mut DrawingDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    if let Some(reply) = try_dispatch_sketches(doc, method, json) {
        return Some(reply);
    }
    Some(match method {
        METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE => handle_add_custom_table(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST => handle_add_parts_list(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_REV_TABLE => handle_add_rev_table(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_REV_TAG => handle_add_rev_tag(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_REVISION_CLOUD => handle_add_rev_cloud(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_DATUM => handle_add_datum(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_FCF => handle_add_fcf(doc, json),
        METHOD_DRAWING_ANNOTATIONS_ADD_SURFACE_TEXT => handle_add_surface_texture(doc, json),
        _ => return None,
    })
}

fn try_dispatch_sketches(
    doc: &mut DrawingDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_DRAWING_TITLE_BLOCK_FIELDS => handle_title_block_fields(doc, json),
        METHOD_DRAWING_SKETCHES_ADD => handle_add_sketch(doc, json),
        METHOD_DRAWING_SKETCHES_ADD_ENTITY => handle_add_sketch_entity(doc, json),
        METHOD_DRAWING_SKETCHES_ADD_HATCH => handle_add_hatch(doc, json),
        METHOD_DRAWING_SKETCHES_LIST => handle_list_sketches(doc),
        _ => return None,
    })
}

fn handle_title_block_fields(doc: &DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: TitleBlockFieldsArgs = decode_json(METHOD_DRAWING_TITLE_BLOCK_FIELDS, json)?;
    let idx = doc
        .named_or_active_sheet(&args.sheet)
        .map_err(|e| wire_err("titleBlockFields", e))?;
    let sheet = &doc.sheets()[idx];
    let defs = sheet
        .title_block_fields()
        .map_err(|e| wire_err("titleBlockFields", e))?
        .unwrap_or_default();
    let fields = defs
        .iter()
        .map(|f| map_title_block_field(f, &sheet.revision))
        .collect();
    encode_json(&TitleBlockFieldsResult {
        definition_name: sheet.title_block.clone(),
        fields: Some(fields),
    })
}

fn map_title_block_field(
    field: &crate::model::DrawingTitleProperty,
    revision: &str,
) -> TitleBlockField {
    TitleBlockField {
        name: field.label.into(),
        source: format!("{}.{}", field.property_set, field.property_name),
        value: if field.label == "Revision" {
            revision.to_owned()
        } else {
            String::new()
        },
    }
}

fn handle_add_custom_table(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddCustomTableArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE, json)?;
    let headers = args.headers.unwrap_or_default();
    let rows = args.rows.unwrap_or_default();
    let ann = doc
        .add_custom_table(&args.name, [args.xmm, args.ymm], headers, rows)
        .map_err(|e| wire_err("addCustomTable", e))?;
    annotation_reply(doc, &DrawingModels::default(), &ann)
}

fn handle_add_parts_list(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddPartsListArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST, json)?;
    let sheet = doc.active_sheet();
    let name = if args.name.trim().is_empty() {
        format!("PartsList{}", doc.sheets()[sheet].annotations.len() + 1)
    } else {
        args.name
    };
    let ann = DrawingAnnotationDefinition::parts_list(&name, [args.xmm, args.ymm])
        .map_err(|e| wire_err("addPartsList", e))?;
    doc.add_annotation_definition(sheet, ann.clone())
        .map_err(|e| wire_err("addPartsList", e))?;
    annotation_reply(doc, &DrawingModels::default(), &ann)
}

fn handle_add_rev_table(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddRevisionTableArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_REV_TABLE, json)?;
    let rows: Vec<DrawingRevisionRow> = args
        .rows
        .unwrap_or_default()
        .into_iter()
        .map(|r| DrawingRevisionRow {
            revision: r.revision,
            date: r.date,
            description: r.description,
        })
        .collect();
    let ann = doc
        .add_revision_table(&args.name, [args.xmm, args.ymm], rows)
        .map_err(|e| wire_err("addRevisionTable", e))?;
    annotation_reply(doc, &DrawingModels::default(), &ann)
}

fn handle_add_rev_tag(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddRevisionTagArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_REV_TAG, json)?;
    let ann = doc
        .add_revision_tag(&args.name, [args.xmm, args.ymm], &args.revision)
        .map_err(|e| wire_err("addRevisionTag", e))?;
    annotation_reply(doc, &DrawingModels::default(), &ann)
}

fn handle_add_rev_cloud(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddRevisionCloudArgs =
        decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_REVISION_CLOUD, json)?;
    let ann = doc
        .add_revision_cloud(
            &args.name,
            [args.xmm, args.ymm],
            [args.width_mm, args.height_mm],
            &args.tag,
        )
        .map_err(|e| wire_err("addRevisionCloud", e))?;
    annotation_reply(doc, &DrawingModels::default(), &ann)
}

fn handle_add_datum(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddDatumFeatureArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_DATUM, json)?;
    let ann = doc
        .add_datum_feature(&args.name, [args.xmm, args.ymm], &args.letter)
        .map_err(|e| wire_err("addDatumFeature", e))?;
    annotation_reply(doc, &DrawingModels::default(), &ann)
}

fn handle_add_fcf(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddFeatureControlFrameArgs = decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_FCF, json)?;
    let ch = parse_geometric_characteristic(&args.characteristic)
        .map_err(|e| wire_err("addFeatureControlFrame", e))?;
    let ann = doc
        .add_feature_control_frame(
            &args.name,
            [args.xmm, args.ymm],
            ch,
            &args.tolerance,
            args.datums.unwrap_or_default(),
        )
        .map_err(|e| wire_err("addFeatureControlFrame", e))?;
    annotation_reply(doc, &DrawingModels::default(), &ann)
}

fn handle_add_surface_texture(
    doc: &mut DrawingDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddSurfaceTextureArgs =
        decode_json(METHOD_DRAWING_ANNOTATIONS_ADD_SURFACE_TEXT, json)?;
    let removal = parse_material_removal(if args.material_removal.is_empty() {
        "any"
    } else {
        &args.material_removal
    })
    .map_err(|e| wire_err("addSurfaceTexture", e))?;
    let ann = doc
        .add_surface_texture(&args.name, [args.xmm, args.ymm], &args.roughness, removal)
        .map_err(|e| wire_err("addSurfaceTexture", e))?;
    annotation_reply(doc, &DrawingModels::default(), &ann)
}

fn handle_add_sketch(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddDrawingSketchArgs = decode_json(METHOD_DRAWING_SKETCHES_ADD, json)?;
    let sketch = doc
        .add_sheet_sketch(doc.active_sheet(), &args.name)
        .map_err(|e| wire_err("addDrawingSketch", e))?;
    encode_json(&DrawingSketchResult {
        sketch: to_sketch_info(&sketch),
    })
}

fn handle_add_sketch_entity(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddDrawingSketchEntityArgs = decode_json(METHOD_DRAWING_SKETCHES_ADD_ENTITY, json)?;
    let entity = parse_sheet_sketch_entity(&args)?;
    let sketch = doc
        .add_sheet_sketch_entity(doc.active_sheet(), &args.sketch_name, entity)
        .map_err(|e| wire_err("addDrawingSketchEntity", e))?;
    encode_json(&DrawingSketchResult {
        sketch: to_sketch_info(&sketch),
    })
}

fn parse_sheet_sketch_entity(
    args: &AddDrawingSketchEntityArgs,
) -> Result<DrawingSheetSketchEntity, DomainError> {
    let pts = args.points.as_deref().unwrap_or_default();
    let kind = args.kind.trim().to_ascii_lowercase();
    match (kind.as_str(), pts) {
        ("line", &[start, end, ..]) => Ok(DrawingSheetSketchEntity::Line { start, end }),
        ("circle", &[center, ..]) => Ok(DrawingSheetSketchEntity::Circle {
            center,
            radius_mm: args.radius,
        }),
        ("rectangle", &[corner_a, corner_b, ..]) => {
            Ok(DrawingSheetSketchEntity::Rectangle { corner_a, corner_b })
        }
        (other, _) => Err(wire_err(
            "addDrawingSketchEntity",
            format!("line|circle|rectangle with points, got {other:?}"),
        )),
    }
}

fn handle_add_hatch(doc: &mut DrawingDocument, json: &str) -> Result<String, DomainError> {
    let args: AddHatchRegionArgs = decode_json(METHOD_DRAWING_SKETCHES_ADD_HATCH, json)?;
    let entity = build_hatch_entity(&args);
    let sketch = doc
        .add_sheet_sketch_hatch(doc.active_sheet(), &args.sketch_name, entity)
        .map_err(|e| wire_err("addHatchRegion", e))?;
    encode_json(&DrawingSketchResult {
        sketch: to_sketch_info(&sketch),
    })
}

fn build_hatch_entity(args: &AddHatchRegionArgs) -> DrawingSheetSketchEntity {
    let pattern = if args.pattern.trim().is_empty() {
        "ansi31".to_owned()
    } else {
        args.pattern.clone()
    };
    DrawingSheetSketchEntity::HatchRegion {
        x_mm: args.xmm,
        y_mm: args.ymm,
        width_mm: args.width_mm,
        height_mm: args.height_mm,
        pattern,
        scale_mm: args.scale_mm,
    }
}

fn handle_list_sketches(doc: &DrawingDocument) -> Result<String, DomainError> {
    let sketches = doc.sheets()[doc.active_sheet()]
        .sketches
        .iter()
        .map(to_sketch_info)
        .collect();
    encode_json(&ListDrawingSketchesResult {
        sketches: Some(sketches),
    })
}

fn to_sketch_info(sketch: &DrawingSheetSketch) -> DrawingSketchInfo {
    DrawingSketchInfo {
        name: sketch.name.clone(),
        entity_count: sketch.entity_count() as i64,
        curve_count: sketch.curve_count() as i64,
    }
}
