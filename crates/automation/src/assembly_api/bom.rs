// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `assembly.setBOMStructure`, `assembly.bomView`, and `assembly.bomExport`.

use super::state::{active_assembly, commit_occurrence, locate_occurrence};
use crate::{decode, encode};
use oblikovati_api::{
    Error,
    types::{
        BOM_DEFAULT, BOM_INSEPARABLE, BOM_NORMAL, BOM_PARTS_ONLY, BOM_PHANTOM, BOM_PURCHASED,
        BOM_REFERENCE, BOM_STRUCTURED, BOMStructure, BOMViewKind,
    },
    wire::*,
};
use oblikovati_model::assembly::AssemblyOccurrenceRecipe;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_ASSEMBLY_SET_BOM_STRUCTURE => set_bom_structure(files, decode(method, request)?),
        METHOD_ASSEMBLY_BOM_VIEW => bom_view(files, decode(method, request)?),
        METHOD_ASSEMBLY_BOM_EXPORT => bom_export(files, decode(method, request)?),
        _ => Err(Error(format!("unsupported assembly BOM method {method:?}"))),
    }
}

fn set_bom_structure<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetBOMStructureArgs,
) -> Result<Vec<u8>, Error> {
    let (owner, ordinal, mut candidate) =
        locate_occurrence(files, args.occurrence, METHOD_ASSEMBLY_SET_BOM_STRUCTURE)?;
    let spelling = normalize_bom_structure(args.structure.0.as_ref())?;
    candidate.bom_structure = if spelling == "default" {
        String::new()
    } else {
        spelling.into()
    };
    commit_occurrence(files, owner, ordinal, candidate, "Set BOM Structure")?;
    encode(&SetBOMStructureResult {
        occurrence: args.occurrence,
        structure: structure_from_spelling(spelling),
    })
}

fn normalize_bom_structure(raw: &str) -> Result<&'static str, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok("default");
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "default" => Ok("default"),
        "normal" => Ok("normal"),
        "phantom" => Ok("phantom"),
        "reference" => Ok("reference"),
        "purchased" => Ok("purchased"),
        "inseparable" => Ok("inseparable"),
        _ => Err(Error(format!(
            "{METHOD_ASSEMBLY_SET_BOM_STRUCTURE}: cannot set BOM structure {raw:?} (want default/normal/phantom/reference/purchased/inseparable)"
        ))),
    }
}

fn structure_from_spelling(spelling: &str) -> BOMStructure {
    match spelling.to_ascii_lowercase().as_str() {
        "default" => BOM_DEFAULT,
        "phantom" => BOM_PHANTOM,
        "reference" => BOM_REFERENCE,
        "purchased" => BOM_PURCHASED,
        "inseparable" => BOM_INSEPARABLE,
        _ => BOM_NORMAL,
    }
}

fn bom_view<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    args: BOMViewArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_BOM_VIEW)?;
    let rows = build_view_rows(files, owner, &args.view)?;
    encode(&BOMViewResult {
        view: args.view,
        rows: Some(rows),
    })
}

fn bom_export<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    args: BOMExportArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_BOM_EXPORT)?;
    let rows = build_view_rows(files, owner, &args.view)?;
    let extra_columns = args.columns.unwrap_or_default();
    let csv = render_csv(&rows, &extra_columns);
    encode(&BOMExportResult { csv })
}

fn build_view_rows<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    view: &BOMViewKind,
) -> Result<Vec<BOMRowInfo>, Error> {
    if *view == BOM_STRUCTURED {
        build_structured(files, owner, 0)
    } else if *view == BOM_PARTS_ONLY {
        let mut flat = Vec::new();
        collect_parts_only(files, owner, 1, 0, &mut flat)?;
        Ok(aggregate_rows(flat))
    } else {
        Err(Error(format!(
            "{METHOD_ASSEMBLY_BOM_VIEW}: unknown view {:?} (want structured/partsOnly)",
            view.0
        )))
    }
}

