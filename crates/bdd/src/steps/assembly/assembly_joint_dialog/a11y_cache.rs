// SPDX-License-Identifier: GPL-2.0-only
//! Provenance-keyed read-only AT-SPI snapshot cache for consecutive steps (#4302).
//!
//! Keyed on `(active_document_id, provenance.entries().len())` so ANY click, key,
//! text input, or wire RPC anywhere in `oblikovati-bdd` automatically invalidates it.

use crate::{a11y::A11yNode, world::BddWorld};
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

const CACHE_TTL: Duration = Duration::from_secs(2);

type CacheKey = (Option<u64>, usize);

thread_local! {
    static SNAPSHOT: RefCell<Option<(CacheKey, Instant, Vec<A11yNode>)>> = const { RefCell::new(None) };
}

fn cache_key(world: &BddWorld) -> CacheKey {
    (
        world.shell.active_document_id,
        world.provenance.entries().len(),
    )
}

pub(super) fn invalidate() {
    SNAPSHOT.with(|cell| *cell.borrow_mut() = None);
}

pub(super) fn store(world: &BddWorld, nodes: Vec<A11yNode>) {
    let key = cache_key(world);
    SNAPSHOT.with(|cell| *cell.borrow_mut() = Some((key, Instant::now(), nodes)));
}

pub(super) fn fresh_snapshot(world: &BddWorld) -> Option<Vec<A11yNode>> {
    let key = cache_key(world);
    SNAPSHOT.with(|cell| {
        let guard = cell.borrow();
        let (k, ts, nodes) = guard.as_ref()?;
        (*k == key && ts.elapsed() <= CACHE_TTL).then(|| nodes.clone())
    })
}

pub(super) fn query_cached(world: &BddWorld) -> Vec<A11yNode> {
    if let Some(nodes) = fresh_snapshot(world) {
        return nodes;
    }
    let nodes = world.query_widgets().unwrap_or_default();
    if !nodes.is_empty() {
        store(world, nodes.clone());
    }
    nodes
}

fn match_all(nodes: &[A11yNode], queries: &[&str]) -> Option<Vec<A11yNode>> {
    let mut found = Vec::with_capacity(queries.len());
    for q in queries {
        let node = crate::a11y::find_widget_by_name(nodes, q)?;
        found.push(node.clone());
    }
    Some(found)
}

pub(super) fn wait_for_all_cached(world: &BddWorld, queries: &[&str]) -> Vec<A11yNode> {
    if let Some(nodes) = fresh_snapshot(world)
        && let Some(found) = match_all(&nodes, queries)
    {
        return found;
    }
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if let Ok(nodes) = world.query_widgets()
            && let Some(found) = match_all(&nodes, queries)
        {
            store(world, nodes);
            return found;
        }
        assert!(
            Instant::now() < deadline,
            "accessible widgets {queries:?} did not all appear within 3s"
        );
        std::thread::sleep(Duration::from_millis(40));
    }
}

pub(super) fn wait_for_one_cached(world: &BddWorld, query: &str) -> A11yNode {
    wait_for_all_cached(world, &[query])
        .into_iter()
        .next()
        .expect("single cached widget")
}

pub(super) fn assert_all_absent_cached(world: &BddWorld, queries: &[&str]) {
    if let Some(nodes) = fresh_snapshot(world)
        && queries
            .iter()
            .all(|q| crate::a11y::find_widget_by_name(&nodes, q).is_none())
    {
        return;
    }
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if let Ok(nodes) = world.query_widgets()
            && queries
                .iter()
                .all(|q| crate::a11y::find_widget_by_name(&nodes, q).is_none())
        {
            store(world, nodes);
            return;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    panic!("expected accessible widgets {queries:?} to all be absent");
}
