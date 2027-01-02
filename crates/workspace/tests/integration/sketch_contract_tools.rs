// SPDX-License-Identifier: GPL-2.0-only
//! Each sketch tool that sends a contract request does its work in the open sketch (#4395, #4426).

use crate::sketch_bench::SketchBench;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use serde_json::json;

fn bench_with_line() -> (SketchBench, u64) {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [1.0, 0.0]]}));
    (bench, line)
}

/// Start the tool, give it the entities and the fields, and commit it.
fn run(bench: &mut SketchBench, command: &str, entities: &[u64], fields: &[(&str, &str)]) {
    let started = bench
        .workspace
        .start_command_in_repl(command, ToolLaunchMode::Create);
    started.unwrap_or_else(|cause| panic!("{command}: {cause}"));
    let ids = entities.iter().map(u64::to_string).collect();
    if !entities.is_empty() {
        let ids = PanelValue::Selection(ids);
        bench.workspace.edit_active_tool_field("entities", ids);
    }
    for (field, value) in fields {
        let value = PanelValue::Text((*value).into());
        bench.workspace.edit_active_tool_field(field, value);
    }
    let done = bench.workspace.commit_active_tool(false);
    done.unwrap_or_else(|cause| panic!("{command}: {cause}"));
}

#[test]
fn offset_makes_a_parallel_line() {
    let (mut bench, line) = bench_with_line();
    run(&mut bench, "Sketch.Offset", &[line], &[("primary", "3 mm")]);
    assert_eq!(bench.of_kind("line").len(), 2);
}

#[test]
fn a_rectangular_pattern_makes_the_copies() {
    let (mut bench, line) = bench_with_line();
    let fields = [("sides", "3"), ("primary", "20 mm")];
    run(&mut bench, "Sketch.RectangularPattern", &[line], &fields);
    assert_eq!(bench.of_kind("line").len(), 3);
}

#[test]
fn a_block_takes_the_selected_entities() {
    let (mut bench, line) = bench_with_line();
    run(
        &mut bench,
        "Sketch.CreateBlock",
        &[line],
        &[("text", "Key")],
    );
    let listed = bench.ok("sketch.blockDefinitions.list", json!({}));
    assert!(listed.to_string().contains("Key"), "{listed}");
}

fn dimension_count(bench: &mut SketchBench) -> usize {
    let listed = bench.ok("sketch.dimensions", json!({"sketchIndex": bench.sketch}));
    listed["dimensions"].as_array().map_or(0, Vec::len)
}

#[test]
fn auto_dimension_adds_dimensions() {
    let (mut bench, _) = bench_with_line();
    run(&mut bench, "Sketch.AutoDimension", &[], &[]);
    assert!(dimension_count(&mut bench) > 0);
}

/// The option is about a size that the user types while drawing. The dimensions are the purpose
/// of this tool, thus the option must not remove them (#4430).
#[test]
fn auto_dimension_adds_dimensions_when_typed_sizes_make_none() {
    let (mut bench, _) = bench_with_line();
    let mut options = bench.workspace.sketch_options().clone();
    options.create_dimensions_on_value_input = false;
    bench
        .workspace
        .set_sketch_options(options)
        .expect("options");
    run(&mut bench, "Sketch.AutoDimension", &[], &[]);
    assert!(dimension_count(&mut bench) > 0);
}
