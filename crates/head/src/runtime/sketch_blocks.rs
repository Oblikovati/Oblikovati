// SPDX-License-Identifier: GPL-2.0-only
//! Sketch blocks in the window (#4430): the geometry that Create Block selects, the rows of the
//! browser, and the edit of a definition with the sketch tools.

use super::{
    DesktopRuntime,
    edited_sketch::EditedSketch,
    sketch_patterns::{CIRCULAR_PATTERN, RECTANGULAR_PATTERN},
};
use oblikovati_api::{
    types::{Color, OVERRIDE_COLOR_SOURCE},
    wire::{ExplodeSketchBlockArgs, METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE},
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};
use oblikovati_gui::{
    GuiBlockTarget, GuiBrowserBlockInstance, GuiBrowserChoice, GuiModelBrowser, GuiSketchLineStyle,
};
use oblikovati_workspace::{DocumentFiles, WorkspaceError};

const CREATE_BLOCK: &str = "Sketch.CreateBlock";
const PLACE_BLOCK: &str = "Sketch.PlaceBlock";
/// The field of Place Block with the name of the definition.
const BLOCK_NAME: &str = "text";

/// The geometry of one placed block that the sketch tools change now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OpenBlock {
    owner: EditedSketch,
    instance: u64,
    /// The entities with a larger identity are of the block.
    mark: u64,
    /// The user opened the definition from its own row, and not a block of the sketch. The end
    /// of the edit then goes back to the model (insert-block-05).
    closes_sketch: bool,
}

