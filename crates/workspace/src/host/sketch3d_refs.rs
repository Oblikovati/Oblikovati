// SPDX-License-Identifier: GPL-2.0-only
//! Model items that a 3D sketch command names with the reference of a click (#4308).

use oblikovati_foundation::DomainError;
use oblikovati_part::{EvaluatedPart, PartDocument};
use serde_json::Value;

/// The fields of the 3D sketch requests that name points, edges, and lines.
const REFERENCE_FIELDS: [&str; 3] = ["refs", "workRefs", "faceRefs"];

/// A named point or straight line of the model.
pub(super) enum NamedItem {
    Point(String, [f64; 3]),
    Line(String, [[f64; 3]; 2]),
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
    let lists = REFERENCE_FIELDS
        .iter()
        .filter_map(|field| request.get(field)?.as_array());
    let names = lists.flatten().filter_map(Value::as_str);
    let clicked = names.filter(|name| is_clicked_item(name));
    clicked
        .map(|name| named_item(evaluated, part, name))
        .collect()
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
        lines => Err(DomainError::Validation {
            subject: format!("3D sketch reference {name:?}"),
            expected: format!(
                "a point or a straight line, got a curve of {} chords",
                lines.len()
            ),
        }),
    }
}
