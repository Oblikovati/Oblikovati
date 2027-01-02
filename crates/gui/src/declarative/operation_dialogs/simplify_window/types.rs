// SPDX-License-Identifier: GPL-2.0-only
//! What the Simplify window of an assembly shows, and what the user asks for there.

/// The sets of inputs in the list at the top of the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSimplifyPreset {
    NoPreset,
    Least,
    #[default]
    Moderate,
    Most,
    NoSimplification,
}

impl GuiSimplifyPreset {
    pub const ALL: [Self; 5] = [
        Self::NoPreset,
        Self::Least,
        Self::Moderate,
        Self::Most,
        Self::NoSimplification,
    ];

    /// The row of the list.
    ///
    /// # Example
    /// `assert_eq!(oblikovati_gui::GuiSimplifyPreset::NoPreset.label(), "No Preset");`
    pub const fn label(self) -> &'static str {
        match self {
            Self::NoPreset => "No Preset",
            Self::Least => "Remove the least detail (small parts and features)",
            Self::Moderate => "Remove moderate detail (medium sized parts and all listed features)",
            Self::Most => "Remove the most detail (replace all parts with envelopes)",
            Self::NoSimplification => "No Simplification",
        }
    }
}

/// What one envelope goes around.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiEnvelopeScope {
    #[default]
    None,
    /// One envelope around the assembly.
    All,
    /// One envelope around each component at the top of the assembly.
    Top,
    /// One envelope around each part.
    Parts,
}

impl GuiEnvelopeScope {
    pub const ALL: [Self; 4] = [Self::None, Self::All, Self::Top, Self::Parts];

    /// The name of the button.
    ///
    /// # Example
    /// `assert_eq!(oblikovati_gui::GuiEnvelopeScope::Top.label(), "Top");`
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::All => "All",
            Self::Top => "Top",
            Self::Parts => "Parts",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiEnvelopeShape {
    #[default]
    OrthogonalBox,
    OrientedBox,
    OrientedCylinder,
}

impl GuiEnvelopeShape {
    pub const ALL: [Self; 3] = [
        Self::OrthogonalBox,
        Self::OrientedBox,
        Self::OrientedCylinder,
    ];

    /// The row of the Type list.
    ///
    /// # Example
    /// `assert!(oblikovati_gui::GuiEnvelopeShape::OrientedCylinder.label().ends_with("Cylinder"));`
    pub const fn label(self) -> &'static str {
        match self {
            Self::OrthogonalBox => "Orthogonal Bounding Box",
            Self::OrientedBox => "Oriented Minimum Bounding Box",
            Self::OrientedCylinder => "Oriented Minimum Bounding Cylinder",
        }
    }
}

/// How many features of one kind the simplified part loses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDetailRule {
    None,
    #[default]
    All,
    /// The features up to a size.
    Range,
}

/// The rule for one kind of feature. The size stays when the user selects a different rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDetailFilter {
    pub rule: GuiDetailRule,
    pub max: String,
}

/// The kinds of features, in the sequence of the window, with the size field of each one.
pub const SIMPLIFY_DETAILS: [(&str, &str); 6] = [
    ("Hole", "Max. Diameter"),
    ("Fillet", "Max. Radius"),
    ("Chamfer", "Max. Distance"),
    ("Pocket", "Max. Depth"),
    ("Emboss", "Max. Height"),
    // A cut through all has no size, thus Tunnel has no range.
    ("Tunnel", ""),
];

/// The sizes of the preset for the least detail.
const RANGES: [&str; 6] = ["50 mm", "25 mm", "25 mm", "50 mm", "12 mm", ""];

/// The inputs that the user changes in the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSimplifyDraft {
    pub preset: GuiSimplifyPreset,
    /// Which sections are open, in the sequence of the window.
    pub sections: [bool; 6],
    pub envelope: GuiEnvelopeScope,
    pub shape: GuiEnvelopeShape,
    pub by_size: bool,
    pub max_diagonal: String,
    /// The next click in the view excludes a part.
    pub picks_parts: bool,
    pub details: [GuiDetailFilter; 6],
    pub name: String,
    pub location: String,
    pub fill_voids: bool,
    pub remove_internal: bool,
    pub color_override: bool,
}

