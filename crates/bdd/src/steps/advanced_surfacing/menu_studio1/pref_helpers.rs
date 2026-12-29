// SPDX-License-Identifier: GPL-2.0-only
//! Shared live wire-RPC parameter and collection helpers for `menu_studio1` steps (#4405).

use crate::steps::advanced_surfacing::assertions::live_bodies;
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    wire::{CollectionsCreateArgs, CollectionsDeleteArgs, ParameterNameArgs, ParameterSetArgs},
};

pub(super) fn upsert_param(world: &BddWorld, name: &str, expression: &str) {
    let client = world.client().expect("wire client");
    let args = ParameterSetArgs {
        name: name.into(),
        expression: expression.into(),
        value_type: String::new(),
        kind: String::new(),
    };
    if client
        .parameters()
        .get(&ParameterNameArgs { name: name.into() })
        .is_ok()
    {
        client
            .parameters()
            .set(&args)
            .unwrap_or_else(|e| panic!("parameters.set({name}={expression}) failed: {e}"));
    } else {
        client
            .parameters()
            .add(&args)
            .unwrap_or_else(|e| panic!("parameters.add({name}={expression}) failed: {e}"));
    }
}

pub(super) fn get_param_expr(world: &BddWorld, name: &str) -> String {
    world
        .client()
        .expect("wire client")
        .parameters()
        .get(&ParameterNameArgs { name: name.into() })
        .unwrap_or_else(|e| panic!("parameters.get({name}) failed: {e}"))
        .expression
}

pub(super) fn list_collections(world: &BddWorld) -> Vec<(String, String, bool)> {
    world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default()
        .into_iter()
        .map(|c| (c.id, c.name, c.reference_lock))
        .collect()
}

pub(super) fn has_collection(world: &BddWorld, target: &str) -> bool {
    list_collections(world)
        .iter()
        .any(|(_, name, _)| name == target)
}

pub(super) fn create_collection(world: &BddWorld, name: &str, reference_lock: bool) {
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("expected live body before creating collection")
        .key;
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: name.into(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock,
            body_keys: Some(vec![key]),
        })
        .unwrap_or_else(|e| panic!("collections.create({name}) failed: {e}"));
}

pub(super) fn delete_collections_with_prefix(world: &BddWorld, prefix: &str) {
    for (id, name, _) in list_collections(world) {
        if name.starts_with(prefix) {
            world
                .client()
                .expect("wire client")
                .collections()
                .delete(&CollectionsDeleteArgs { id })
                .unwrap_or_else(|e| panic!("collections.delete({name}) failed: {e}"));
        }
    }
}