struct RawBomRow {
    part_number: String,
    description: String,
    structure: String,
    quantity: i64,
    properties: BTreeMap<String, String>,
    children: Vec<BOMRowInfo>,
}

fn effective_structure(occ: &AssemblyOccurrenceRecipe) -> String {
    if !occ.bom_structure.is_empty() {
        return occ.bom_structure.to_ascii_lowercase();
    }
    if occ.virtual_ && !occ.virtual_structure.is_empty() {
        return occ.virtual_structure.to_ascii_lowercase();
    }
    "normal".into()
}

fn is_bom_omitted(occ: &AssemblyOccurrenceRecipe, structure: &str) -> bool {
    occ.suppressed || occ.excluded || occ.reference || structure == "reference"
}

fn occurrence_metadata<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    occ: &AssemblyOccurrenceRecipe,
) -> (String, String, BTreeMap<String, String>, Option<u64>) {
    if occ.virtual_ {
        let part_number = if occ.virtual_part_number.is_empty() {
            occ.name.clone()
        } else {
            occ.virtual_part_number.clone()
        };
        return (
            part_number,
            occ.virtual_description.clone(),
            BTreeMap::new(),
            None,
        );
    }
    let Some(comp) = occ.component_reference() else {
        return (occ.name.clone(), String::new(), BTreeMap::new(), None);
    };
    let target = files.document_reference(owner, comp);
    let Some(doc_id) = target else {
        return (comp.to_string(), String::new(), BTreeMap::new(), None);
    };
    let Ok(session) = files.workspace().session(doc_id) else {
        return (
            comp.to_string(),
            String::new(),
            BTreeMap::new(),
            Some(doc_id),
        );
    };
    let props = &session.snapshot().properties;
    let mut map = BTreeMap::new();
    for set in props.sets() {
        for prop in set.properties() {
            map.insert(prop.name.clone(), format_variant(&prop.value));
        }
    }
    let part_number = map
        .get("Part Number")
        .cloned()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| comp.to_string());
    let description = map.get("Description").cloned().unwrap_or_default();
    (part_number, description, map, Some(doc_id))
}

fn build_structured<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    depth: usize,
) -> Result<Vec<BOMRowInfo>, Error> {
    if depth > 64 {
        return Err(Error("assembly BOM: exceeded maximum nesting depth".into()));
    }
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let records = session
        .snapshot()
        .assembly
        .as_deref()
        .ok_or_else(|| Error(format!("document {owner}: expected an assembly")))?;
    let mut raw = Vec::new();
    for occ in records {
        let structure = effective_structure(occ);
        if is_bom_omitted(occ, &structure) {
            continue;
        }
        let (part_number, description, properties, target) = occurrence_metadata(files, owner, occ);
        let is_sub = target.is_some_and(|id| {
            files
                .workspace()
                .session(id)
                .is_ok_and(|s| s.snapshot().assembly.is_some())
        });
        if structure == "phantom" && is_sub {
            if let Some(sub_id) = target {
                let sub_rows = build_structured(files, sub_id, depth + 1)?;
                for child in sub_rows {
                    raw.push(RawBomRow {
                        part_number: child.part_number,
                        description: child.description,
                        structure: child.structure.0.into_owned(),
                        quantity: child.quantity,
                        properties: child.properties.unwrap_or_default(),
                        children: child.children.unwrap_or_default(),
                    });
                }
            }
            continue;
        }
        let children = if is_sub && structure != "purchased" && structure != "inseparable" {
            if let Some(sub_id) = target {
                build_structured(files, sub_id, depth + 1)?
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };
        raw.push(RawBomRow {
            part_number,
            description,
            structure,
            quantity: 1,
            properties,
            children,
        });
    }
    Ok(aggregate_rows(raw))
}

fn collect_parts_only<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    multiplier: i64,
    depth: usize,
    out: &mut Vec<RawBomRow>,
) -> Result<(), Error> {
    if depth > 64 {
        return Err(Error("assembly BOM: exceeded maximum nesting depth".into()));
    }
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let records = session
        .snapshot()
        .assembly
        .as_deref()
        .ok_or_else(|| Error(format!("document {owner}: expected an assembly")))?;
    for occ in records {
        let structure = effective_structure(occ);
        if is_bom_omitted(occ, &structure) {
            continue;
        }
        let (part_number, description, properties, target) = occurrence_metadata(files, owner, occ);
        let is_sub = target.is_some_and(|id| {
            files
                .workspace()
                .session(id)
                .is_ok_and(|s| s.snapshot().assembly.is_some())
        });
        if is_sub && structure != "purchased" && structure != "inseparable" {
            if let Some(sub_id) = target {
                collect_parts_only(files, sub_id, multiplier, depth + 1, out)?;
            }
            continue;
        }
        out.push(RawBomRow {
            part_number,
            description,
            structure,
            quantity: multiplier,
            properties,
            children: Vec::new(),
        });
    }
    Ok(())
}

