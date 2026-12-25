// SPDX-License-Identifier: GPL-2.0-only
//! Shared construction for ordinary, dockable, and tabbed ImGui windows.
use imgui::{Condition, Ui, Window as ImGuiWindow, WindowFlags};

/// A standard non-dockable application window.
/// Example: `Self::window(ui, "Preferences", &mut open).build(|| {})`.
pub(crate) trait Window {
    /// Construct a standard window that cannot be docked into another window.
    fn window<'ui, 'open, Label: AsRef<str>>(
        ui: &'ui Ui,
        title: Label,
        open: &'open mut bool,
    ) -> ImGuiWindow<'ui, 'open, Label>
    where
        'ui: 'open,
    {
        ui.window(title)
            .opened(open)
            .collapsible(false)
            .flags(WindowFlags::NO_DOCKING)
    }

    /// Fit a floating window while leaving later placement to the user.
    /// Example: `Self::fit_window(ui, "Preferences", [20., 20.], [400., 300.])`.
    fn fit_window(ui: &Ui, title: &str, origin: [f32; 2], size: [f32; 2]) {
        crate::widget_abi::fit_dialog(ui, title, origin, size);
    }

    /// Position a new window at the center of the current display.
    /// Example: `Self::center_window(ui, "Preferences", [400., 300.])`.
    fn center_window(ui: &Ui, title: &str, size: [f32; 2]) {
        let display = ui.io().display_size;
        let origin = std::array::from_fn(|axis| (display[axis] - size[axis]) * 0.5);
        Self::fit_window(ui, title, origin, size);
    }
}

impl<T> Window for T {}

/// The label of a window that changes its title and keeps its place and its dock. The dock registry,
/// the first place, and the window itself all need a label of this function, because ImGui gives
/// `name` alone a different identity (#4378).
/// Example: `retitled("Place Joint", "Place Constraint")`.
pub(crate) fn retitled(title: &str, name: &str) -> String {
    format!("{title}###{name}")
}

/// The size that the content of a window asked for last.
#[derive(Default)]
pub(crate) struct ContentSize(std::cell::Cell<Option<[f32; 2]>>);

impl ContentSize {
    fn changed(&self, size: [f32; 2]) -> Option<[f32; 2]> {
        (self.0.replace(Some(size)) != Some(size)).then_some(size)
    }
}

/// A window that tells its title to screen readers as a dialog when it draws its content.
/// Example: `Self::dockable_window(ui, "Tool", &mut open).focused(true).build(|| {})`.
pub(crate) struct ToolWindow<'ui, 'open> {
    ui: &'ui Ui,
    title: String,
    window: ImGuiWindow<'ui, 'open, String>,
}

impl<'ui, 'open> ToolWindow<'ui, 'open>
where
    'ui: 'open,
{
    fn new(ui: &'ui Ui, title: &str, open: &'open mut bool) -> Self {
        let label = title.to_owned();
        Self {
            ui,
            title: title.to_owned(),
            window: ui.window(label).opened(open).collapsible(false),
        }
    }

    fn with(
        self,
        change: impl FnOnce(ImGuiWindow<'ui, 'open, String>) -> ImGuiWindow<'ui, 'open, String>,
    ) -> Self {
        Self {
            window: change(self.window),
            ..self
        }
    }

    pub(crate) fn size(self, size: [f32; 2], condition: Condition) -> Self {
        self.with(|window| window.size(size, condition))
    }

    /// Take a size when the content asks for a new one; the user can change it after that.
    pub(crate) fn sized_for(self, last: &ContentSize, size: [f32; 2]) -> Self {
        match last.changed(size) {
            Some(size) => self.size(size, Condition::Always),
            None => self,
        }
    }

    pub(crate) fn focused(self, focused: bool) -> Self {
        self.with(|window| window.focused(focused))
    }

    /// Clip the content to the window; it has no scroll bar and does not follow the wheel.
    pub(crate) fn without_scroll(self) -> Self {
        self.with(|window| window.scroll_bar(false).scrollable(false))
    }

    pub(crate) fn build<R>(self, contents: impl FnOnce() -> R) -> Option<R> {
        let Self { ui, title, window } = self;
        window.build(|| {
            crate::accessibility::record_dialog(ui, &title);
            contents()
        })
    }
}

/// A standard application window that can be docked and has a title-bar close control.
/// Example: `Self::dockable_window(ui, "Tool", &mut open).build(|| {})`.
pub(crate) trait DockableWindow: Window {
    fn dockable_window<'ui, 'open>(
        ui: &'ui Ui,
        title: impl AsRef<str>,
        open: &'open mut bool,
    ) -> ToolWindow<'ui, 'open>
    where
        'ui: 'open,
    {
        ToolWindow::new(ui, title.as_ref(), open)
    }

    /// Compatibility helper retained while callers migrate to the base `Window` API.
    fn fit_dockable(ui: &Ui, title: &str, origin: [f32; 2], size: [f32; 2]) {
        Self::fit_window(ui, title, origin, size);
    }

    /// Compatibility helper retained while callers migrate to the base `Window` API.
    fn center_dockable(ui: &Ui, title: &str, size: [f32; 2]) {
        Self::center_window(ui, title, size);
    }
}

/// A dockable window whose tab selection and reordering belong to ImGui's dock node.
/// Implementors provide one dockable window per tab and place them in the same node.
pub(crate) trait TabbedDockableWindow: DockableWindow {
    /// Construct a window intended to participate in an ImGui dock tab group.
    /// Example: `Self::tabbed_dockable_window(ui, "Model Browser", "Model", &mut open).build(|| {})`.
    fn tabbed_dockable_window<'ui, 'open, Label: AsRef<str>>(
        ui: &'ui Ui,
        title: Label,
        group: &str,
        open: &'open mut bool,
    ) -> ImGuiWindow<'ui, 'open, Label>
    where
        'ui: 'open,
    {
        crate::widget_abi::ensure_tabbed_window(ui, title.as_ref(), group);
        // A tab of the browser area is always there, thus it is not a dialog.
        ui.window(title).opened(open).collapsible(false)
    }
}

impl<T: DockableWindow> TabbedDockableWindow for T {}
