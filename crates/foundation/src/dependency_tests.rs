// SPDX-License-Identifier: GPL-2.0-only
//! Order, cycles, and refusals of the dependency graph.
use crate::{DependencyError, DependencyGraph};

/// Node 1 drives 2 and 3; both drive 4. Node 5 is alone.
fn diamond() -> DependencyGraph<u64> {
    let mut graph = DependencyGraph::default();
    for id in [4, 3, 2, 1, 5] {
        graph.insert(id).unwrap();
    }
    graph.replace_drivers(2, &[1]).unwrap();
    graph.replace_drivers(3, &[1]).unwrap();
    graph.replace_drivers(4, &[2, 3, 2]).unwrap();
    graph
}

#[test]
fn recompute_order_puts_drivers_first_and_breaks_ties_by_insertion() {
    let graph = diamond();
    assert_eq!(graph.recompute_order(1).unwrap(), [1, 3, 2, 4]);
    assert_eq!(graph.recompute_order(2).unwrap(), [2, 4]);
    assert_eq!(graph.recompute_order(5).unwrap(), [5]);
}

#[test]
fn drivers_and_readers_are_distinct_and_in_insertion_order() {
    let mut graph = diamond();
    assert_eq!(graph.drivers(4).unwrap(), [3, 2]);
    assert_eq!(graph.readers(1).unwrap(), [3, 2]);
    graph.replace_drivers(4, &[2]).unwrap();
    assert!(graph.readers(3).unwrap().is_empty());
    assert_eq!(graph.recompute_order(3).unwrap(), [3]);
}

#[test]
fn a_cycle_or_a_missing_driver_leaves_the_edges_as_they_were() {
    let mut graph = diamond();
    let cycle = graph.replace_drivers(1, &[5, 4]).unwrap_err();
    assert_eq!(cycle, DependencyError::Cycle { id: 1, driver: 4 });
    assert!(cycle.to_string().contains("dependency 1 reading 4"));
    let own = graph.replace_drivers(5, &[5]).unwrap_err();
    assert_eq!(own, DependencyError::Cycle { id: 5, driver: 5 });
    let missing = graph.replace_drivers(4, &[1, 9]).unwrap_err();
    assert_eq!(missing, DependencyError::Missing(9));
    assert!(missing.to_string().contains("dependency ID 9"));
    assert!(graph.drivers(1).unwrap().is_empty());
    assert_eq!(graph.drivers(4).unwrap(), [3, 2]);
}

#[test]
fn only_a_node_without_readers_can_leave_the_graph() {
    let mut graph = diamond();
    let used = graph.remove(2).unwrap_err();
    assert!(used.to_string().contains("has readers [4]"), "{used}");
    graph.remove(4).unwrap();
    graph.remove(2).unwrap();
    assert_eq!(graph.readers(1).unwrap(), [3]);
    assert_eq!(graph.remove(2), Err(DependencyError::Missing(2)));
    assert!(graph.recompute_order(2).is_err());
}

#[test]
fn a_registered_number_cannot_be_registered_again() {
    let error = diamond().insert(3).unwrap_err();
    assert_eq!(error, DependencyError::Duplicate(3));
    assert!(error.to_string().contains("expected an unused ID"));
}
