// SPDX-License-Identifier: GPL-2.0-only
//! Declarative headless `PropertyPanelSpec` rendered by `oblikovati-gui` and driven by tools/tests.

use oblikovati_foundation::{Defect, Diagnostic, Dimension, Quantity, Severity};
use std::collections::{BTreeMap, BTreeSet};

/// Registration key for a specialized custom panel editor (for example Rich Text).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CustomViewId(pub String);

/// Entity class accepted by a selector control inside a property panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectorKind {
    Profile,
    Axis,
    Face,
    Edge,
    Vertex,
    Body,
    SketchEntity,
    WorkPlane,
    AnyEntity,
    /// Where a feature starts or ends: a face, a work plane, or a point.
    Boundary,
    /// What a loft goes through: a closed profile, an open curve of a sketch, or an edge.
    Section,
    /// A curve that a tool copies or projects: a curve of a sketch, or an edge of a body.
    Curve,
    /// Where an object goes: a point, or a work plane, which gives a point and two directions.
    Place,
    /// A copy that the pattern in the panel makes.
    Occurrence,
}

impl SelectorKind {
    /// The identifier of a [`Self::Vertex`] field whose points can be at each place of a surface,
    /// not only at a vertex (#4405).
    ///
    /// # Example
    /// ```
    /// assert_eq!(oblikovati_command_core::SelectorKind::SURFACE_POINTS, "surface_points");
    /// ```
    pub const SURFACE_POINTS: &str = "surface_points";

    /// True for the identifier of a field that takes places of a surface. A panel with more than
    /// one such field adds a word before or after [`Self::SURFACE_POINTS`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SelectorKind;
    /// assert!(SelectorKind::takes_surface_points("source_surface_points"));
    /// assert!(SelectorKind::takes_surface_points("surface_points_discard"));
    /// assert!(!SelectorKind::takes_surface_points("surfaces"));
    /// ```
    #[must_use]
    pub fn takes_surface_points(id: &str) -> bool {
        id.contains(Self::SURFACE_POINTS)
    }

    /// True when `item` of a [`Self::Section`] field is an open curve or an edge, and not a closed
    /// profile. A sketch without a part stands for its only profile.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SelectorKind;
    /// assert!(SelectorKind::is_open_section("sketch:1/entity/4"));
    /// assert!(!SelectorKind::is_open_section("sketch:1/profile/0"));
    /// ```
    #[must_use]
    pub fn is_open_section(item: &str) -> bool {
        !item.starts_with("sketch:") || item.contains("/entity/")
    }
}

/// Typed value written into a property panel control by the UI, tool, or headless test.
#[derive(Clone, Debug, PartialEq)]
pub enum PanelValue {
    Selection(Vec<String>),
    Expression(String),
    Quantity(Quantity),
    Choice(String),
    Toggle(bool),
    Text(String),
}

/// Flatten all [`PanelValue::Selection`] entries from `values` in deterministic key order.
///
/// # Example
/// ```
/// use std::collections::BTreeMap;
/// use oblikovati_command_core::{PanelValue, collect_selected_tags};
///
/// let mut values = BTreeMap::new();
/// values.insert(
///     "edges".into(),
///     PanelValue::Selection(vec!["e:1".into(), "e:2".into()]),
/// );
/// values.insert("grounded".into(), PanelValue::Toggle(true));
/// assert_eq!(
///     collect_selected_tags(&values),
///     vec!["e:1".to_string(), "e:2".to_string()]
/// );
/// ```
pub fn collect_selected_tags(values: &BTreeMap<String, PanelValue>) -> Vec<String> {
    values
        .values()
        .filter_map(|v| match v {
            PanelValue::Selection(items) => Some(items.iter().cloned()),
            _ => None,
        })
        .flatten()
        .collect()
}

