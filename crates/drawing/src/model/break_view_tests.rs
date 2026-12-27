// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::DrawingBaseViewDefinition;
use oblikovati_api::types::{BASE_VIEW_FRONT, BASE_VIEW_TOP};

fn sample_drawing() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("elongated-block.opd").unwrap();
    let base =
        DrawingBaseViewDefinition::new("VIEW:1", BASE_VIEW_FRONT, 0.02, [210.0, 100.0]).unwrap();
    let child = DrawingBaseViewDefinition::new_projected(
        "VIEW:2",
        "VIEW:1",
        BASE_VIEW_TOP,
        0.02,
        [210.0, 180.0],
    )
    .unwrap();
    doc.add_base_view_definition(0, base).unwrap();
    doc.add_base_view_definition(0, child).unwrap();
    doc
}

#[test]
fn add_break_without_propagation_leaves_parent_unbroken() {
    let mut doc = sample_drawing();
    let spec = DrawingBreakSpec {
        name: String::new(),
        style: DrawingBreakStyle::Structural,
        orientation: DrawingBreakOrientation::Horizontal,
        start_offset_mm: 20.0,
        end_offset_mm: -20.0,
        gap_mm: 5.0,
        display_amplitude: 1.0,
        symbols: 1,
        propagate_to_parent: false,
    };
    let created = doc.add_view_break(0, "VIEW:2", spec).unwrap();
    assert_eq!(created, "Break1");
    let views = &doc.sheets()[0].views;
    assert!(views[0].breaks.is_empty());
    assert_eq!(views[1].breaks.len(), 1);
    assert_eq!(views[1].breaks[0].start_offset_mm, -20.0);
    assert_eq!(views[1].breaks[0].end_offset_mm, 20.0);
    assert_eq!(views[1].breaks[0].removed_span_mm(), 35.0);
}

#[test]
fn add_break_with_propagation_breaks_parent_too() {
    let mut doc = sample_drawing();
    let spec = DrawingBreakSpec {
        name: String::new(),
        style: DrawingBreakStyle::Structural,
        orientation: DrawingBreakOrientation::Horizontal,
        start_offset_mm: -20.0,
        end_offset_mm: 20.0,
        gap_mm: 5.0,
        display_amplitude: 1.0,
        symbols: 2,
        propagate_to_parent: true,
    };
    doc.add_view_break(0, "VIEW:2", spec).unwrap();
    let views = &doc.sheets()[0].views;
    assert_eq!(views[0].breaks.len(), 1);
    assert_eq!(views[1].breaks.len(), 1);
    assert_eq!(views[0].breaks[0].name, "Break1");
    assert_eq!(views[0].breaks[0].symbols, 2);
}

#[test]
fn edit_break_updates_style_and_disables_symbols_for_rectangular() {
    let mut doc = sample_drawing();
    let spec = DrawingBreakSpec {
        name: String::new(),
        style: DrawingBreakStyle::Structural,
        orientation: DrawingBreakOrientation::Horizontal,
        start_offset_mm: -20.0,
        end_offset_mm: 20.0,
        gap_mm: 5.0,
        display_amplitude: 1.0,
        symbols: 1,
        propagate_to_parent: false,
    };
    let name = doc.add_view_break(0, "VIEW:2", spec).unwrap();
    let changed = DrawingBreakSpec {
        style: DrawingBreakStyle::Rectangular,
        ..doc.sheets()[0].views[1].breaks[0].clone()
    };
    assert_eq!(changed.name, name);
    doc.replace_view_break(0, "VIEW:2", changed).unwrap();
    let brk = &doc.sheets()[0].views[1].breaks[0];
    assert_eq!(brk.style, DrawingBreakStyle::Rectangular);
    assert!(!brk.style.allows_symbols());
}
