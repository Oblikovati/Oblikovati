// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler dispatch for `oblikovati-drawing` (`drawing.*`).

use crate::{
    document::{
        AnnotationKind, DrawingDocument, DrawingStyles, DrawingViewRecipe, SheetFormat, SheetSize,
        TitleBlock, ViewKind, ViewOrientation, ViewStyle,
    },
    hlr::DrawingProjectionService,
};
use oblikovati_assembly::ComponentSnapshot;
use oblikovati_foundation::{DocumentId, DomainError};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Wire methods handled directly by the `oblikovati-drawing` Bounded Context.
pub fn drawing_wire_methods() -> &'static [&'static str] {
    &[
        "drawing.addSheet",
        "drawing.listSheets",
        "drawing.addBaseView",
        "drawing.addProjectedView",
        "drawing.addSectionView",
        "drawing.addDetailView",
        "drawing.addAnnotation",
        "drawing.projectView",
        "drawing.setTitleBlock",
        "drawing.setStyle",
    ]
}

/// Dispatch a Drawing wire method against `DrawingDocument` and immutable model snapshots.
pub fn dispatch_drawing_wire(
    doc: &mut DrawingDocument,
    projector: &mut DrawingProjectionService,
    snapshots: &BTreeMap<DocumentId, ComponentSnapshot>,
    method: &str,
    params: &Value,
) -> Result<Value, DomainError> {
    let sheet_id = params
        .get("sheet_id")
        .and_then(Value::as_u64)
        .unwrap_or_else(|| doc.active_sheet_id());
    match method {
        "drawing.addSheet" => {
            let name = params.get("name").and_then(Value::as_str).map(String::from);
            let size = match params
                .get("size")
                .and_then(Value::as_str)
                .unwrap_or("A3")
                .to_ascii_uppercase()
                .as_str()
            {
                "A4" => SheetSize::A4,
                "A2" => SheetSize::A2,
                "A1" => SheetSize::A1,
                "A0" => SheetSize::A0,
                _ => SheetSize::A3,
            };
            let id = doc.add_sheet(
                name,
                SheetFormat {
                    size,
                    ..SheetFormat::default()
                },
            );
            Ok(json!({ "id": id }))
        }
        "drawing.listSheets" => {
            let sheets: Vec<Value> = doc
                .sheets()
                .into_iter()
                .map(|s| {
                    let (w, h) = s.format.size.dimensions_mm();
                    json!({
                        "id": s.id,
                        "name": s.name,
                        "width_mm": w,
                        "height_mm": h,
                        "view_count": s.views.len(),
                        "annotation_count": s.annotations.len(),
                    })
                })
                .collect();
            Ok(json!({ "sheets": sheets }))
        }
        "drawing.addBaseView" => add_view_wire(doc, sheet_id, ViewKind::Base, params),
        "drawing.addProjectedView" => add_view_wire(doc, sheet_id, ViewKind::Projected, params),
        "drawing.addSectionView" => add_view_wire(doc, sheet_id, ViewKind::Section, params),
        "drawing.addDetailView" => add_view_wire(doc, sheet_id, ViewKind::Detail, params),
        "drawing.addAnnotation" => {
            let pos = pair_or(params, "position_mm", [50.0, 50.0]);
            let kind = parse_annotation(params);
            let id = doc.add_annotation(sheet_id, pos, kind)?;
            Ok(json!({ "id": id }))
        }
        "drawing.projectView" => {
            let view_id = params
                .get("view_id")
                .and_then(Value::as_u64)
                .ok_or_else(|| DomainError::invariant("drawing.projectView", "missing view_id"))?;
            let view = doc
                .find_view(view_id)
                .ok_or_else(|| DomainError::NotFound {
                    kind: "DrawingView",
                    key: view_id.to_string(),
                })?
                .clone();
            let snap = snapshots
                .get(&view.source_doc_id)
                .ok_or_else(|| DomainError::NotFound {
                    kind: "ComponentSnapshot",
                    key: view.source_doc_id.to_string(),
                })?;
            let proj = match snap {
                ComponentSnapshot::Part(p) => projector.project_part(&view, p)?,
                ComponentSnapshot::SubAssembly(a) => projector.project_assembly(&view, a)?,
            };
            Ok(json!({
                "view_id": proj.view_id,
                "generation": proj.generation,
                "visible_count": proj.visible_segments.len(),
                "hidden_count": proj.hidden_segments.len(),
                "bounds_min_mm": proj.bounds_mm.0,
                "bounds_max_mm": proj.bounds_mm.1,
            }))
        }
        "drawing.setTitleBlock" => {
            doc.set_title_block(
                sheet_id,
                TitleBlock {
                    title: str_or(params, "title", "Part Drawing"),
                    drawn_by: str_or(params, "drawn_by", "Engineer"),
                    revision: str_or(params, "revision", "A"),
                    scale_label: str_or(params, "scale_label", "1:1"),
                },
            )?;
            Ok(json!({ "sheet_id": sheet_id, "updated": true }))
        }
        "drawing.setStyle" => {
            doc.set_styles(DrawingStyles {
                standard: str_or(params, "standard", "ISO"),
                text_height_mm: params
                    .get("text_height_mm")
                    .and_then(Value::as_f64)
                    .unwrap_or(3.5),
                visible_line_weight_mm: params
                    .get("visible_line_weight_mm")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.35),
                hidden_line_weight_mm: params
                    .get("hidden_line_weight_mm")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.18),
            });
            Ok(json!({ "updated": true }))
        }
        _ => Err(DomainError::NotFound {
            kind: "WireMethod",
            key: method.to_owned(),
        }),
    }
}

