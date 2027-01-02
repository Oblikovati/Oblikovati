// SPDX-License-Identifier: GPL-2.0-only
//! Tangent edge chain queries for the Fillet selection modes.
use super::super::*;
use super::dist3;
use crate::vec3::{dot as dot3, sub as sub3};

type EdgeEnds = (Vec<u8>, [([f64; 3], [f64; 3]); 2]);

impl NamedSolid {
    /// Expand a seed named edge to all G1 tangent-continuous edges on this solid.
    pub fn tangent_edge_chain(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        seed_edge: &[u8],
    ) -> Result<Vec<Vec<u8>>, String> {
        let endpoints = self.collect_edge_tangents(history, document)?;
        let Some(seed_idx) = endpoints
            .iter()
            .position(|(k, _)| k.as_slice() == seed_edge)
        else {
            return Ok(vec![seed_edge.to_vec()]);
        };
        Ok(bfs_tangent_chain(&endpoints, seed_idx))
    }

    fn collect_edge_tangents(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<EdgeEnds>, String> {
        let mut endpoints = Vec::new();
        for key in self.edge_reference_keys(history, document)? {
            if let Ok(segs) = self.edge_display_segments(history, document, &key, 0.001)
                && let (Some(first), Some(last)) = (segs.first(), segs.last())
                && let Some(t_start) = unit_vec3(sub3(first[1], first[0]))
                && let Some(t_end) = unit_vec3(sub3(last[0], last[1]))
            {
                endpoints.push((key, [(first[0], t_start), (last[1], t_end)]));
            }
        }
        Ok(endpoints)
    }
}

fn bfs_tangent_chain(endpoints: &[EdgeEnds], seed_idx: usize) -> Vec<Vec<u8>> {
    let mut visited = vec![false; endpoints.len()];
    let mut queue = std::collections::VecDeque::from([seed_idx]);
    let mut chain = Vec::new();
    visited[seed_idx] = true;
    while let Some(cur) = queue.pop_front() {
        chain.push(endpoints[cur].0.clone());
        let cur_ends = endpoints[cur].1;
        for (next_idx, (_, next_ends)) in endpoints.iter().enumerate() {
            if !visited[next_idx] && edges_tangent_linked(&cur_ends, next_ends) {
                visited[next_idx] = true;
                queue.push_back(next_idx);
            }
        }
    }
    chain
}

fn edges_tangent_linked(
    cur_ends: &[([f64; 3], [f64; 3]); 2],
    next_ends: &[([f64; 3], [f64; 3]); 2],
) -> bool {
    cur_ends.iter().any(|(cp, ct)| {
        next_ends
            .iter()
            .any(|(np, nt)| dist3(*cp, *np) < 1e-3 && dot3(*ct, *nt) < -0.985)
    })
}

fn unit_vec3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (len > crate::tolerances::DIRECTION_TOL).then_some([v[0] / len, v[1] / len, v[2] / len])
}