/// One typed control inside a [`PanelSection`].
#[derive(Clone, Debug, PartialEq)]
pub enum PanelControlSpec {
    Selector {
        id: String,
        label: String,
        kind: SelectorKind,
        min_count: usize,
        max_count: Option<usize>,
        selected_count: usize,
    },
    QuantityInput {
        id: String,
        label: String,
        dimension: Dimension,
        expression: String,
        parameter_menu: bool,
    },
    EnumChoice {
        id: String,
        label: String,
        options: Vec<String>,
        selected: String,
        radio: bool,
    },
    Toggle {
        id: String,
        label: String,
        checked: bool,
    },
    TextInput {
        id: String,
        label: String,
        value: String,
        required: bool,
    },
    CustomView {
        id: String,
        label: String,
        view_id: CustomViewId,
    },
    /// A push button. A click gives its field the value [`PanelValue::Toggle`] with `true`.
    Button {
        id: String,
        label: String,
        enabled: bool,
    },
    /// A text that only informs the user; the panel gives no value for it.
    Note { id: String, text: String },
    /// Rows of fields with one title for each column. A row action gives the field with the
    /// identity of the row the value [`PanelValue::Choice`] with the name of the action.
    Table {
        id: String,
        columns: Vec<String>,
        rows: Vec<(String, Vec<PanelControlSpec>)>,
        row_actions: Vec<String>,
    },
}

impl PanelControlSpec {
    /// The identity of a [`Self::Button`] that does the same as the OK button of the panel, for
    /// example "Fill All". It is available only when OK is available.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelControlSpec;
    /// let fill = PanelControlSpec::Button {
    ///     id: PanelControlSpec::ACCEPT.into(),
    ///     label: "Fill All".into(),
    ///     enabled: true,
    /// };
    /// assert_eq!(fill.id(), PanelControlSpec::ACCEPT);
    /// ```
    pub const ACCEPT: &'static str = "accept";

    /// The identity of a [`Self::Button`] that removes the selection and then does the same as OK.
    /// It is available only when OK is available.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelControlSpec;
    /// assert_ne!(PanelControlSpec::ACCEPT_DELETE, PanelControlSpec::ACCEPT);
    /// ```
    pub const ACCEPT_DELETE: &'static str = "accept-delete";

    /// The identity of a [`Self::Button`] that closes the panel: it accepts the result when OK is
    /// available, and it cancels the panel without one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelControlSpec;
    /// assert_ne!(PanelControlSpec::DONE, PanelControlSpec::ACCEPT);
    /// ```
    pub const DONE: &'static str = "done";

    /// The identity of a [`Self::Button`] that shows the result in the view. A panel with this
    /// button shows no result before the user selects it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelControlSpec;
    /// assert_ne!(PanelControlSpec::PREVIEW, PanelControlSpec::ACCEPT);
    /// ```
    pub const PREVIEW: &'static str = "show-preview";

    /// The identity of the field that this control changes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelControlSpec;
    /// let grounded = PanelControlSpec::Toggle {
    ///     id: "grounded".into(),
    ///     label: "Grounded".into(),
    ///     checked: false,
    /// };
    /// assert_eq!(grounded.id(), "grounded");
    /// ```
    pub fn id(&self) -> &str {
        match self {
            Self::Selector { id, .. }
            | Self::QuantityInput { id, .. }
            | Self::EnumChoice { id, .. }
            | Self::Toggle { id, .. }
            | Self::TextInput { id, .. }
            | Self::CustomView { id, .. }
            | Self::Button { id, .. }
            | Self::Note { id, .. }
            | Self::Table { id, .. } => id,
        }
    }
}

/// Named grouping of controls within a [`PropertyPanelSpec`].
#[derive(Clone, Debug, PartialEq)]
pub struct PanelSection {
    pub id: String,
    pub title: String,
    pub collapsed: bool,
    pub controls: Vec<PanelControlSpec>,
}

