// SPDX-License-Identifier: GPL-2.0-only
//! Minimal pure-Rust `.xlsx` (OOXML) and delimited-text 2D coordinate reader for Sketch Points Import.
use flate2::read::DeflateDecoder;
use std::io::Read;

const ZIP_MAGIC: &[u8; 4] = b"PK\x03\x04";
const EOCD_SIG: &[u8; 4] = b"PK\x05\x06";
const CD_SIG: &[u8; 4] = b"PK\x01\x02";

/// Read 2D `(x, y)` numeric rows from an `.xlsx` workbook or delimited text file.
pub(crate) fn parse_2d_point_file(path: &str) -> Result<Vec<[f64; 2]>, String> {
    let bytes = std::fs::read(path)
        .map_err(|cause| format!("import points: failed to read {path}: {cause}"))?;
    if bytes.starts_with(ZIP_MAGIC) {
        parse_xlsx_bytes(&bytes, path)
    } else {
        let text = String::from_utf8(bytes)
            .map_err(|cause| format!("import points: invalid UTF-8 in {path}: {cause}"))?;
        Ok(parse_delimited_text(&text))
    }
}

fn parse_xlsx_bytes(bytes: &[u8], path: &str) -> Result<Vec<[f64; 2]>, String> {
    let sheet_xml = extract_first_worksheet_xml(bytes)
        .ok_or_else(|| format!("import points: worksheet not found in {path}"))?;
    Ok(parse_sheet_xml_rows(&sheet_xml))
}

fn extract_first_worksheet_xml(bytes: &[u8]) -> Option<String> {
    let eocd_offset = find_eocd(bytes)?;
    let cd_size = read_u32(bytes, eocd_offset + 12)? as usize;
    let cd_offset = read_u32(bytes, eocd_offset + 16)? as usize;
    let cd_end = cd_offset.checked_add(cd_size)?;
    if cd_end > bytes.len() {
        return None;
    }
    let mut pos = cd_offset;
    let mut fallback: Option<(u16, usize, usize)> = None;
    while pos + 46 <= cd_end && &bytes[pos..pos + 4] == CD_SIG {
        let method = read_u16(bytes, pos + 10)?;
        let comp_size = read_u32(bytes, pos + 20)? as usize;
        let name_len = read_u16(bytes, pos + 28)? as usize;
        let extra_len = read_u16(bytes, pos + 30)? as usize;
        let comment_len = read_u16(bytes, pos + 32)? as usize;
        let local_offset = read_u32(bytes, pos + 42)? as usize;
        let name_start = pos + 46;
        let name_end = name_start.checked_add(name_len)?;
        if name_end > cd_end {
            return None;
        }
        let name = std::str::from_utf8(&bytes[name_start..name_end]).ok()?;
        if name == "xl/worksheets/sheet1.xml" {
            return decompress_local_entry(bytes, local_offset, method, comp_size);
        }
        if fallback.is_none() && name.starts_with("xl/worksheets/sheet") && name.ends_with(".xml") {
            fallback = Some((method, local_offset, comp_size));
        }
        pos = name_end.checked_add(extra_len)?.checked_add(comment_len)?;
    }
    let (method, local_offset, comp_size) = fallback?;
    decompress_local_entry(bytes, local_offset, method, comp_size)
}

fn decompress_local_entry(
    bytes: &[u8],
    local_offset: usize,
    method: u16,
    comp_size: usize,
) -> Option<String> {
    if local_offset + 30 > bytes.len() || &bytes[local_offset..local_offset + 4] != ZIP_MAGIC {
        return None;
    }
    let name_len = read_u16(bytes, local_offset + 26)? as usize;
    let extra_len = read_u16(bytes, local_offset + 28)? as usize;
    let data_start = local_offset
        .checked_add(30)?
        .checked_add(name_len)?
        .checked_add(extra_len)?;
    let data_end = data_start.checked_add(comp_size)?;
    if data_end > bytes.len() {
        return None;
    }
    let slice = &bytes[data_start..data_end];
    let raw = match method {
        0 => slice.to_vec(),
        8 => {
            let mut decoder = DeflateDecoder::new(slice);
            let mut out = Vec::new();
            decoder.read_to_end(&mut out).ok()?;
            out
        }
        _ => return None,
    };
    String::from_utf8(raw).ok()
}

fn find_eocd(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < 22 {
        return None;
    }
    let min_start = bytes.len().saturating_sub(22 + 65535);
    (min_start..=bytes.len() - 22)
        .rev()
        .find(|&idx| &bytes[idx..idx + 4] == EOCD_SIG)
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice: [u8; 2] = bytes.get(offset..offset + 2)?.try_into().ok()?;
    Some(u16::from_le_bytes(slice))
}

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice: [u8; 4] = bytes.get(offset..offset + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(slice))
}

fn parse_sheet_xml_rows(xml: &str) -> Vec<[f64; 2]> {
    let mut coords = Vec::new();
    let mut rest = xml;
    while let Some(row_start) = rest.find("<row") {
        let after_tag = &rest[row_start..];
        let Some(row_end) = after_tag.find("</row>") else {
            break;
        };
        let row_body = &after_tag[..row_end];
        let values = extract_row_numbers(row_body);
        if values.len() >= 2 {
            coords.push([values[0], values[1]]);
        }
        rest = &after_tag[row_end + 6..];
    }
    coords
}

fn extract_row_numbers(row_xml: &str) -> Vec<f64> {
    let mut values = Vec::new();
    let mut rest = row_xml;
    while let Some(v_start) = rest.find("<v>") {
        let after = &rest[v_start + 3..];
        let Some(v_end) = after.find("</v>") else {
            break;
        };
        if let Ok(num) = after[..v_end].trim().parse::<f64>()
            && num.is_finite()
        {
            values.push(num);
        }
        rest = &after[v_end + 4..];
    }
    values
}

fn parse_delimited_text(text: &str) -> Vec<[f64; 2]> {
    let mut coords = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let values: Vec<f64> = trimmed
            .split(|c: char| c == ',' || c == ';' || c == '\t' || c.is_whitespace())
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse::<f64>().ok())
            .filter(|val| val.is_finite())
            .collect();
        if values.len() >= 2 {
            coords.push([values[0], values[1]]);
        }
    }
    coords
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sheet_xml_numeric_rows() {
        let xml = r#"<worksheet><sheetData><row r="1"><c r="A1" t="n"><v>0</v></c><c r="B1" t="n"><v>0</v></c></row><row r="2"><c r="A2" t="n"><v>10</v></c><c r="B2" t="n"><v>0</v></c></row><row r="3"><c r="A3" t="n"><v>10</v></c><c r="B3" t="n"><v>5</v></c></row></sheetData></worksheet>"#;
        let rows = parse_sheet_xml_rows(xml);
        assert_eq!(rows, vec![[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]]);
    }

    #[test]
    fn parses_delimited_text_rows() {
        let rows = parse_delimited_text("0, 0\n10, 0\n10, 5\n");
        assert_eq!(rows, vec![[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]]);
    }
}
