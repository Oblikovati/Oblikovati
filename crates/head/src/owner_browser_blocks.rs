// SPDX-License-Identifier: GPL-2.0-only
//! Populate model-browser block definitions, instances, and effective Geometry Properties styles.
use oblikovati_gui::{GuiBrowserBlockInstance, GuiModelBrowser, GuiSketchLineStyle};
use oblikovati_model::document_sketch::SketchLineStyle;

fn gui_style(style: SketchLineStyle) -> GuiSketchLineStyle {
    GuiSketchLineStyle {
        color: style.color,
        line_type: style.line_type,
        weight: style.weight,
        scale: style.scale,
    }
}

pub(super) fn populate_browser_blocks(
    browser: &mut GuiModelBrowser,
    snapshot: &oblikovati_model::history::DocumentSnapshot,
) -> Result<(), String> {
    browser.block_definitions = snapshot
        .sketches
        .block_definitions()
        .iter()
        .map(|definition| definition.name().to_owned())
        .collect();
    browser.block_definition_styles = snapshot
        .sketches
        .block_definitions()
        .iter()
        .map(|definition| {
            let name = definition.name().to_owned();
            let style = gui_style(snapshot.sketches.effective_block_definition_style(&name));
            (name, style)
        })
        .collect();
    let mut rows = Vec::new();
    for sketch in snapshot.sketches.sketches() {
        for instance in sketch.block_instances() {
            let style = gui_style(
                snapshot
                    .sketches
                    .effective_block_instance_style(sketch.id(), instance.id()),
            );
            rows.push(GuiBrowserBlockInstance {
                sketch: sketch.id(),
                id: instance.id(),
                definition: instance.definition().into(),
                ordinal: instance.ordinal().ok_or_else(|| {
                    format!(
                        "block instance {:?}: expected an assigned browser number",
                        instance.id()
                    )
                })?,
                style,
            });
        }
    }
    browser.block_instances = rows;
    Ok(())
}
