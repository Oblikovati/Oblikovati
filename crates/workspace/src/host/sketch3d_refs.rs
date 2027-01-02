// SPDX-License-Identifier: GPL-2.0-only
//! Model items that a 3D sketch command names with the reference of a click (#4308).

use oblikovati_foundation::DomainError;
use oblikovati_part::{EvaluatedPart, PartDocument};
use serde_json::Value;

/// The fields of the 3D sketch requests that name points, edges, and lines.
const REFERENCE_FIELDS: [&str; 3] = ["refs", "workRefs", "faceRefs"];

/// A named point, straight line, or curved edge of the model. A round edge also has its center and
/// the normal about which its path goes counterclockwise.
pub(super) enum NamedItem {
    Point(String, [f64; 3]),
    Line(String, [[f64; 3]; 2]),
    Curve(String, Option<[[f64; 3]; 2]>, Vec<[f64; 3]>),
}

/// The exact shape of each edge, vertex, and sketch line in `request`. The other references
/// (work features, faces, and the names of the API) have their own tables.
pub(super) fn named_items(
    evaluated: &EvaluatedPart,
    part: &PartDocument,
    request: &[u8],
) -> Result<Vec<NamedItem>, DomainError> {
    // A request that is not JSON gets its error from the command itself.
    let request: Value = serde_json::from_slice(request).unwrap_or_default();
    let mut items = Vec::new();
    for name in request_reference_names(&request) {
        if is_clicked_item(name) {
            items.push(named_item(evaluated, part, name)?);
        } else {
            items.extend(numbered_item(evaluated, name)?);
        }
    }
    Ok(items)
}

fn request_reference_names(request: &Value) -> impl Iterator<Item = &str> {
    REFERENCE_FIELDS
        .iter()
        .filter_map(|field| request.get(field)?.as_array())
        .flatten()
        .filter_map(Value::as_str)
}

/// The exact edge or vertex of a short name such as `edge:3` or `vertex/0` (#4397). A number
/// after the last one gives no item, and the reply of the command tells that.
fn numbered_item(evaluated: &EvaluatedPart, name: &str) -> Result<Option<NamedItem>, DomainError> {
    let number = |kind: &str| {
        let rest = name.trim().strip_prefix(kind)?;
        rest.strip_prefix([':', '/'])?.parse::<usize>().ok()
    };
    if let Some(number) = number("vertex") {
        let at = evaluated.numbered_vertex(number)?;
        return Ok(at.map(|at| NamedItem::Point(name.to_owned(), at)));
    }
    let Some(number) = number("edge") else {
        return Ok(None);
    };
    let Some(key) = evaluated.numbered_edge(number)? else {
        return Ok(None);
    };
    edge_item(evaluated, name, &key).map(Some)
}

/// A straight edge has two points in its path.
fn edge_item(evaluated: &EvaluatedPart, name: &str, key: &[u8]) -> Result<NamedItem, DomainError> {
    let (round, path) = evaluated.edge_path(key)?;
    Ok(match <[[f64; 3]; 2]>::try_from(path) {
        Ok(ends) => NamedItem::Line(name.to_owned(), ends),
        Err(path) => NamedItem::Curve(name.to_owned(), round, path),
    })
}

fn is_clicked_item(name: &str) -> bool {
    // The short `edge:<number>` is a name of the API, and a key is much longer.
    let is_key = name
        .strip_prefix("edge:")
        .is_some_and(|key| key.len() > MAXIMUM_ORDINAL);
    is_key || name.starts_with("sketch:") || name.contains(',')
}

/// The most digits of a number in the short names of edges.
const MAXIMUM_ORDINAL: usize = 10;

fn named_item(
    evaluated: &EvaluatedPart,
    part: &PartDocument,
    name: &str,
) -> Result<NamedItem, DomainError> {
    match evaluated.item_outline(part, name)?.as_slice() {
        [[start, end]] if start == end => Ok(NamedItem::Point(name.to_owned(), *start)),
        [line] => Ok(NamedItem::Line(name.to_owned(), *line)),
        _ if let Some(key) = edge_key(name) => edge_item(evaluated, name, &key),
        lines => Err(DomainError::Validation {
            subject: format!("3D sketch reference {name:?}"),
            expected: format!(
                "a point, a line, or an edge, got a sketch curve of {} chords; \
                 sketch3d.includeSketch copies the curves of a sketch",
                lines.len()
            ),
        }),
    }
}

/// The bytes of the reference key in `edge:<key>`.
fn edge_key(name: &str) -> Option<Vec<u8>> {
    let digits = name.strip_prefix("edge:")?.as_bytes();
    let (pairs, []) = digits.as_chunks::<2>() else {
        return None;
    };
    let byte = |pair: &[u8; 2]| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok();
    pairs.iter().map(byte).collect()
}
