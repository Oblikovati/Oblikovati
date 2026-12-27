// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for the views and the export of the bill of materials (#4302, #4433).

use crate::{
    bill::{Line, parts_only, structured},
    document::AssemblyDocument,
    slices::wire::{AssemblySources, decode_json, encode_json, wire_err},
    slices::wire_occurrences::structure_from_spelling,
};
use oblikovati_api::{
    types::{BOM_PARTS_ONLY, BOM_STRUCTURED, BOMViewKind},
    wire::*,
};
use oblikovati_command_core::{BillComponent, BillView};
use oblikovati_foundation::DomainError;
use std::{borrow::Cow, collections::BTreeMap};

/// Dispatch the queries that read the bill of materials.
pub(super) fn try_dispatch_query(
    doc: &AssemblyDocument,
    sources: Option<&AssemblySources>,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    let answer = match method {
        METHOD_ASSEMBLY_BOM_VIEW => handle_bom_view,
        METHOD_ASSEMBLY_BOM_EXPORT => handle_bom_export,
        _ => return None,
    };
    let known = sources.and_then(|sources| sources.bill.as_deref());
    // Without the workspace the assembly knows only its own components.
    let components = known.map_or_else(
        || Cow::Owned(doc.bill_components(|_| Default::default())),
        Cow::Borrowed,
    );
    Some(answer(&components, json))
}

fn handle_bom_view(components: &[BillComponent], json: &str) -> Result<String, DomainError> {
    let args: BOMViewArgs = decode_json(METHOD_ASSEMBLY_BOM_VIEW, json)?;
    let lines = view_lines(METHOD_ASSEMBLY_BOM_VIEW, components, &args.view)?;
    encode_json(&BOMViewResult {
        view: args.view,
        rows: Some(wire_rows(&lines)),
    })
}

fn handle_bom_export(components: &[BillComponent], json: &str) -> Result<String, DomainError> {
    let args: BOMExportArgs = decode_json(METHOD_ASSEMBLY_BOM_EXPORT, json)?;
    let lines = view_lines(METHOD_ASSEMBLY_BOM_EXPORT, components, &args.view)?;
    let extra = args.columns.unwrap_or_default();
    let columns = BOM_CSV_COLUMNS.into_iter();
    let mut csv = csv_record(columns.chain(extra.iter().map(String::as_str)));
    write_level(&mut csv, &wire_rows(&lines), &extra, "");
    encode_json(&BOMExportResult { csv })
}

fn view_lines<'a>(
    method: &str,
    components: &'a [BillComponent],
    view: &BOMViewKind,
) -> Result<Vec<Line<'a>>, DomainError> {
    match view {
        view if *view == BOM_STRUCTURED => Ok(structured(components)),
        view if *view == BOM_PARTS_ONLY => Ok(parts_only(components)),
        _ => {
            let expected = format!("structured|partsOnly, got {:?}", view.0);
            Err(wire_err(method, expected))
        }
    }
}

/// The numbers of the wire count the rows of each level from 1.
fn wire_rows(lines: &[Line<'_>]) -> Vec<BOMRowInfo> {
    let numbered = (1..).zip(lines);
    numbered
        .map(|(item_number, line)| {
            let text = |column: &str| line.component.texts.get(column).cloned();
            let children = wire_rows(&line.children);
            let properties = own_properties(line.component);
            BOMRowInfo {
                item_number,
                part_number: text("Part Number").unwrap_or_default(),
                description: text("Description").unwrap_or_default(),
                structure: structure_from_spelling(&line.component.structure),
                quantity: i64::try_from(line.quantity).unwrap_or(i64::MAX),
                properties: (!properties.is_empty()).then_some(properties),
                children: (!children.is_empty()).then_some(children),
            }
        })
        .collect()
}

/// The texts that no standard column shows.
fn own_properties(component: &BillComponent) -> BTreeMap<String, String> {
    let texts = component.texts.iter();
    let standard = BillView::Structured.columns();
    let own = texts.filter(|(name, _)| !standard.contains(&name.as_str()));
    own.map(|(name, text)| (name.clone(), text.clone()))
        .collect()
}

const BOM_CSV_COLUMNS: [&str; 5] = ["Item", "Part Number", "Description", "Qty", "Structure"];

/// A component of a subassembly has the number of the subassembly before its own: 2.1.
fn write_level(csv: &mut String, rows: &[BOMRowInfo], extra: &[String], above: &str) {
    for row in rows {
        let (item, quantity) = (
            format!("{above}{}", row.item_number),
            row.quantity.to_string(),
        );
        let own = [
            item.as_str(),
            &row.part_number,
            &row.description,
            &quantity,
            row.structure.0.as_ref(),
        ];
        let property = |name: &String| row.properties.as_ref()?.get(name).map(String::as_str);
        let extra_cells = extra.iter().map(|name| property(name).unwrap_or_default());
        *csv += &csv_record(own.into_iter().chain(extra_cells));
        let children = row.children.as_deref().unwrap_or_default();
        write_level(csv, children, extra, &format!("{item}."));
    }
}

/// One line of a CSV file (RFC 4180): a cell with a separator or a quotation mark has quotes.
fn csv_record<'cell>(cells: impl Iterator<Item = &'cell str>) -> String {
    let quoted: Vec<_> = cells
        .map(|cell| match cell.contains([',', '"', '\n', '\r']) {
            true => format!("\"{}\"", cell.replace('"', "\"\"")),
            false => cell.to_owned(),
        })
        .collect();
    quoted.join(",") + "\n"
}