#[derive(Default)]
pub(super) struct SketchBlockSession {
    /// The geometry of Create Block that is the selection now.
    picked: Vec<u64>,
    open: Option<OpenBlock>,
    /// The row of a definition started Place Block, thus the command does not ask for a name.
    pub(super) placing: bool,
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
            GuiBrowserChoice::EditBlock(block) => Some(self.open_sketch_block(block.0, false)),
            GuiBrowserChoice::EditBlockDefinition(name) => Some(self.open_block_definition(name)),
            GuiBrowserChoice::PlaceBlock(name) => Some(self.place_named_block(name)),
            GuiBrowserChoice::ExplodeBlock(block) => Some(self.explode_sketch_block(block.0)),
            _ => None,
        }
    }

    /// Place Block has nothing to ask when the user started it from the row of a definition.
    pub(super) fn places_known_block(&self) -> bool {
        self.frame.blocks.placing && self.active_sketch_tool().as_deref() == Some(PLACE_BLOCK)
    }

    fn sketch_index_of_blocks(&self) -> Result<i64, String> {
        let open = self.active_sketch_index();
        open.ok_or_else(|| "Block: expected an open sketch; edit the sketch first".to_owned())
    }

    fn place_named_block(&mut self, name: &str) -> Result<(), String> {
        self.sketch_index_of_blocks()?;
        drop(self.workspace.escape_command_line());
        let name = PanelValue::Text(name.to_owned());
        self.start_tool_with(PLACE_BLOCK, vec![(BLOCK_NAME.into(), name)])?;
        self.frame.blocks.placing = true;
        self.show_sketch_tool_panel();
        Ok(())
    }

    fn explode_sketch_block(&mut self, instance_id: u64) -> Result<(), String> {
        let request = ExplodeSketchBlockArgs {
            sketch_index: self.sketch_index_of_blocks()?,
            instance_id,
        };
        drop(self.workspace.escape_command_line());
        self.workspace.clear_selection();
        self.run_wire_change(METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE, &request)?;
        self.show_sketch_tool_panel();
        self.status_message = "Exploded block".into();
        Ok(())
    }

    /// The first block of the open sketch with this definition gives the place for its curves.
    fn open_block_definition(&mut self, name: &str) -> Result<(), String> {
        let sketch = self.active_sketch();
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches());
        let placed = sketches.zip(sketch).and_then(|(all, id)| all.get(id).ok());
        let mut blocks = placed.iter().flat_map(|it| it.block_instances());
        let instance = blocks.find(|it| it.definition() == name);
        let instance = instance.map(|it| it.id().0).ok_or_else(|| {
            format!("Edit Block {name:?}: expected a placed block of it in the open sketch")
        })?;
        self.open_sketch_block(instance, true)
    }

    fn open_sketch_block(&mut self, instance: u64, closes_sketch: bool) -> Result<(), String> {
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
            closes_sketch,
        });
        self.sync_display_from_workspace()?;
        self.show_sketch_tool_panel();
        Ok(())
    }

    /// Put the changed geometry into the definition. False when no block is open, and when the
    /// sketch must close too.
    pub(super) fn finish_block_and_keep_sketch(&mut self) -> bool {
        let closes = self.frame.blocks.open.is_some_and(|it| it.closes_sketch);
        match self.finish_sketch_block() {
            Some(Ok(())) => !closes,
            // The user sees the cause, and the sketch stays open.
            Some(Err(())) => true,
            None => false,
        }
    }

    /// Put the changed geometry into the definition. `None` when no block is open; the status has
    /// the cause of an error.
    pub(super) fn finish_sketch_block(&mut self) -> Option<Result<(), ()>> {
        let open = self.frame.blocks.open.take()?;
        if self.frame.edited_sketch != Some(open.owner) {
            return None;
        }
        drop(self.workspace.escape_command_line());
        let finished = self
            .workspace
            .finish_sketch_block(open.instance, open.mark)
            .map_err(|cause| cause.to_string())
            .and_then(|()| self.sync_display_from_workspace());
        self.show_sketch_tool_panel();
        let done = finished.as_ref().map(drop).map_err(drop);
        self.status_message = finished.map_or_else(|cause| cause, |_| "Finished block".into());
        Some(done)
    }

    /// The definitions with their styles, and the placed blocks of the active part.
    pub(super) fn read_block_rows(&self, browser: &mut GuiModelBrowser) {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let Some(part) = part else { return };
        let sketches = part.document().sketches();
        for sketch in sketches.sketches() {
            let owner = DocumentSketchId(sketch.id().0);
            let blocks = sketch.block_instances().iter();
            let blocks = blocks.map(|it| {
                let line = sketches.shown_instance_line(it);
                let style = block_style(it.color(), line, it.line_scale());
                (it.id().0, it.definition(), it.ordinal(), style)
            });
            add_block_instances(browser, owner, blocks);
        }
        for definition in sketches.block_definitions() {
            let line = definition.shown_line();
            let style = block_style(definition.color(), line, definition.line_scale());
            add_block_definition(browser, definition.name(), style);
        }
    }

    /// The rows of the placed blocks that are the selection.
    pub(super) fn selected_block_rows(&self) -> Vec<SketchLocalEntityId> {
        let blocks = self.workspace.selected_sketch_blocks().into_iter();
        blocks.map(SketchLocalEntityId).collect()
    }

    /// The properties of a definition, or of one placed block of the open sketch.
    pub(super) fn set_block_style(
        &mut self,
        document: u64,
        block: &GuiBlockTarget,
        style: &GuiSketchLineStyle,
    ) -> Result<(), String> {
        self.require_active(document)?;
        let styled = self.style_block(block, style);
        styled.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace().map(drop)
    }

    fn style_block(
        &mut self,
        block: &GuiBlockTarget,
        style: &GuiSketchLineStyle,
    ) -> Result<(), WorkspaceError> {
        let color = style.color.map(override_color);
        let scale = match block {
            GuiBlockTarget::Definition(name) => self.definition_scale(name, style),
            GuiBlockTarget::Instance(_) => style.scale,
        };
        let line = (style.line_type.clone(), style.weight, scale);
        match block {
            GuiBlockTarget::Definition(name) => {
                self.workspace.style_block_definition(name, color, line)
            }
            GuiBlockTarget::Instance(id) => self.workspace.style_block_instance(id.0, color, line),
        }
    }

    /// A color also sets the scale of a definition whose properties varied, because its
    /// instances then have one line type scale.
    fn definition_scale(&self, name: &str, style: &GuiSketchLineStyle) -> Option<f32> {
        let browser = self.frame.projection.browser();
        let varied = browser.is_some_and(|it| it.mixed_block_definitions.contains(name));
        style.scale.or(varied.then_some(1.0))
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
    blocks: impl Iterator<Item = (u64, &'a str, Option<u64>, GuiSketchLineStyle)>,
) {
    let mut counts = std::collections::BTreeMap::new();
    for (id, definition, ordinal, style) in blocks {
        let next = counts.entry(definition).or_insert(0);
        *next += 1;
        browser.block_instances.push(GuiBrowserBlockInstance {
            sketch,
            id: SketchLocalEntityId(id),
            definition: definition.into(),
            ordinal: ordinal.unwrap_or(*next),
            style,
        });
    }
}

fn block_style(
    color: Option<&Color>,
    (line_type, weight): (Option<String>, Option<f32>),
    scale: Option<f32>,
) -> GuiSketchLineStyle {
    GuiSketchLineStyle {
        color: color.map(|it| [it.r, it.g, it.b]),
        line_type,
        weight,
        scale,
    }
}
