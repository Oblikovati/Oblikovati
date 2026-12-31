// SPDX-License-Identifier: GPL-2.0-only
//! One control of a frame as an assistive program sees it (#4301, #4404).

/// Semantic role for a rendered GUI widget exposed to AccessKit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuiAccessibleRole {
    Button,
    Tab,
    TreeItem,
    Dialog,
    /// A dialog that stops the rest of the window until the user answers it.
    ModalDialog,
    StaticText,
    TextInput,
    /// A track with a thumb; its value is the number at the thumb.
    Slider,
    CheckBox,
    RadioButton,
    ListItem,
    StatusBar,
    Toolbar,
    /// The window of an open menu; its rows are list items.
    Menu,
}

/// Real rendered widget rectangle captured during [`crate::GuiFrameEngine::frame`].
#[derive(Clone, Debug, PartialEq)]
pub struct GuiAccessibleWidget {
    pub role: GuiAccessibleRole,
    pub label: String,
    /// The part that the user can see; empty for a row that its list has scrolled away.
    pub bounds: [f32; 4],
    pub enabled: bool,
    pub focused: bool,
    pub checked: Option<bool>,
    /// What a field holds or a list shows, such as "8 mm"; the label is only its caption.
    pub value: Option<String>,
}

impl GuiAccessibleWidget {
    /// True when no part of the widget is on the screen, thus nobody can point at it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiAccessibleRole, GuiAccessibleWidget};
    /// let row = GuiAccessibleWidget {
    ///     role: GuiAccessibleRole::ListItem,
    ///     label: "Steel".into(),
    ///     bounds: [10., 90., 80., 90.],
    ///     enabled: true,
    ///     focused: false,
    ///     checked: None,
    ///     value: None,
    /// };
    /// assert!(row.is_scrolled_away());
    /// ```
    pub fn is_scrolled_away(&self) -> bool {
        is_empty(self.bounds)
    }
}

pub(crate) fn is_empty(bounds: [f32; 4]) -> bool {
    bounds[2] <= bounds[0] || bounds[3] <= bounds[1]
}
