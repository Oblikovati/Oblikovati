// SPDX-License-Identifier: GPL-2.0-only
//! Pure BOM view construction, item renumbering, multi-key sorting, and text export.
use super::*;
use std::cmp::Ordering;

/// Build Model Data rows preserving component placement order.
/// Example: `build_model_data_rows(&components)` for the Model Data tab.
pub fn build_model_data_rows(components: &[BomSourceComponent]) -> Vec<BomRow> {
    components
        .iter()
        .filter(|component| !component.suppressed)
        .map(|component| row_from_component(String::new(), component, component.qty.max(1)))
        .collect()
}

/// Build Structured view rows with quantity rollup and optional multi-level numbering.
/// Example: `build_structured_rows(&components, &StructuredViewProperties::default())`.
pub fn build_structured_rows(
    components: &[BomSourceComponent],
    props: &StructuredViewProperties,
) -> Vec<BomRow> {
    let mut rows = Vec::new();
    append_structured_level(components, props, "", &mut rows);
    rows
}

fn append_structured_level(
    components: &[BomSourceComponent],
    props: &StructuredViewProperties,
    prefix: &str,
    rows: &mut Vec<BomRow>,
) {
    let grouped = rollup_level(components);
    let delimiter = if props.delimiter.is_empty() {
        "."
    } else {
        props.delimiter.as_str()
    };
    for (index, (component, qty)) in grouped.into_iter().enumerate() {
        let ordinal = (index + 1) as u32;
        let item = if prefix.is_empty() {
            format_numeric_item(ordinal, props.min_digits)
        } else {
            format!("{prefix}{delimiter}{ordinal}")
        };
        rows.push(row_from_component(item.clone(), component, qty));
        if props.level == StructuredLevel::AllLevels && !component.children.is_empty() {
            append_structured_level(&component.children, props, &item, rows);
        }
    }
}

/// Build Parts Only rows by flattening leaf parts and rolling up matching Part Numbers.
/// Example: `build_parts_only_rows(&components, &PartsOnlyViewProperties::default())`.
pub fn build_parts_only_rows(
    components: &[BomSourceComponent],
    props: &PartsOnlyViewProperties,
) -> Vec<BomRow> {
    let mut leaves = Vec::new();
    collect_leaf_parts(components, 1, &mut leaves);
    let mut grouped: Vec<(&BomSourceComponent, u32)> = Vec::new();
    for (component, qty) in leaves {
        if let Some((_, existing_qty)) = grouped
            .iter_mut()
            .find(|(existing, _)| existing.part_number == component.part_number)
        {
            *existing_qty = existing_qty.saturating_add(qty);
        } else {
            grouped.push((component, qty));
        }
    }
    grouped
        .into_iter()
        .enumerate()
        .map(|(index, (component, qty))| {
            let ordinal = (index + 1) as u32;
            let item = format_numeric_item(ordinal, props.min_digits);
            row_from_component(item, component, qty)
        })
        .collect()
}

fn collect_leaf_parts<'a>(
    components: &'a [BomSourceComponent],
    parent_qty: u32,
    out: &mut Vec<(&'a BomSourceComponent, u32)>,
) {
    for component in components {
        if component.suppressed || component.bom_structure.eq_ignore_ascii_case("Reference") {
            continue;
        }
        let total = parent_qty.saturating_mul(component.qty.max(1));
        if component.children.is_empty() {
            out.push((component, total));
        } else {
            collect_leaf_parts(&component.children, total, out);
        }
    }
}

fn rollup_level(components: &[BomSourceComponent]) -> Vec<(&BomSourceComponent, u32)> {
    let mut grouped: Vec<(&BomSourceComponent, u32)> = Vec::new();
    for component in components {
        if component.suppressed || component.bom_structure.eq_ignore_ascii_case("Reference") {
            continue;
        }
        let qty = component.qty.max(1);
        if let Some((_, existing_qty)) = grouped
            .iter_mut()
            .find(|(existing, _)| existing.part_number == component.part_number)
        {
            *existing_qty = existing_qty.saturating_add(qty);
        } else {
            grouped.push((component, qty));
        }
    }
    grouped
}

fn row_from_component(item: String, component: &BomSourceComponent, qty: u32) -> BomRow {
    BomRow {
        item,
        part_number: component.part_number.clone(),
        thumbnail: if component.virtual_ {
            "Unavailable".into()
        } else {
            "[Part]".into()
        },
        bom_structure: if component.bom_structure.is_empty() {
            "Normal".into()
        } else {
            component.bom_structure.clone()
        },
        unit_qty: if component.unit_qty.is_empty() {
            "Each".into()
        } else {
            component.unit_qty.clone()
        },
        qty,
        stock_number: component.stock_number.clone(),
        description: component.description.clone(),
        rev: component.revision.clone(),
        virtual_: component.virtual_,
        custom_values: BTreeMap::new(),
    }
}

