// SPDX-License-Identifier: GPL-2.0-only
//! Sketch blocks in the window (#4430): the geometry that Create Block selects, the rows of the
//! browser, and the edit of a definition with the sketch tools.

use super::{
    DesktopRuntime,
    edited_sketch::EditedSketch,
    sketch_patterns::{CIRCULAR_PATTERN, RECTANGULAR_PATTERN},
};
use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE};
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};
use oblikovati_gui::{
    GuiBrowserBlockInstance, GuiBrowserChoice, GuiModelBrowser, GuiSketchLineStyle,
};
use oblikovati_workspace::DocumentFiles;

const CREATE_BLOCK: &str = "Sketch.CreateBlock";

/// The geometry of one placed block that the sketch tools change now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OpenBlock {
    owner: EditedSketch,
    instance: u64,
    /// The entities with a larger identity are of the block.
    mark: u64,
}

#[derive(Default)]
pub(super) struct SketchBlockSession {
    /// The geometry of Create Block that is the selection now.
    picked: Vec<u64>,
    open: Option<OpenBlock>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The user sees the geometry of Create Block and of the patterns in the color of the
    /// selection.
    pub(super) fn show_block_geometry(&mut self) {
        let tool = self.active_sketch_tool();
        let shows = matches!(
            tool.as_deref(),
            Some(CREATE_BLOCK | CIRCULAR_PATTERN | RECTANGULAR_PATTERN)
        );
        let picks = shows.then(|| self.sketch_picks("entities"));
        let entity = |pick: String| pick.split('@').next()?.parse().ok();
        let picks = picks.unwrap_or_default().into_iter();
        let picked: Vec<u64> = picks.filter_map(entity).collect();
        if picked == self.frame.blocks.picked {
            return;
        }
        self.workspace.clear_selection();
        for entity in &picked {
            self.workspace.select_sketch_entity(*entity, true);
        }
        self.frame.blocks.picked = picked;
    }

    /// The sketch tools work in a block now.
    pub(super) fn edits_sketch_block(&self) -> bool {
        self.frame.blocks.open.is_some()
    }

    /// A row of a placed block. `None` for each other choice.
    pub(super) fn block_choice(&mut self, choice: &GuiBrowserChoice) -> Option<Result<(), String>> {
        match choice {
            GuiBrowserChoice::Block(block) => {
                self.workspace.choose_sketch_block(block.0);
                Some(Ok(()))
            }
            GuiBrowserChoice::EditBlock(block) => Some(self.open_sketch_block(block.0)),
            _ => None,
        }
    }

    fn open_sketch_block(&mut self, instance: u64) -> Result<(), String> {
        let owner = self.frame.edited_sketch;
        let owner = owner.ok_or("Edit Block: expected an open sketch; edit the sketch first")?;
        if self.edits_sketch_block() {
            return Err("Edit Block: expected no open block; finish the open block first".into());
        }
        drop(self.workspace.escape_command_line());
        let opened = self.workspace.open_sketch_block(instance);
        let mark = opened.map_err(|cause| cause.to_string())?;
        self.frame.blocks.open = Some(OpenBlock {
            owner,
            instance,
            mark,
        });
        self.sync_display_from_workspace()?;
        self.show_sketch_tool_panel();
        Ok(())
    }

    /// Put the changed geometry into the definition. False when no block is open.
    pub(super) fn finish_sketch_block(&mut self) -> bool {
        let Some(open) = self.frame.blocks.open.take() else {
            return false;
        };
        if self.frame.edited_sketch != Some(open.owner) {
            return false;
        }
        drop(self.workspace.escape_command_line());
        let finished = self
            .workspace
            .finish_sketch_block(open.instance, open.mark)
            .map_err(|cause| cause.to_string())
            .and_then(|()| self.sync_display_from_workspace());
        self.show_sketch_tool_panel();
        self.status_message = match finished {
            Ok(_) => "Finished block".into(),
            Err(cause) => cause,
        };
        true
    }

    /// The definitions with their styles, and the placed blocks of the active part.
    pub(super) fn read_block_rows(&self, browser: &mut GuiModelBrowser) {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let Some(part) = part else { return };
        let sketches = part.document().sketches();
        for sketch in sketches.sketches() {
            let owner = DocumentSketchId(sketch.id().0);
            let blocks = sketch.block_instances().iter();
            let blocks = blocks.map(|it| (it.id().0, it.definition(), it.ordinal(), it.color()));
            add_block_instances(browser, owner, blocks);
        }
        for definition in sketches.block_definitions() {
            let style = GuiSketchLineStyle {
                color: definition.color().map(|it| [it.r, it.g, it.b]),
                line_type: definition.line_type().map(str::to_owned),
                weight: definition.line_weight(),
                scale: definition.line_scale(),
            };
            add_block_definition(browser, definition.name(), style);
        }
    }

    /// The rows of the placed blocks that are the selection.
    pub(super) fn selected_block_rows(&self) -> Vec<SketchLocalEntityId> {
        let blocks = self.workspace.selected_sketch_blocks().into_iter();
        blocks.map(SketchLocalEntityId).collect()
    }

    /// A color also sets the scale of a definition whose properties varied, because its
    /// instances then have one line type scale.
    pub(super) fn set_block_definition_style(
        &mut self,
        document: u64,
        name: &str,
        style: &GuiSketchLineStyle,
    ) -> Result<(), String> {
        self.require_active(document)?;
        let browser = self.frame.projection.browser();
        let varied = browser.is_some_and(|it| it.mixed_block_definitions.contains(name));
        let scale = style.scale.or(varied.then_some(1.0));
        let line = (style.line_type.clone(), style.weight, scale);
        let color = style.color.map(override_color);
        let styled = self.workspace.style_block_definition(name, color, line);
        styled.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace().map(drop)
    }
}

fn override_color([red, green, blue]: [u8; 3]) -> Color {
    Color {
        r: red,
        g: green,
        b: blue,
        opacity: 1.0,
        source: OVERRIDE_COLOR_SOURCE,
    }
}

/// The properties vary when an instance has a color and the definition has none.
fn add_block_definition(browser: &mut GuiModelBrowser, name: &str, style: GuiSketchLineStyle) {
    let mut placed = browser.block_instances.iter();
    let has_color = placed.any(|it| it.definition == name && it.style.color.is_some());
    if style.color.is_none() && has_color {
        browser.mixed_block_definitions.insert(name.into());
    }
    browser.block_definition_styles.insert(name.into(), style);
    browser.block_definitions.push(name.into());
}

/// An instance without a number of its own has its place in the row of the definition.
fn add_block_instances<'a>(
    browser: &mut GuiModelBrowser,
    sketch: DocumentSketchId,
    blocks: impl Iterator<Item = (u64, &'a str, Option<u64>, Option<&'a Color>)>,
) {
    let mut counts = std::collections::BTreeMap::new();
    for (id, definition, ordinal, color) in blocks {
        let next = counts.entry(definition).or_insert(0);
        *next += 1;
        browser.block_instances.push(GuiBrowserBlockInstance {
            sketch,
            id: SketchLocalEntityId(id),
            definition: definition.into(),
            ordinal: ordinal.unwrap_or(*next),
            style: color_style(color),
        });
    }
}

fn color_style(color: Option<&Color>) -> GuiSketchLineStyle {
    GuiSketchLineStyle {
        color: color.map(|it| [it.r, it.g, it.b]),
        ..Default::default()
    }
}