fn add_view_wire(
    doc: &mut DrawingDocument,
    sheet_id: u64,
    kind: ViewKind,
    p: &Value,
) -> Result<Value, DomainError> {
    let source_doc_id =
        DocumentId::try_new(p.get("source_doc_id").and_then(Value::as_u64).unwrap_or(1))?;
    let orientation = match str_or(p, "orientation", "front")
        .to_ascii_lowercase()
        .as_str()
    {
        "back" => ViewOrientation::Back,
        "top" => ViewOrientation::Top,
        "bottom" => ViewOrientation::Bottom,
        "left" => ViewOrientation::Left,
        "right" => ViewOrientation::Right,
        "iso" | "isotopright" => ViewOrientation::IsoTopRight,
        _ => ViewOrientation::Front,
    };
    let style = match str_or(p, "style", "hidden_line")
        .to_ascii_lowercase()
        .as_str()
    {
        "hidden_line_removed" => ViewStyle::HiddenLineRemoved,
        "shaded" => ViewStyle::Shaded,
        _ => ViewStyle::HiddenLine,
    };
    let recipe = DrawingViewRecipe {
        id: 0,
        name: str_or(p, "name", ""),
        kind,
        source_doc_id,
        parent_view_id: p.get("parent_view_id").and_then(Value::as_u64),
        orientation,
        style,
        scale: p.get("scale").and_then(Value::as_f64).unwrap_or(1.0),
        origin_mm: pair_or(p, "origin_mm", [150.0, 120.0]),
        section_depth_cm: p.get("section_depth_cm").and_then(Value::as_f64),
        detail_radius_mm: p.get("detail_radius_mm").and_then(Value::as_f64),
    };
    let id = doc.add_view(sheet_id, recipe)?;
    Ok(json!({ "id": id, "kind": format!("{kind:?}") }))
}

fn parse_annotation(p: &Value) -> AnnotationKind {
    match str_or(p, "kind", "note").to_ascii_lowercase().as_str() {
        "centerline" => AnnotationKind::Centerline {
            start_mm: pair_or(p, "start_mm", [0.0, 0.0]),
            end_mm: pair_or(p, "end_mm", [20.0, 0.0]),
        },
        "dimension" | "linear_dimension" => AnnotationKind::LinearDimension {
            start_mm: pair_or(p, "start_mm", [0.0, 0.0]),
            end_mm: pair_or(p, "end_mm", [40.0, 0.0]),
            value_mm: p.get("value_mm").and_then(Value::as_f64).unwrap_or(40.0),
        },
        "gdt" | "fcf" => AnnotationKind::FeatureControlFrame {
            symbol: str_or(p, "symbol", "⊥"),
            tolerance_mm: p
                .get("tolerance_mm")
                .and_then(Value::as_f64)
                .unwrap_or(0.05),
            datum: str_or(p, "datum", "A"),
        },
        "surface_texture" => AnnotationKind::SurfaceTexture {
            roughness_um: p.get("roughness_um").and_then(Value::as_f64).unwrap_or(1.6),
            process: str_or(p, "process", "Milled"),
        },
        "revision_cloud" => AnnotationKind::RevisionCloud {
            vertices_mm: vec![[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]],
            revision: str_or(p, "revision", "B"),
        },
        "parts_list" | "bom" => AnnotationKind::PartsList {
            columns: vec!["Item".into(), "Part".into(), "Qty".into()],
            rows: vec![vec!["1".into(), "Bracket".into(), "2".into()]],
        },
        _ => AnnotationKind::Note {
            text: str_or(p, "text", "ALL FILLETS R2"),
        },
    }
}

fn str_or(p: &Value, key: &str, default: &str) -> String {
    p.get(key)
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_owned()
}

fn pair_or(p: &Value, key: &str, default: [f64; 2]) -> [f64; 2] {
    p.get(key)
        .and_then(Value::as_array)
        .filter(|a| a.len() == 2)
        .and_then(|a| Some([a[0].as_f64()?, a[1].as_f64()?]))
        .unwrap_or(default)
}