/// Renumber BOM rows according to the active numbering mode, rejecting incompatible start values.
/// Example: `renumber_rows(&mut rows, None, &props, "1", "1")?`.
pub fn renumber_rows(
    rows: &mut [BomRow],
    selected_row: Option<usize>,
    props: &PartsOnlyViewProperties,
    start_text: &str,
    increment_text: &str,
) -> Result<(), String> {
    let increment = parse_positive_u32(increment_text, "Increment")?;
    let indices: Vec<usize> = match selected_row {
        Some(index) if index < rows.len() => vec![index],
        Some(_) => return Ok(()),
        None => (0..rows.len()).collect(),
    };
    match props.numbering {
        BomNumberingKind::Numeric => {
            let start = parse_positive_u32(start_text, "Start value")?;
            for (step, row_index) in indices.into_iter().enumerate() {
                let value = start.saturating_add((step as u32).saturating_mul(increment));
                rows[row_index].item = format_numeric_item(value, props.min_digits);
            }
        }
        BomNumberingKind::Alpha => {
            let start = parse_alpha_ordinal(start_text)?;
            for (step, row_index) in indices.into_iter().enumerate() {
                let value = start.saturating_add((step as u32).saturating_mul(increment));
                rows[row_index].item = format_alpha_item(value, props.alpha_case);
            }
        }
    }
    Ok(())
}

fn parse_positive_u32(raw: &str, field: &str) -> Result<u32, String> {
    let trimmed = raw.trim();
    let value = trimmed.parse::<u32>().map_err(|_| {
        format!("The expression {trimmed:?} for {field} cannot be evaluated as a positive integer.")
    })?;
    if value == 0 {
        return Err(format!(
            "The expression {trimmed:?} for {field} cannot be evaluated: expected >= 1."
        ));
    }
    Ok(value)
}

fn parse_alpha_ordinal(raw: &str) -> Result<u32, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.chars().all(|ch| ch.is_ascii_alphabetic()) {
        return Err(format!(
            "The expression {trimmed:?} cannot be evaluated for alphabetic numbering."
        ));
    }
    let mut ordinal: u32 = 0;
    for byte in trimmed.bytes() {
        let digit = u32::from(byte.to_ascii_uppercase() - b'A') + 1;
        ordinal = ordinal
            .checked_mul(26)
            .and_then(|v| v.checked_add(digit))
            .ok_or_else(|| format!("The expression {trimmed:?} cannot be evaluated: overflow."))?;
    }
    Ok(ordinal)
}

fn format_numeric_item(value: u32, min_digits: u8) -> String {
    let width = usize::from(min_digits.max(1));
    format!("{value:0width$}")
}

fn format_alpha_item(mut ordinal: u32, case: BomAlphaCase) -> String {
    let mut bytes = Vec::new();
    while ordinal > 0 {
        let rem = ((ordinal - 1) % 26) as u8;
        let base = match case {
            BomAlphaCase::Upper => b'A',
            BomAlphaCase::Lower => b'a',
        };
        bytes.push(base + rem);
        ordinal = (ordinal - 1) / 26;
    }
    bytes.reverse();
    String::from_utf8(bytes).unwrap_or_default()
}

/// Sort BOM rows in place using up to three configured sort keys.
/// Example: `sort_rows(&mut rows, &spec)`.
pub fn sort_rows(rows: &mut [BomRow], spec: &BomSortSpec) {
    if spec.keys.iter().all(|key| key.column.is_none()) {
        return;
    }
    rows.sort_by(|left, right| {
        for key in &spec.keys {
            let Some(column) = &key.column else {
                continue;
            };
            let order = compare_cells(left, right, column);
            let directed = match key.direction {
                BomSortDirection::Ascending => order,
                BomSortDirection::Descending => order.reverse(),
            };
            if directed != Ordering::Equal {
                return directed;
            }
        }
        Ordering::Equal
    });
}

fn compare_cells(left: &BomRow, right: &BomRow, column: &BomColumnId) -> Ordering {
    match column {
        BomColumnId::Qty => left.qty.cmp(&right.qty),
        BomColumnId::Item => match (left.item.parse::<u32>(), right.item.parse::<u32>()) {
            (Ok(a), Ok(b)) => a.cmp(&b),
            _ => left.item.cmp(&right.item),
        },
        _ => left.cell_text(column).cmp(&right.cell_text(column)),
    }
}

/// Format BOM rows as CSV using the checked columns in `options`.
pub fn format_bom_csv(rows: &[BomRow], options: &BomExportOptions) -> String {
    format_delimited(rows, options, ',')
}

/// Format BOM rows as tab-delimited text using the checked columns in `options`.
pub fn format_bom_tsv(rows: &[BomRow], options: &BomExportOptions) -> String {
    format_delimited(rows, options, '\t')
}

fn format_delimited(rows: &[BomRow], options: &BomExportOptions, delimiter: char) -> String {
    let columns: Vec<&BomColumnId> = options
        .columns
        .iter()
        .filter_map(|(col, enabled)| enabled.then_some(col))
        .collect();
    let mut out = String::new();
    let header: Vec<String> = columns
        .iter()
        .map(|col| escape_cell(col.label(), delimiter))
        .collect();
    out.push_str(&header.join(&delimiter.to_string()));
    out.push('\n');
    for row in rows {
        let cells: Vec<String> = columns
            .iter()
            .map(|col| escape_cell(&row.cell_text(col), delimiter))
            .collect();
        out.push_str(&cells.join(&delimiter.to_string()));
        out.push('\n');
    }
    out
}

fn escape_cell(text: &str, delimiter: char) -> String {
    if text.contains(delimiter) || text.contains('"') || text.contains('\n') {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}
