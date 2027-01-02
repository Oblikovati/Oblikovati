// SPDX-License-Identifier: GPL-2.0-only
//! Declarative application shell & chrome panel catalog and interaction hooks wired from
//! `DesktopRuntime` (#4307).

/// Application shell and chrome panel kinds wired to `DesktopRuntime` and AccessKit.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ShellPanelKind {
    HomeNewDocument,
    Projects,
    DocumentSettings,
    ApplicationOptions,
    RibbonCustomization,
    KeyboardMarkingMenu,
    ThemeColorScheme,
    MaterialAppearanceBrowser,
    ModelStateTable,
    CommandSearch,
    WindowLayoutDocking,
    SketchOptions,
    AttachPointCloud,
    ImportBodies,
    ConstraintSettings,
}

const SHELL_PANEL_META: &[(ShellPanelKind, &str, &str, &str)] = &[
    (
        ShellPanelKind::HomeNewDocument,
        "Shell.HomeNewDocument",
        "Home / New Document",
        "Select a template or recent document to open",
    ),
    (
        ShellPanelKind::Projects,
        "Shell.Projects",
        "Projects",
        "Manage active project search paths and libraries",
    ),
    (
        ShellPanelKind::DocumentSettings,
        "Shell.DocumentSettings",
        "Document Settings",
        "Configure document units, precision, and display settings",
    ),
    (
        ShellPanelKind::ApplicationOptions,
        "Shell.ApplicationOptions",
        "Application Options",
        "Configure general, display, sketch, part, and save options",
    ),
    (
        ShellPanelKind::RibbonCustomization,
        "Shell.RibbonCustomization",
        "Customize Ribbon",
        "Add, remove, or reorder ribbon tabs and panels",
    ),
    (
        ShellPanelKind::KeyboardMarkingMenu,
        "Shell.KeyboardMarkingMenu",
        "Customize Keyboard & Marking Menu",
        "Rebind shortcuts, aliases, and radial marking menu sectors",
    ),
    (
        ShellPanelKind::ThemeColorScheme,
        "Shell.ThemeColorScheme",
        "Theme & Color Scheme",
        "Select UI theme and viewport background color scheme",
    ),
    (
        ShellPanelKind::MaterialAppearanceBrowser,
        "Shell.MaterialAppearanceBrowser",
        "Material & Appearance Browser",
        "Browse and assign physical materials and visual appearances",
    ),
    (
        ShellPanelKind::ModelStateTable,
        "Shell.ModelStateTable",
        "Model State Table",
        "Inspect and edit model states and suppressed feature overrides",
    ),
    (
        ShellPanelKind::CommandSearch,
        "Shell.CommandSearch",
        "Command Search",
        "Type a command name, alias, or keyword to execute",
    ),
    (
        ShellPanelKind::WindowLayoutDocking,
        "Shell.WindowLayoutDocking",
        "Window Layout & Docking",
        "Arrange dockable panels, viewport splits, and window tabs",
    ),
    (
        ShellPanelKind::SketchOptions,
        "Shell.SketchOptions",
        "Sketch Options",
        "Configure the grid, the snap, and the constraints of sketches",
    ),
    (
        ShellPanelKind::AttachPointCloud,
        "Shell.AttachPointCloud",
        "Attach Point Cloud",
        "Type the path of a scan file: LAS, PLY, or text with x y z",
    ),
    (
        ShellPanelKind::ImportBodies,
        "Shell.Import",
        "Import",
        "Type the path of a STEP or STL file; its bodies go into the active part",
    ),
    (
        ShellPanelKind::ConstraintSettings,
        "Shell.ConstraintSettings",
        "Constraint Settings",
        "Configure new dimensions, constraint inference, and Relax Mode",
    ),
];

const _: () = assert!(SHELL_PANEL_META.len() == ShellPanelKind::ALL.len());