/// Lifecycle action availability (`Apply`, `OK`, `Cancel`) on a property panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelLifecycleActions {
    pub can_apply: bool,
    pub can_ok: bool,
    pub can_cancel: bool,
    /// The text of the button that takes the values and closes the panel: "Close" as long as the
    /// user changed nothing in a panel of settings.
    pub ok_label: &'static str,
    /// The text of the button that closes the panel: "Done" after an Apply, because nothing is
    /// then left to cancel.
    pub cancel_label: &'static str,
}

impl Default for PanelLifecycleActions {
    fn default() -> Self {
        Self {
            can_apply: true,
            can_ok: true,
            can_cancel: true,
            ok_label: "OK",
            cancel_label: "Cancel",
        }
    }
}

/// Pure headless specification for a command's Property Panel (zero ImGui dependency).
#[derive(Clone, Debug, PartialEq)]
pub struct PropertyPanelSpec {
    pub command_id: String,
    pub title: String,
    pub sections: Vec<PanelSection>,
    /// Each section is a page behind a tab, and the panel shows one page.
    pub has_pages: bool,
    pub actions: PanelLifecycleActions,
    pub diagnostics: Vec<Diagnostic>,
    /// Fields that the user sees but cannot change now, because another field gives their value.
    pub disabled_fields: BTreeSet<String>,
    /// Fields whose value the command cannot use; the user sees them in red.
    pub refused_fields: BTreeSet<String>,
    /// The tables have room in a window of the usual size. A larger window would hide the model
    /// that the user must click for the other fields.
    pub has_small_tables: bool,
    /// Fields with a typed size that the pointer does not change; the panel shows a lock there.
    pub locked_fields: BTreeSet<String>,
    /// The values that empty fields have now, such as a size that follows the pointer.
    pub live_values: BTreeMap<String, String>,
    /// The results of the expressions in the fields; the user sees one below the pointer.
    pub expression_values: BTreeMap<String, String>,
    /// The parameters of the document that a quantity field can name: name, dimension, and value.
    pub parameters: Vec<(String, Dimension, String)>,
    /// Choice fields that the user wants as a list, and not as a row of icons.
    pub list_fields: BTreeSet<String>,
    /// Number fields that also have a slider, with the least and the largest number of its track. A
    /// typed number can be outside it.
    pub sliders: BTreeMap<String, [f64; 2]>,
    /// Tables that the user can sort with a click on a title, which gives the field of the table the
    /// value [`PanelValue::Choice`] with that title. The value is the title of the sorted column, and
    /// whether its largest value is the first one.
    pub sorted_tables: BTreeMap<String, Option<(String, bool)>>,
}

impl PropertyPanelSpec {
    /// The diagnostic code of a selector that has too few items.
    pub const MISSING_SELECTION: &'static str = "P001";