fn aggregate_rows(raw: Vec<RawBomRow>) -> Vec<BOMRowInfo> {
    let mut order: Vec<(String, String)> = Vec::new();
    let mut grouped: BTreeMap<(String, String), RawBomRow> = BTreeMap::new();
    for item in raw {
        let key = (item.part_number.clone(), item.structure.clone());
        if let Some(existing) = grouped.get_mut(&key) {
            existing.quantity += item.quantity;
        } else {
            order.push(key.clone());
            grouped.insert(key, item);
        }
    }
    let mut out = Vec::with_capacity(order.len());
    for (idx, key) in order.into_iter().enumerate() {
        if let Some(row) = grouped.remove(&key) {
            out.push(BOMRowInfo {
                item_number: i64::try_from(idx + 1).unwrap_or(i64::MAX),
                part_number: row.part_number,
                description: row.description,
                structure: structure_from_spelling(&row.structure),
                quantity: row.quantity,
                properties: (!row.properties.is_empty()).then_some(row.properties),
                children: (!row.children.is_empty()).then_some(row.children),
            });
        }
    }
    out
}

fn render_csv(rows: &[BOMRowInfo], extra_columns: &[String]) -> String {
    let mut out = String::from("Item,Part Number,Description,Qty,Structure");
    for col in extra_columns {
        out.push(',');
        out.push_str(&csv_escape(col));
    }
    out.push('\n');
    write_csv_rows(rows, "", extra_columns, &mut out);
    out
}

fn write_csv_rows(rows: &[BOMRowInfo], prefix: &str, extra: &[String], out: &mut String) {
    for row in rows {
        let item = if prefix.is_empty() {
            row.item_number.to_string()
        } else {
            format!("{prefix}.{}", row.item_number)
        };
        out.push_str(&csv_escape(&item));
        out.push(',');
        out.push_str(&csv_escape(&row.part_number));
        out.push(',');
        out.push_str(&csv_escape(&row.description));
        out.push(',');
        out.push_str(&row.quantity.to_string());
        out.push(',');
        out.push_str(&csv_escape(row.structure.0.as_ref()));
        for col in extra {
            out.push(',');
            let val = row
                .properties
                .as_ref()
                .and_then(|m| m.get(col))
                .map(String::as_str)
                .unwrap_or("");
            out.push_str(&csv_escape(val));
        }
        out.push('\n');
        if let Some(children) = &row.children {
            write_csv_rows(children, &item, extra, out);
        }
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn format_variant(value: &oblikovati_api::types::VariantValue) -> String {
    match value {
        oblikovati_api::types::VariantValue::String(s) => s.clone(),
        oblikovati_api::types::VariantValue::Boolean(b) => b.to_string(),
        oblikovati_api::types::VariantValue::Integer(i) => i.to_string(),
        oblikovati_api::types::VariantValue::Double(d) => d.to_string(),
        oblikovati_api::types::VariantValue::Bytes(_)
        | oblikovati_api::types::VariantValue::Uninitialized => String::new(),
    }
}