impl ShellPanelKind {
    /// Complete ordered list of every declarative application shell & chrome panel kind.
    pub const ALL: &'static [Self] = &[
        Self::HomeNewDocument,
        Self::Projects,
        Self::DocumentSettings,
        Self::ApplicationOptions,
        Self::RibbonCustomization,
        Self::KeyboardMarkingMenu,
        Self::ThemeColorScheme,
        Self::MaterialAppearanceBrowser,
        Self::ModelStateTable,
        Self::CommandSearch,
        Self::WindowLayoutDocking,
        Self::SketchOptions,
        Self::AttachPointCloud,
        Self::ImportBodies,
        Self::ConstraintSettings,
    ];

    /// The action of a button that opens this panel; the runtime starts it as a command.
    pub(crate) fn open_action(self) -> crate::GuiShellAction {
        crate::GuiShellAction::RunCommand(self.command_id().into())
    }

    /// The request when a check row changes the state of this panel.
    pub(crate) fn toggled(self, was_open: bool, is_open: bool) -> Option<crate::GuiShellAction> {
        let close = || crate::GuiShellAction::RunCommand("Tool.Cancel".into());
        let ask = if is_open { self.open_action() } else { close() };
        (was_open != is_open).then_some(ask)
    }

    /// Canonical command ID for this application shell panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellPanelKind;
    /// assert_eq!(
    ///     ShellPanelKind::ApplicationOptions.command_id(),
    ///     "Shell.ApplicationOptions"
    /// );
    /// ```
    pub const fn command_id(self) -> &'static str {
        SHELL_PANEL_META[self as usize].1
    }

    /// Resolve a canonical command ID back into its [`ShellPanelKind`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellPanelKind;
    /// assert_eq!(
    ///     ShellPanelKind::from_command_id("Shell.Projects"),
    ///     Some(ShellPanelKind::Projects)
    /// );
    /// ```
    pub fn from_command_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.command_id() == id)
    }

    /// Human-readable panel title displayed in the shell chrome and AccessKit tree.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellPanelKind;
    /// assert_eq!(ShellPanelKind::Projects.title(), "Projects");
    /// ```
    pub const fn title(self) -> &'static str {
        SHELL_PANEL_META[self as usize].2
    }

    /// Status-bar and AccessKit prompt shown while this shell panel is open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellPanelKind;
    /// assert!(!ShellPanelKind::CommandSearch.status_prompt().is_empty());
    /// ```
    pub const fn status_prompt(self) -> &'static str {
        SHELL_PANEL_META[self as usize].3
    }

    /// Build a populated [`oblikovati_command_core::PropertyPanelSpec`] with controls for this panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellPanelKind;
    /// let spec = ShellPanelKind::ApplicationOptions.build_panel_spec();
    /// assert!(!spec.sections.is_empty());
    /// ```
    pub fn build_panel_spec(self) -> oblikovati_command_core::PropertyPanelSpec {
        super::shell_panel_specs::build_shell_panel_spec(self)
    }
}

/// Model Browser dock edge offered by the Window Layout & Docking panel.
///
/// The panel options and the apply path share this one table, so an edge the
/// host cannot dock to is never offered (PR #4375 review: "top" and
/// "floating" were offered and then silently applied as no dock at all).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShellDockEdge {
    Left,
    Right,
    Bottom,
}

impl ShellDockEdge {
    /// Every supported edge, in panel order.
    pub const ALL: &'static [Self] = &[Self::Left, Self::Right, Self::Bottom];

    /// Return the panel option label of this edge.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellDockEdge;
    /// assert_eq!(ShellDockEdge::Bottom.label(), "bottom");
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Bottom => "bottom",
        }
    }

    /// Parse a panel option label back into an edge.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellDockEdge;
    /// assert_eq!(ShellDockEdge::parse("right"), Ok(ShellDockEdge::Right));
    /// assert!(ShellDockEdge::parse("top").is_err());
    /// ```
    pub fn parse(label: &str) -> Result<Self, String> {
        Self::ALL
            .iter()
            .copied()
            .find(|edge| edge.label() == label)
            .ok_or_else(|| {
                format!("dock edge {label:?}: expected \"left\", \"right\", or \"bottom\"")
            })
    }
}

/// Typed interaction event produced by [`ShellPanelInteraction`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ShellPanelAction {
    Opened(ShellPanelKind),
    TabSelected { kind: ShellPanelKind, tab: String },
    Applied(ShellPanelKind),
    Cancelled(Option<ShellPanelKind>),
}

/// Stateful shell-panel interaction hook tracking active panel, tab, filter, and dirty state.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ShellPanelInteraction {
    active_panel: Option<ShellPanelKind>,
    active_tab: Option<String>,
    filter_query: String,
    dirty: bool,
}

impl ShellPanelInteraction {
    /// Open a declarative shell panel and reset transient tab, filter, and dirty state.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{ShellPanelAction, ShellPanelInteraction, ShellPanelKind};
    /// let mut shell = ShellPanelInteraction::default();
    /// assert_eq!(
    ///     shell.open(ShellPanelKind::DocumentSettings),
    ///     ShellPanelAction::Opened(ShellPanelKind::DocumentSettings)
    /// );
    /// ```
    pub fn open(&mut self, kind: ShellPanelKind) -> ShellPanelAction {
        self.active_panel = Some(kind);
        self.active_tab = None;
        self.filter_query.clear();
        self.dirty = false;
        ShellPanelAction::Opened(kind)
    }

