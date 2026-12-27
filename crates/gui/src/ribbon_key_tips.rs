// SPDX-License-Identifier: GPL-2.0-only
//! Keyboard navigation state shared by the ribbon and its controls.
use crate::{GuiInputEvent, GuiKey, ribbon::RibbonTab};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Level {
    #[default]
    Off,
    Tabs,
    Commands,
}
#[derive(Default)]
pub(crate) struct RibbonKeyTips {
    level: Level,
    prefix: String,
    pub consumed: bool,
    expected_text: Option<char>,
    command_tab: Option<RibbonTab>,
    tools_face_mode: bool,
    defer_pointer: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyTipAction {
    SelectTab(RibbonTab),
    CycleDisplay,
    OpenDisplayMenu,
    OpenFileMenu,
    QuickAccess(usize),
    StartSketch,
    Extrude,
    Hole,
    MoveBody,
    ApplicationOptions,
    DocumentSettings,
    OpenGroup(crate::ribbon_panels::RibbonPanel),
    OpenAdditional(crate::ribbon_panels::RibbonPanel),
}
impl RibbonKeyTips {
    pub(crate) fn defer_pointer_once(&mut self) {
        self.defer_pointer = true;
    }
    pub(crate) fn set_tools_face_mode(&mut self, enabled: bool) {
        self.tools_face_mode = enabled;
    }
    pub(crate) fn tools_face_tip(&self, tip: &str) -> bool {
        self.tools_face_mode && self.tabs() && self.matching(tip)
    }
    pub(crate) fn active(&self) -> bool {
        self.level != Level::Off
    }
    pub(crate) fn tabs(&self) -> bool {
        self.level == Level::Tabs
    }
    pub(crate) fn commands(&self) -> bool {
        self.level == Level::Commands
    }
    pub(crate) fn model_commands(&self) -> bool {
        self.commands() && self.command_tab == Some(RibbonTab::Model)
    }
    pub(crate) fn sketch_commands(&self) -> bool {
        self.commands() && self.command_tab == Some(RibbonTab::Sketch)
    }
    pub(crate) fn create_group_tip(
        &self,
        mode: crate::application::ribbon_display::RibbonDisplay,
    ) -> bool {
        (self.model_commands() && self.matching("C"))
            || (mode == crate::application::ribbon_display::RibbonDisplay::Full
                && self.sketch_commands()
                && self.matching("D"))
    }
    pub(crate) fn matching(&self, tip: &str) -> bool {
        self.active() && tip.starts_with(&self.prefix)
    }
    pub(crate) fn dismiss(&mut self) {
        self.level = Level::Off;
        self.prefix.clear();
        self.command_tab = None;
        self.expected_text = None;
    }
    pub(crate) fn process(
        &mut self,
        events: &[GuiInputEvent],
        tabs: &[RibbonTab],
        text_focused: bool,
        grouped: bool,
    ) -> Option<KeyTipAction> {
        self.consumed = false;
        let mut action = None;
        for event in events {
            if let Some(selected) = self.process_event(event, tabs, text_focused, grouped) {
                action = Some(selected);
            }
        }
        action
    }
    fn process_event(
        &mut self,
        event: &GuiInputEvent,
        tabs: &[RibbonTab],
        text_focused: bool,
        grouped: bool,
    ) -> Option<KeyTipAction> {
        let key = self.input_key(event, text_focused)?;
        self.expected_text = None;
        let selected = self.key(key, tabs, grouped);
        if self.consumed {
            self.expected_text = key_character(key);
        }
        selected
    }
    fn input_key(&mut self, event: &GuiInputEvent, text_focused: bool) -> Option<GuiKey> {
        match event {
            GuiInputEvent::Focus(false) => {
                self.dismiss();
                None
            }
            GuiInputEvent::PointerButton { pressed: true, .. } => {
                if !std::mem::take(&mut self.defer_pointer) {
                    self.dismiss();
                }
                None
            }
            GuiInputEvent::Text(text) => {
                self.consume_expected_text(text);
                None
            }
            GuiInputEvent::Key { key, pressed: true } if !text_focused => Some(*key),
            _ => None,
        }
    }
    fn consume_expected_text(&mut self, text: &str) {
        let expected = self.expected_text.take();
        if expected.is_some_and(|ch| text.eq_ignore_ascii_case(&ch.to_string())) {
            self.consumed = true;
        }
    }
    fn key(&mut self, key: GuiKey, tabs: &[RibbonTab], grouped: bool) -> Option<KeyTipAction> {
        if matches!(key, GuiKey::LeftAlt | GuiKey::RightAlt) {
            return self.toggle_alt();
        }
        if !self.active() {
            return None;
        }
        if key == GuiKey::Escape {
            return self.handle_escape();
        }
        let character = key_character(key)?;
        self.consumed = true;
        if self.tabs() {
            return self.tab_key(character, tabs);
        }
        self.command_key(character, grouped)
    }
    fn toggle_alt(&mut self) -> Option<KeyTipAction> {
        self.consumed = true;
        if self.active() {
            self.dismiss();
        } else {
            self.level = Level::Tabs;
        }
        None
    }
    fn handle_escape(&mut self) -> Option<KeyTipAction> {
        self.consumed = true;
        if self.commands() && !self.prefix.is_empty() {
            self.level = Level::Tabs;
            self.prefix.clear();
        } else if self.tabs() && !self.tools_face_mode {
            self.dismiss();
        }
        None
    }
    fn tab_key(&mut self, character: char, tabs: &[RibbonTab]) -> Option<KeyTipAction> {
        if self.tools_face_mode && (self.prefix == "O" || character == 'O') {
            return self.tools_option_key(character);
        }
        if self.prefix == "X" {
            return self.display_prefix_key(character);
        }
        if character == 'F' && self.prefix.is_empty() {
            self.dismiss();
            return Some(KeyTipAction::OpenFileMenu);
        }
        if character == 'X' {
            self.prefix.push(character);
            return None;
        }
        self.select_quick_or_tab(character, tabs)
    }
    fn display_prefix_key(&mut self, character: char) -> Option<KeyTipAction> {
        let action = match character {
            '2' => Some(KeyTipAction::CycleDisplay),
            '3' => Some(KeyTipAction::OpenDisplayMenu),
            _ => None,
        };
        if action.is_some() {
            self.dismiss();
        }
        action
    }
    fn select_quick_or_tab(&mut self, character: char, tabs: &[RibbonTab]) -> Option<KeyTipAction> {
        if let Some(number) = character.to_digit(10).filter(|n| *n > 0) {
            self.dismiss();
            return Some(KeyTipAction::QuickAccess(number as usize - 1));
        }
        let tab = tabs
            .iter()
            .copied()
            .find(|tab| tab_tip(*tab) == character)?;
        self.level = Level::Commands;
        self.command_tab = Some(tab);
        self.prefix.clear();
        Some(KeyTipAction::SelectTab(tab))
    }
    fn tools_option_key(&mut self, character: char) -> Option<KeyTipAction> {
        if self.prefix.is_empty() && character == 'O' {
            self.prefix.push(character);
            return None;
        }
        let action = match character {
            'A' => Some(KeyTipAction::ApplicationOptions),
            'D' => Some(KeyTipAction::DocumentSettings),
            _ => None,
        };
        if action.is_some() {
            self.dismiss();
        }
        action
    }
    fn command_key(&mut self, character: char, grouped: bool) -> Option<KeyTipAction> {
        use crate::ribbon_panels::RibbonPanel;
        if !grouped && self.sketch_commands() && character == 'D' && self.prefix.is_empty() {
            return Some(KeyTipAction::OpenAdditional(RibbonPanel::Create));
        }
        if self.command_tab != Some(RibbonTab::Model) {
            return None;
        }
        if self.prefix.is_empty()
            && let Some(action) = model_panel_action(character, grouped)
        {
            return Some(action);
        }
        self.model_command_tip(character)
    }
    fn model_command_tip(&mut self, character: char) -> Option<KeyTipAction> {
        let candidate = format!("{}{character}", self.prefix);
        let action = match candidate.as_str() {
            "SK" => Some(KeyTipAction::StartSketch),
            "EX" => Some(KeyTipAction::Extrude),
            "HO" => Some(KeyTipAction::Hole),
            "OD" => Some(KeyTipAction::MoveBody),
            _ => None,
        };
        if action.is_some() {
            self.dismiss();
            return action;
        }
        if ["HO", "SK", "EX", "OD"]
            .iter()
            .any(|t| t.starts_with(&candidate))
        {
            self.prefix = candidate;
        }
        None
    }
}
fn model_panel_action(character: char, grouped: bool) -> Option<KeyTipAction> {
    use crate::ribbon_panels::RibbonPanel;
    if grouped {
        return match character {
            'Y' => Some(KeyTipAction::OpenGroup(RibbonPanel::PartModify)),
            'K' => Some(KeyTipAction::OpenGroup(RibbonPanel::Sketch)),
            'C' => Some(KeyTipAction::OpenGroup(RibbonPanel::PartCreate)),
            _ => None,
        };
    }
    (character == 'Y').then_some(KeyTipAction::OpenAdditional(RibbonPanel::PartModify))
}
pub(crate) fn tab_tip(tab: RibbonTab) -> char {
    match tab {
        RibbonTab::GetStarted => 'H',
        RibbonTab::Model => 'M',
        RibbonTab::SheetMetal => 'L',
        RibbonTab::Assemble | RibbonTab::Annotate => 'A',
        RibbonTab::PlaceViews | RibbonTab::Presentation => 'P',
        RibbonTab::Sketch => 'S',
        RibbonTab::Sketch3D => '3',
        RibbonTab::Inspect => 'N',
        RibbonTab::Freeform => 'F',
        RibbonTab::AdvancedSurfaces => 'U',
        RibbonTab::Repair => 'R',
        RibbonTab::Analysis => 'E',
        RibbonTab::Tools => 'T',
        RibbonTab::Manage => 'G',
        RibbonTab::View => 'V',
    }
}
const KEY_LETTERS: [(GuiKey, char); 36] = [
    (GuiKey::A, 'A'),
    (GuiKey::B, 'B'),
    (GuiKey::C, 'C'),
    (GuiKey::D, 'D'),
    (GuiKey::E, 'E'),
    (GuiKey::F, 'F'),
    (GuiKey::G, 'G'),
    (GuiKey::H, 'H'),
    (GuiKey::I, 'I'),
    (GuiKey::J, 'J'),
    (GuiKey::K, 'K'),
    (GuiKey::L, 'L'),
    (GuiKey::M, 'M'),
    (GuiKey::N, 'N'),
    (GuiKey::O, 'O'),
    (GuiKey::P, 'P'),
    (GuiKey::Q, 'Q'),
    (GuiKey::R, 'R'),
    (GuiKey::S, 'S'),
    (GuiKey::T, 'T'),
    (GuiKey::U, 'U'),
    (GuiKey::V, 'V'),
    (GuiKey::W, 'W'),
    (GuiKey::X, 'X'),
    (GuiKey::Y, 'Y'),
    (GuiKey::Z, 'Z'),
    (GuiKey::Alpha0, '0'),
    (GuiKey::Alpha1, '1'),
    (GuiKey::Alpha2, '2'),
    (GuiKey::Alpha3, '3'),
    (GuiKey::Alpha4, '4'),
    (GuiKey::Alpha5, '5'),
    (GuiKey::Alpha6, '6'),
    (GuiKey::Alpha7, '7'),
    (GuiKey::Alpha8, '8'),
    (GuiKey::Alpha9, '9'),
];
fn key_character(key: GuiKey) -> Option<char> {
    KEY_LETTERS
        .iter()
        .find_map(|(known, value)| (*known == key).then_some(*value))
}
/// Draw a key tip beside the last control; example: after an ImGui tab item.
pub(crate) fn badge(ui: &imgui::Ui, label: &str) {
    let [left, top] = ui.item_rect_min();
    let size = ui.calc_text_size(label);
    let from = [left + 2., top + 3.];
    let to = [from[0] + size[0] + 8., from[1] + size[1] + 4.];
    let draw = ui.get_foreground_draw_list();
    draw.add_rect(from, to, [0.98, 0.96, 0.83, 1.])
        .filled(true)
        .build();
    draw.add_rect(from, to, [0.2, 0.2, 0.2, 1.]).build();
    draw.add_text([from[0] + 4., from[1] + 2.], [0.1, 0.1, 0.1, 1.], label);
    // The tip is only a drawing, thus a screen reader needs its text (#4404).
    let role = crate::GuiAccessibleRole::StaticText;
    let bounds = [from[0], from[1], to[0], to[1]];
    crate::accessibility::record_widget(role, &format!("Key tip {label}"), bounds, true, false);
}

#[cfg(test)]
#[path = "ribbon_key_tips/tests.rs"]
mod tests;
