// SPDX-License-Identifier: GPL-2.0-only
//! Bounded alias dereferencing and recursive YAML merge-key (`<<`) resolution.

use super::scalar::{is_map_tag, is_merge_key_scalar, is_seq_tag, scalar_to_value};
use super::{PackageCodecError, YamlGraph, YamlLimits, YamlNode};
use serde_yaml_ng::value::{Tag, TaggedValue};
use serde_yaml_ng::{Mapping, Value};

struct ResolveState {
    limits: YamlLimits,
    alias_expansions: usize,
    resolved_nodes: usize,
    active_anchors: Vec<usize>,
}

impl ResolveState {
    fn new(limits: YamlLimits) -> Self {
        Self {
            limits,
            alias_expansions: 0,
            resolved_nodes: 0,
            active_anchors: Vec::new(),
        }
    }

    fn count_node(&mut self) -> Result<(), PackageCodecError> {
        self.resolved_nodes += 1;
        if self.resolved_nodes > self.limits.max_resolved_nodes {
            return Err(PackageCodecError(format!(
                "YAML input: expanded node count exceeds limit of {}",
                self.limits.max_resolved_nodes
            )));
        }
        Ok(())
    }

    fn enter_alias(&mut self, anchor_id: usize, name: &str) -> Result<(), PackageCodecError> {
        if self.active_anchors.contains(&anchor_id) {
            return Err(PackageCodecError(format!(
                "YAML input: cyclic alias reference '*{name}'"
            )));
        }
        self.alias_expansions += 1;
        if self.alias_expansions > self.limits.max_alias_expansions {
            return Err(PackageCodecError(format!(
                "YAML input: alias expansion count exceeds limit of {}",
                self.limits.max_alias_expansions
            )));
        }
        self.active_anchors.push(anchor_id);
        Ok(())
    }

    fn exit_alias(&mut self) {
        self.active_anchors.pop();
    }
}

pub(super) fn resolve_root(
    graph: &YamlGraph,
    limits: YamlLimits,
) -> Result<Mapping, PackageCodecError> {
    let mut state = ResolveState::new(limits);
    let root = resolve_node(graph, graph.root, 0, &mut state)?;
    match root {
        Value::Mapping(mapping) => Ok(mapping),
        other => Err(PackageCodecError(format!(
            "YAML input: expected one valid schema-2 mapping, got {other:?}"
        ))),
    }
}

fn resolve_node(
    graph: &YamlGraph,
    node_id: usize,
    depth: usize,
    state: &mut ResolveState,
) -> Result<Value, PackageCodecError> {
    if depth > state.limits.max_depth {
        return Err(PackageCodecError(format!(
            "YAML input: nesting depth exceeds limit of {}",
            state.limits.max_depth
        )));
    }
    state.count_node()?;
    let node = graph
        .nodes
        .get(node_id)
        .ok_or_else(|| PackageCodecError("YAML input: internal invalid node reference".into()))?;
    match node {
        YamlNode::Alias { anchor_id, name } => {
            let target = *graph.anchors.get(*anchor_id).ok_or_else(|| {
                PackageCodecError(format!("YAML input: unknown anchor '*{name}'"))
            })?;
            state.enter_alias(*anchor_id, name)?;
            let resolved = resolve_node(graph, target, depth + 1, state);
            state.exit_alias();
            resolved
        }
        YamlNode::Scalar { value, style, tag } => scalar_to_value(value, *style, tag.as_deref()),
        YamlNode::Sequence { items, tag } => {
            let mut out = Vec::with_capacity(items.len());
            for &item_id in items {
                out.push(resolve_node(graph, item_id, depth + 1, state)?);
            }
            let seq = Value::Sequence(out);
            wrap_collection_tag(seq, tag.as_deref(), is_seq_tag)
        }
        YamlNode::Mapping { entries, tag } => {
            let mapping = resolve_mapping(graph, entries, depth, state)?;
            wrap_collection_tag(Value::Mapping(mapping), tag.as_deref(), is_map_tag)
        }
    }
}

fn wrap_collection_tag(
    value: Value,
    tag: Option<&str>,
    is_standard: fn(&str) -> bool,
) -> Result<Value, PackageCodecError> {
    match tag {
        None => Ok(value),
        Some(t) if is_standard(t) => Ok(value),
        Some(t) => Ok(Value::Tagged(Box::new(TaggedValue {
            tag: Tag::new(t),
            value,
        }))),
    }
}

fn resolve_mapping(
    graph: &YamlGraph,
    entries: &[(usize, usize)],
    depth: usize,
    state: &mut ResolveState,
) -> Result<Mapping, PackageCodecError> {
    let mut result = Mapping::new();
    let mut merge_target: Option<usize> = None;

    for &(key_id, value_id) in entries {
        if is_node_merge_key(graph, key_id, depth + 1, state)? {
            if merge_target.is_some() {
                return Err(PackageCodecError(
                    "YAML mapping: duplicate merge key '<<'".into(),
                ));
            }
            merge_target = Some(value_id);
            continue;
        }
        let key = resolve_node(graph, key_id, depth + 1, state)?;
        if result.contains_key(&key) {
            return Err(PackageCodecError(format!(
                "YAML mapping: duplicate explicit key {key:?}"
            )));
        }
        let value = resolve_node(graph, value_id, depth + 1, state)?;
        result.insert(key, value);
    }

    if let Some(target_id) = merge_target {
        // Resolve the merge target first so nested merges inside it are expanded.
        let resolved_target = resolve_node(graph, target_id, depth + 1, state)?;
        apply_merge_target(&mut result, resolved_target)?;
    }

    Ok(result)
}

fn is_node_merge_key(
    graph: &YamlGraph,
    node_id: usize,
    depth: usize,
    state: &mut ResolveState,
) -> Result<bool, PackageCodecError> {
    if depth > state.limits.max_depth {
        return Err(PackageCodecError(format!(
            "YAML input: nesting depth exceeds limit of {}",
            state.limits.max_depth
        )));
    }
    let node = graph
        .nodes
        .get(node_id)
        .ok_or_else(|| PackageCodecError("YAML input: internal invalid node reference".into()))?;
    match node {
        YamlNode::Alias { anchor_id, name } => {
            let target = *graph.anchors.get(*anchor_id).ok_or_else(|| {
                PackageCodecError(format!("YAML input: unknown anchor '*{name}'"))
            })?;
            state.enter_alias(*anchor_id, name)?;
            let is_merge = is_node_merge_key(graph, target, depth + 1, state);
            state.exit_alias();
            is_merge
        }
        other => is_merge_key_scalar(other),
    }
}

fn apply_merge_target(result: &mut Mapping, target: Value) -> Result<(), PackageCodecError> {
    match target {
        Value::Mapping(source) => {
            merge_into(result, source);
            Ok(())
        }
        Value::Sequence(sources) => {
            for item in sources {
                match item {
                    Value::Mapping(source) => merge_into(result, source),
                    other => {
                        return Err(PackageCodecError(format!(
                            "YAML merge key <<: expected mapping in merge sequence, got {other:?}"
                        )));
                    }
                }
            }
            Ok(())
        }
        other => Err(PackageCodecError(format!(
            "YAML merge key <<: expected mapping or sequence of mappings, got {other:?}"
        ))),
    }
}

fn merge_into(result: &mut Mapping, source: Mapping) {
    for (key, value) in source {
        if !result.contains_key(&key) {
            result.insert(key, value);
        }
    }
}