    /// Select a named tab or section inside the currently active shell panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{ShellPanelAction, ShellPanelInteraction, ShellPanelKind};
    /// let mut shell = ShellPanelInteraction::default();
    /// shell.open(ShellPanelKind::ApplicationOptions);
    /// assert_eq!(
    ///     shell.select_tab("Display"),
    ///     Some(ShellPanelAction::TabSelected {
    ///         kind: ShellPanelKind::ApplicationOptions,
    ///         tab: "Display".into(),
    ///     })
    /// );
    /// ```
    pub fn select_tab(&mut self, tab: impl Into<String>) -> Option<ShellPanelAction> {
        let kind = self.active_panel?;
        let name = tab.into();
        self.active_tab = Some(name.clone());
        Some(ShellPanelAction::TabSelected { kind, tab: name })
    }

    /// Update the live filter query (for Command Search, Material/Appearance, or Keymap).
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellPanelInteraction;
    /// let mut shell = ShellPanelInteraction::default();
    /// shell.set_filter("Steel");
    /// assert_eq!(shell.filter_query(), "Steel");
    /// ```
    pub fn set_filter(&mut self, query: impl Into<String>) {
        self.filter_query = query.into();
    }

    /// Mark the active panel as having unapplied edits.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{ShellPanelInteraction, ShellPanelKind};
    /// let mut shell = ShellPanelInteraction::default();
    /// shell.open(ShellPanelKind::ThemeColorScheme);
    /// shell.mark_dirty();
    /// assert!(shell.is_dirty());
    /// ```
    pub fn mark_dirty(&mut self) {
        if self.active_panel.is_some() {
            self.dirty = true;
        }
    }

    /// Commit pending edits on the active panel and clear the dirty flag.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{ShellPanelAction, ShellPanelInteraction, ShellPanelKind};
    /// let mut shell = ShellPanelInteraction::default();
    /// shell.open(ShellPanelKind::ApplicationOptions);
    /// assert_eq!(shell.apply(), Some(ShellPanelAction::Applied(ShellPanelKind::ApplicationOptions)));
    /// ```
    pub fn apply(&mut self) -> Option<ShellPanelAction> {
        let kind = self.active_panel?;
        self.dirty = false;
        Some(ShellPanelAction::Applied(kind))
    }

    /// Cancel and close the active shell panel, discarding transient edits.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{ShellPanelAction, ShellPanelInteraction, ShellPanelKind};
    /// let mut shell = ShellPanelInteraction::default();
    /// shell.open(ShellPanelKind::Projects);
    /// assert_eq!(shell.cancel(), ShellPanelAction::Cancelled(Some(ShellPanelKind::Projects)));
    /// ```
    pub fn cancel(&mut self) -> ShellPanelAction {
        let prior = self.active_panel.take();
        self.active_tab = None;
        self.filter_query.clear();
        self.dirty = false;
        ShellPanelAction::Cancelled(prior)
    }

    /// Return the currently open shell panel kind, if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellPanelInteraction;
    /// assert_eq!(ShellPanelInteraction::default().active_panel(), None);
    /// ```
    pub fn active_panel(&self) -> Option<ShellPanelKind> {
        self.active_panel
    }

    /// Return the active tab name within the open shell panel, if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellPanelInteraction;
    /// assert_eq!(ShellPanelInteraction::default().active_tab(), None);
    /// ```
    pub fn active_tab(&self) -> Option<&str> {
        self.active_tab.as_deref()
    }

    /// Return the current live filter text.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellPanelInteraction;
    /// assert_eq!(ShellPanelInteraction::default().filter_query(), "");
    /// ```
    pub fn filter_query(&self) -> &str {
        &self.filter_query
    }

    /// Return whether the active panel has unapplied edits.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellPanelInteraction;
    /// assert!(!ShellPanelInteraction::default().is_dirty());
    /// ```
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Return the status-bar prompt for the active shell panel, if one is open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::ShellPanelInteraction;
    /// assert_eq!(ShellPanelInteraction::default().active_prompt(), None);
    /// ```
    pub fn active_prompt(&self) -> Option<&'static str> {
        self.active_panel.map(ShellPanelKind::status_prompt)
    }
}
