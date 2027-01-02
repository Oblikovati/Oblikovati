// SPDX-License-Identifier: GPL-2.0-only
//! Ordered standard commands for the quick-access toolbar.

/// Commands the customization menu lists, in its order.
pub(super) const STANDARD: [StandardCommand; 22] = [
    StandardCommand::New,
    StandardCommand::Open,
    StandardCommand::Save,
    StandardCommand::Undo,
    StandardCommand::Redo,
    StandardCommand::Home,
    StandardCommand::Projects,
    StandardCommand::Update,
    StandardCommand::Select,
    StandardCommand::RefineAppearance,
    StandardCommand::MaterialBrowser,
    StandardCommand::Materials,
    StandardCommand::AppearanceBrowser,
    StandardCommand::AppearanceOverride,
    StandardCommand::AdjustAppearance,
    StandardCommand::Parameters,
    StandardCommand::DesignDoctor,
    StandardCommand::Print,
    StandardCommand::Measure,
    StandardCommand::IProperties,
    StandardCommand::Return,
    StandardCommand::ClearAppearance,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum StandardCommand {
    New,
    Open,
    Save,
    Undo,
    Redo,
    Home,
    Projects,
    Update,
    Select,
    RefineAppearance,
    MaterialBrowser,
    Materials,
    AppearanceBrowser,
    AppearanceOverride,
    AdjustAppearance,
    Parameters,
    DesignDoctor,
    Print,
    Measure,
    IProperties,
    Return,
    ClearAppearance,
}
const STANDARD_LABELS: &[(StandardCommand, &str)] = &[
    (StandardCommand::New, "New"),
    (StandardCommand::Open, "Open"),
    (StandardCommand::Save, "Save"),
    (StandardCommand::Undo, "Undo"),
    (StandardCommand::Redo, "Redo"),
    (StandardCommand::Home, "Home"),
    (StandardCommand::Projects, "Projects"),
    (StandardCommand::Update, "Update"),
    (StandardCommand::Select, "Select"),
    (StandardCommand::RefineAppearance, "Refine Appearance"),
    (StandardCommand::MaterialBrowser, "Material Browser"),
    (StandardCommand::Materials, "Materials"),
    (StandardCommand::AppearanceBrowser, "Appearance Browser"),
    (StandardCommand::AppearanceOverride, "Appearance Override"),
    (StandardCommand::AdjustAppearance, "Adjust"),
    (StandardCommand::Parameters, "Parameters"),
    (StandardCommand::DesignDoctor, "Design Doctor"),
    (StandardCommand::Print, "Print"),
    (StandardCommand::Measure, "Measure"),
    (StandardCommand::IProperties, "iProperties"),
    (StandardCommand::Return, "Return"),
    (StandardCommand::ClearAppearance, "Clear"),
];

impl StandardCommand {
    pub(super) fn label(self) -> &'static str {
        STANDARD_LABELS
            .iter()
            .find_map(|&(cmd, label)| (cmd == self).then_some(label))
            .unwrap_or("")
    }
    pub(super) fn default_shown(self) -> bool {
        !matches!(
            self,
            Self::Print
                | Self::Measure
                | Self::IProperties
                | Self::Return
                | Self::ClearAppearance
                | Self::RefineAppearance
                | Self::AppearanceOverride
                | Self::AdjustAppearance
                | Self::DesignDoctor
        )
    }
    pub(super) fn implemented(self) -> bool {
        !matches!(
            self,
            Self::RefineAppearance
                | Self::AppearanceOverride
                | Self::AdjustAppearance
                | Self::DesignDoctor
        )
    }
}
