// SPDX-License-Identifier: GPL-2.0-only
//! One wire from edges in any sequence.
//!
//! The wire tool of the kernel leaves an edge out when it does not touch the wire yet, and the next
//! edge that fits clears that error. The boundary of a face that the kernel made can have such a
//! sequence, and the face then lost a side without a message (#4405).
use martensite_tkbrep::topods::{Edge, Wire};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeWire, BRepBuilderAPIWireError};

/// Join all `edges` into one wire. `label` starts the message when an edge does not fit.
///
/// # Example
/// `let wire = joined_wire(&edges, "definition loop")?;`
pub(super) fn joined_wire(edges: &[Edge], label: &str) -> Result<Wire, String> {
    let mut maker = BRepBuilderAPIMakeWire::new();
    let mut waiting: Vec<usize> = (0..edges.len()).collect();
    while !waiting.is_empty() {
        let apart = add_touching(&mut maker, edges, &waiting, label)?;
        if apart.len() == waiting.len() {
            let count = edges.len();
            return Err(format!(
                "{label}: edges {apart:?} of {count} do not touch the others, expected one wire"
            ));
        }
        waiting = apart;
    }
    maker.wire().map_err(|cause| format!("{label}: {cause}"))
}

/// Add the edges that touch the wire, and give the numbers of the others.
fn add_touching(
    maker: &mut BRepBuilderAPIMakeWire,
    edges: &[Edge],
    waiting: &[usize],
    label: &str,
) -> Result<Vec<usize>, String> {
    let mut apart = Vec::new();
    for &index in waiting {
        maker
            .add_edge(&edges[index])
            .map_err(|cause| format!("{label} edge {index}: {cause}"))?;
        if maker.error() != BRepBuilderAPIWireError::WireDone {
            apart.push(index);
        }
    }
    Ok(apart)
}

#[cfg(test)]
#[path = "joined_wire_tests.rs"]
mod tests;