impl GuiSimplifyDraft {
    /// The inputs of a new window: the preset for moderate detail, and only Output is open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiSimplifyDraft;
    /// let draft = GuiSimplifyDraft::new("Frame_Simplified", "/work");
    /// assert!(draft.sections[4] && !draft.by_size);
    /// ```
    pub fn new(name: &str, location: &str) -> Self {
        let mut draft = Self {
            preset: GuiSimplifyPreset::Moderate,
            sections: [false, false, false, false, true, false],
            envelope: GuiEnvelopeScope::None,
            shape: GuiEnvelopeShape::OrthogonalBox,
            by_size: false,
            max_diagonal: String::new(),
            picks_parts: false,
            details: default_detail_filters(),
            name: name.into(),
            location: location.into(),
            fill_voids: true,
            remove_internal: true,
            color_override: true,
        };
        draft.apply(GuiSimplifyPreset::Moderate);
        draft
    }

    /// Set the inputs of a preset; the output and the open sections stay.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiSimplifyDraft, GuiSimplifyPreset};
    /// let mut draft = GuiSimplifyDraft::new("Frame_Simplified", "/work");
    /// draft.apply(GuiSimplifyPreset::Least);
    /// assert_eq!(draft.max_diagonal, "200 mm");
    /// ```
    pub fn apply(&mut self, preset: GuiSimplifyPreset) {
        let (size, rule, envelope) = preset_defaults(preset);
        self.preset = preset;
        self.by_size = size.is_some();
        self.max_diagonal = size.unwrap_or("100 mm").into();
        self.envelope = envelope;
        self.shape = GuiEnvelopeShape::OrthogonalBox;
        self.set_rules(rule);
        for (filter, max) in self.details.iter_mut().zip(RANGES) {
            filter.max = max.into();
        }
    }

    /// Give each kind of feature one rule. A kind without a size has no range, thus it gets All.
    pub(crate) fn set_rules(&mut self, rule: GuiDetailRule) {
        for (filter, (_, size)) in self.details.iter_mut().zip(SIMPLIFY_DETAILS) {
            filter.rule = match (rule, size) {
                (GuiDetailRule::Range, "") => GuiDetailRule::All,
                _ => rule,
            };
        }
    }

    /// The preset with envelopes for all parts has no features to remove.
    pub(crate) fn removes_features(&self) -> bool {
        self.preset != GuiSimplifyPreset::Most
    }
}

fn default_detail_filters() -> [GuiDetailFilter; 6] {
    RANGES.map(|max| GuiDetailFilter {
        rule: GuiDetailRule::All,
        max: max.into(),
    })
}

const fn preset_defaults(
    preset: GuiSimplifyPreset,
) -> (Option<&'static str>, GuiDetailRule, GuiEnvelopeScope) {
    match preset {
        GuiSimplifyPreset::NoPreset | GuiSimplifyPreset::Moderate => {
            (None, GuiDetailRule::All, GuiEnvelopeScope::None)
        }
        GuiSimplifyPreset::Least => (Some("200 mm"), GuiDetailRule::Range, GuiEnvelopeScope::None),
        GuiSimplifyPreset::Most => (Some("400 mm"), GuiDetailRule::All, GuiEnvelopeScope::Parts),
        GuiSimplifyPreset::NoSimplification => (None, GuiDetailRule::None, GuiEnvelopeScope::None),
    }
}

/// The window; the host owns all of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSimplifyWindow {
    pub draft: GuiSimplifyDraft,
    /// The model state, the view, and the position of the assembly that the command reads.
    pub input: [String; 3],
    pub excluded: usize,
    pub total: usize,
    /// The names and the sizes of the one envelope around the assembly.
    pub envelope_sizes: Vec<(&'static str, String)>,
    pub refusal: String,
    pub can_accept: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSimplifyAction {
    Change(Box<GuiSimplifyDraft>),
    Accept,
    Close,
    /// OK in the message that the assembly has no file.
    CloseMessage,
}