    /// Construct an empty property panel specification for one command.
    pub fn new(command_id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            command_id: command_id.into(),
            title: title.into(),
            sections: Vec::new(),
            has_pages: false,
            actions: PanelLifecycleActions::default(),
            diagnostics: Vec::new(),
            disabled_fields: BTreeSet::new(),
            refused_fields: BTreeSet::new(),
            has_small_tables: false,
            locked_fields: BTreeSet::new(),
            live_values: BTreeMap::new(),
            expression_values: BTreeMap::new(),
            parameters: Vec::new(),
            list_fields: BTreeSet::new(),
            sliders: BTreeMap::new(),
            sorted_tables: BTreeMap::new(),
        }
    }

    /// Let the user change the field `id`, or only see it.
    ///
    /// # Example
    /// ```
    /// let mut panel = oblikovati_command_core::PropertyPanelSpec::new("Drawing.AddSheet", "Sheet");
    /// panel.set_enabled("height", false);
    /// assert!(panel.disabled_fields.contains("height"));
    /// ```
    pub fn set_enabled(&mut self, id: &str, enabled: bool) {
        if enabled {
            self.disabled_fields.remove(id);
        } else {
            self.disabled_fields.insert(id.to_owned());
        }
    }

    /// Give the reason why the command cannot use the value of the field `id`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{Diagnostic, Severity};
    /// let mut panel = oblikovati_command_core::PropertyPanelSpec::new("Create.Revolve", "Revolve");
    /// panel.refuse_field("angle", Diagnostic::new(Severity::Error, "P006", "Out of Range"));
    /// assert!(panel.refused_fields.contains("angle") && !panel.is_valid());
    /// ```
    pub fn refuse_field(&mut self, id: &str, reason: Diagnostic) {
        self.refused_fields.insert(id.to_owned());
        self.diagnostics.push(reason);
    }

    /// Validate selector counts, required text fields, and selected enum variants.
    ///
    /// A disabled field waits for another step of the tool, or another field gives its value, thus
    /// its own value is not a fault (rotate-12). A reason that the command gave always stays.
    ///
    /// # Example
    /// ```
    /// let panel = oblikovati_command_core::PropertyPanelSpec::new("Sketch.Rotate", "Rotate");
    /// assert!(panel.validate().is_empty());
    /// ```
    pub fn validate(&self) -> Vec<Diagnostic> {
        let mut out = self.diagnostics.clone();
        let controls = self.sections.iter().flat_map(|section| &section.controls);
        for control in controls.filter(|it| !self.disabled_fields.contains(it.id())) {
            validate_control(control, &mut out);
        }
        out
    }

    /// Report whether panel validation succeeds without any `Severity::Error` diagnostics.
    pub fn is_valid(&self) -> bool {
        !self
            .validate()
            .iter()
            .any(|diag| diag.severity == Severity::Error)
    }
}

fn validate_control(control: &PanelControlSpec, out: &mut Vec<Diagnostic>) {
    match control {
        PanelControlSpec::Selector {
            id,
            min_count,
            max_count,
            selected_count,
            ..
        } => validate_selector(id, *min_count, *max_count, *selected_count, out),
        PanelControlSpec::QuantityInput { id, expression, .. } => {
            require_non_empty("P003", id, expression, "non-empty quantity expression", out);
        }
        other => validate_choice_or_text(other, out),
    }
}

fn validate_choice_or_text(control: &PanelControlSpec, out: &mut Vec<Diagnostic>) {
    match control {
        PanelControlSpec::EnumChoice {
            id,
            options,
            selected,
            ..
        } => validate_choice(id, options, selected, out),
        PanelControlSpec::TextInput {
            id,
            value,
            required: true,
            ..
        } => require_non_empty("P005", id, value, "non-empty text", out),
        _ => {}
    }
}

fn require_non_empty(code: &str, id: &str, val: &str, expected: &str, out: &mut Vec<Diagnostic>) {
    if val.trim().is_empty() {
        out.push(panel_error(code, id, val, expected));
    }
}

fn validate_choice(id: &str, options: &[String], selected: &String, out: &mut Vec<Diagnostic>) {
    if !options.contains(selected) {
        out.push(panel_error("P004", id, selected, "one of declared options"));
    }
}

fn validate_selector(
    id: &str,
    min_count: usize,
    max_count: Option<usize>,
    selected: usize,
    out: &mut Vec<Diagnostic>,
) {
    let actual = selected.to_string();
    if selected < min_count {
        let code = PropertyPanelSpec::MISSING_SELECTION;
        let exp = format!("at least {min_count} selection(s)");
        out.push(panel_error(code, id, &actual, &exp));
    }
    if let Some(max) = max_count.filter(|&max| selected > max) {
        let exp = format!("at most {max} selection(s)");
        out.push(panel_error("P002", id, &actual, &exp));
    }
}

fn panel_error(code: &str, entity: &str, offending: &str, expected: &str) -> Diagnostic {
    Diagnostic::new(
        Severity::Error,
        code,
        format!("{entity}: expected {expected} (got {offending:?})"),
    )
    .with_defect(Defect::new(code, entity, offending, expected))
}
