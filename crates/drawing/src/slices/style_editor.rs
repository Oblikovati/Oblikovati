// SPDX-License-Identifier: GPL-2.0-only
//! The dimension styles of a drawing, as the pages of the Style and Standard Editor (#4434).

use super::{DrawingCommandSlice, spec_table_annotations::PRECISIONS, wire::wire_err};
use crate::model::{
    DrawingArrowheadStyle, DrawingDimensionStyle, DrawingDocument, DrawingLinearUnit,
    DrawingToleranceMethod,
};
use oblikovati_command_core::{PanelControlSpec as Control, PanelSection, PanelValue};
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

const STYLES: &str = "dimensionStyle";
const MARKERS: [&str; 2] = [". Period", ", Comma"];
/// The largest text and arrowhead, in millimetres, that has a use on a sheet.
const LARGEST_MM: f64 = 100.0;
/// The methods that need no value of the one dimension.
const METHODS: [DrawingToleranceMethod; 5] = [
    DrawingToleranceMethod::Default,
    DrawingToleranceMethod::Basic,
    DrawingToleranceMethod::Reference,
    DrawingToleranceMethod::Max,
    DrawingToleranceMethod::Min,
];
/// Pages of the editor for which a style has no values yet.
const EMPTY_PAGES: [&str; 2] = ["Options", "Notes and Leaders"];

type Edits = BTreeMap<String, PanelValue>;

impl DrawingCommandSlice {
    /// The names of the styles that the active standard offers for a dimension; the first one is
    /// the style of the standard.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let names = DrawingCommandSlice::dimension_style_names(&DrawingDocument::new());
    /// assert_eq!(names.len(), 1, "a new drawing has the style of its standard");
    /// ```
    pub fn dimension_style_names(doc: &DrawingDocument) -> Vec<String> {
        let mut styles = doc.dimension_styles();
        styles.sort_by_key(|style| !style.is_standard);
        let offered = styles.into_iter().filter(|style| style.in_standard);
        offered.map(|style| style.name).collect()
    }

    /// The style that a dimension or an ordinate has; `None` for a name that is not on the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let drawing = DrawingDocument::new();
    /// assert_eq!(DrawingCommandSlice::style_of_dimension(&drawing, "no such one"), None);
    /// ```
    pub fn style_of_dimension(doc: &DrawingDocument, name: &str) -> Option<String> {
        let sheet = doc.active_sheet();
        let dimensions = doc.dimensions_on_sheet(sheet).into_iter();
        let own = dimensions.map(|own| (&own.name, &own.style_name));
        let ordinates = doc.ordinate_dimensions_on_sheet(sheet).into_iter();
        let mut all = own.chain(ordinates.map(|own| (&own.name, &own.style_name)));
        let (_, style) = all.find(|(own, _)| *own == name)?;
        Some(doc.resolve_dimension_style(style.as_deref()).name)
    }

    /// The pages of a style, with the values that the user changed and did not save.
    /// Example: `dimension_style_pages(&drawing, &name, &edits)?` shows the comma of an edit that is not saved.
    pub fn dimension_style_pages(
        doc: &DrawingDocument,
        name: &str,
        edits: &Edits,
    ) -> Result<Vec<PanelSection>, DomainError> {
        edited(doc, name, edits).map(|style| pages(&style))
    }

    /// Give the changed values to a style; its dimensions show them at once.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// use oblikovati_command_core::PanelValue;
    /// let mut drawing = DrawingDocument::new();
    /// let name = DrawingCommandSlice::dimension_style_names(&drawing).remove(0);
    /// let edits = [("precision".to_owned(), PanelValue::Choice("0.1".into()))].into();
    /// DrawingCommandSlice::save_dimension_style(&mut drawing, &name, &edits).unwrap();
    /// ```
    pub fn save_dimension_style(
        doc: &mut DrawingDocument,
        name: &str,
        edits: &Edits,
    ) -> Result<(), DomainError> {
        let style = edited(doc, name, edits)?;
        let saved = doc.save_dimension_style(style);
        saved.map_err(|cause| wire_err(STYLES, cause))
    }

    /// Make a style that starts with the values of another one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let mut drawing = DrawingDocument::new();
    /// let source = DrawingCommandSlice::dimension_style_names(&drawing).remove(0);
    /// DrawingCommandSlice::copy_dimension_style(&mut drawing, &source, "Shop", true).unwrap();
    /// let names = DrawingCommandSlice::dimension_style_names(&drawing);
    /// assert_eq!(names, [source, "Shop".into()]);
    /// ```
    pub fn copy_dimension_style(
        doc: &mut DrawingDocument,
        source: &str,
        name: &str,
        in_standard: bool,
    ) -> Result<(), DomainError> {
        let copied = doc.copy_dimension_style(source, name, in_standard);
        copied.map(drop).map_err(|cause| wire_err(STYLES, cause))
    }

    /// Give a style to a dimension; `None` is the style of the standard.
    /// Example: `DrawingCommandSlice::assign_dimension_style(&mut drawing, &name, Some("Shop"))?`.
    pub fn assign_dimension_style(
        doc: &mut DrawingDocument,
        dimension: &str,
        style: Option<&str>,
    ) -> Result<(), DomainError> {
        if let Some(name) = style {
            style_named(doc, name)?;
        }
        let style = style.map(str::to_owned);
        let sheet = doc.active_sheet();
        if let Some(mut own) = find_dimension(doc, sheet, dimension) {
            own.style_name = style;
            return doc
                .update_drawing_dimension(sheet, own)
                .map(drop)
                .map_err(|e| wire_err(STYLES, e));
        }
        assign_ordinate_style(doc, sheet, dimension, style)
    }
}

fn find_dimension(
    doc: &DrawingDocument,
    sheet: usize,
    name: &str,
) -> Option<crate::model::DrawingDimensionDefinition> {
    doc.dimensions_on_sheet(sheet)
        .into_iter()
        .find(|d| d.name == name)
        .cloned()
}

fn assign_ordinate_style(
    doc: &mut DrawingDocument,
    sheet: usize,
    dimension: &str,
    style: Option<String>,
) -> Result<(), DomainError> {
    let mut own = find_ordinate(doc, sheet, dimension).ok_or_else(|| {
        wire_err(
            STYLES,
            format!("a dimension of the active sheet, got {dimension:?}"),
        )
    })?;
    own.style_name = style;
    doc.update_ordinate_dimension(sheet, own)
        .map(drop)
        .map_err(|e| wire_err(STYLES, e))
}

fn find_ordinate(
    doc: &DrawingDocument,
    sheet: usize,
    name: &str,
) -> Option<crate::model::DrawingOrdinateDimension> {
    doc.ordinate_dimensions_on_sheet(sheet)
        .into_iter()
        .find(|d| d.name == name)
        .cloned()
}

fn style_named(doc: &DrawingDocument, name: &str) -> Result<DrawingDimensionStyle, DomainError> {
    let mut styles = doc.dimension_styles().into_iter();
    let expected = || wire_err(STYLES, format!("a style of the drawing, got {name:?}"));
    styles.find(|style| style.name == name).ok_or_else(expected)
}

fn edited(
    doc: &DrawingDocument,
    name: &str,
    edits: &Edits,
) -> Result<DrawingDimensionStyle, DomainError> {
    let mut style = style_named(doc, name)?;
    for (field, value) in edits {
        apply(&mut style, field, value)?;
    }
    Ok(style)
}

fn pages(style: &DrawingDimensionStyle) -> Vec<PanelSection> {
    let alt = toggle(
        "alternate",
        "Display Alternate Units",
        style.alternate_units_enabled,
    );
    let mut pages = vec![
        page("Units", units(style)),
        page("Alternate Units", vec![alt]),
        page("Display", terminators(style)),
        page("Text", texts(style)),
        page("Tolerance", tolerances(style)),
    ];
    pages.extend(EMPTY_PAGES.map(empty_style_page));
    pages
}

fn empty_style_page(title: &str) -> PanelSection {
    let text = "A dimension style has no values of this type in this version.".into();
    page(
        title,
        vec![Control::Note {
            id: format!("no-{title}"),
            text,
        }],
    )
}

fn units(style: &DrawingDimensionStyle) -> Vec<Control> {
    let mut markers = MARKERS.iter();
    let marker = markers.find(|own| own.starts_with(&style.decimal_marker));
    let marker = marker.unwrap_or(&MARKERS[0]);
    let units = DrawingLinearUnit::ALL.map(DrawingLinearUnit::label);
    let precision = |id, label, places: u8| {
        let shown = PRECISIONS[usize::from(places).min(PRECISIONS.len() - 1)];
        choice(id, label, PRECISIONS, shown)
    };
    let (linear, angular) = (style.linear_precision, style.angular_precision);
    vec![
        choice("unit", "Linear Units", &units, style.linear_unit.label()),
        choice("marker", "Decimal Marker", &MARKERS, marker),
        precision("precision", "Linear Precision", linear),
        precision("angle_precision", "Angular Precision", angular),
        toggle("unit_string", "Unit String", style.unit_string),
        toggle("leading", "Leading Zeros", style.leading_zeros),
        toggle("trailing", "Trailing Zeros", style.trailing_zeros),
    ]
}

fn terminators(style: &DrawingDimensionStyle) -> Vec<Control> {
    let labels: Vec<_> = arrowheads().map(DrawingArrowheadStyle::label).collect();
    vec![
        choice(
            "arrowhead",
            "Arrowhead",
            &labels,
            style.arrowhead_style.label(),
        ),
        text("arrow_size", "Arrowhead Size (mm)", style.arrow_size_mm),
    ]
}

fn texts(style: &DrawingDimensionStyle) -> Vec<Control> {
    vec![
        text("text_height", "Text Height (mm)", style.text_height_mm),
        text("prefix", "Prefix", &style.prefix),
        text("suffix", "Suffix", &style.suffix),
    ]
}

fn tolerances(style: &DrawingDimensionStyle) -> Vec<Control> {
    let labels = METHODS.map(DrawingToleranceMethod::label);
    let now = style.tolerance_method.label();
    vec![choice("method", "Method", &labels, now)]
}

/// A style cannot refer to itself, thus "By Style" is not one of its arrowheads.
fn arrowheads() -> impl Iterator<Item = DrawingArrowheadStyle> {
    let all = DrawingArrowheadStyle::ALL.into_iter();
    all.filter(|style| *style != DrawingArrowheadStyle::ByStyle)
}

fn apply(
    style: &mut DrawingDimensionStyle,
    field: &str,
    value: &PanelValue,
) -> Result<(), DomainError> {
    match value {
        PanelValue::Toggle(on) => apply_toggle(style, field, *on),
        PanelValue::Choice(label) => apply_choice(style, field, label),
        PanelValue::Text(text) => apply_text(style, field, text),
        _ => Err(unknown(field, value)),
    }
}

fn apply_toggle(
    style: &mut DrawingDimensionStyle,
    field: &str,
    on: bool,
) -> Result<(), DomainError> {
    *match field {
        "unit_string" => &mut style.unit_string,
        "leading" => &mut style.leading_zeros,
        "trailing" => &mut style.trailing_zeros,
        "alternate" => &mut style.alternate_units_enabled,
        _ => return Err(unknown(field, &on)),
    } = on;
    Ok(())
}

fn apply_choice(
    style: &mut DrawingDimensionStyle,
    field: &str,
    label: &str,
) -> Result<(), DomainError> {
    let digits = PRECISIONS.iter().position(|own| *own == label);
    let digits = digits.map(|places| places as u8);
    let marker = MARKERS.iter().find(|own| **own == label);
    let applied = match field {
        "unit" => put(
            &mut style.linear_unit,
            labelled(DrawingLinearUnit::ALL, DrawingLinearUnit::label, label),
        ),
        "marker" => put(&mut style.decimal_marker, marker.map(|own| own[..1].into())),
        "precision" => put(&mut style.linear_precision, digits),
        "angle_precision" => put(&mut style.angular_precision, digits),
        _ => apply_symbol(style, field, label),
    };
    applied.ok_or_else(|| unknown(field, &label))
}

/// The arrowhead and the look of the tolerance.
fn apply_symbol(style: &mut DrawingDimensionStyle, field: &str, label: &str) -> Option<()> {
    match field {
        "arrowhead" => {
            let found = labelled(arrowheads(), DrawingArrowheadStyle::label, label);
            put(&mut style.arrowhead_style, found)
        }
        "method" => {
            let found = labelled(METHODS, DrawingToleranceMethod::label, label);
            put(&mut style.tolerance_method, found)
        }
        _ => None,
    }
}

/// The row of a list that the user sees as `label`.
fn labelled<T: Copy>(
    rows: impl IntoIterator<Item = T>,
    label_of: fn(T) -> &'static str,
    label: &str,
) -> Option<T> {
    rows.into_iter().find(|row| label_of(*row) == label)
}

/// Set the value that belongs to a label; `None` for a label without a value.
fn put<T>(slot: &mut T, value: Option<T>) -> Option<()> {
    *slot = value?;
    Some(())
}

fn apply_text(
    style: &mut DrawingDimensionStyle,
    field: &str,
    text: &str,
) -> Result<(), DomainError> {
    match field {
        "prefix" => style.prefix = text.to_owned(),
        "suffix" => style.suffix = text.to_owned(),
        "arrow_size" => style.arrow_size_mm = size(field, text)?,
        "text_height" => style.text_height_mm = size(field, text)?,
        _ => return Err(unknown(field, &text)),
    }
    Ok(())
}

fn size(field: &str, text: &str) -> Result<f64, DomainError> {
    let value = text.trim().parse::<f64>().ok();
    let value = value.filter(|value| *value > 0.0 && *value <= LARGEST_MM);
    let expected = || format!("a length above 0 mm and up to {LARGEST_MM} mm, got {text:?}");
    value.ok_or_else(|| wire_err(field, expected()))
}

fn unknown(field: &str, value: &impl std::fmt::Debug) -> DomainError {
    let expected = format!("a field of the style and one of its values, got {field:?} = {value:?}");
    wire_err(STYLES, expected)
}

fn page(title: &str, controls: Vec<Control>) -> PanelSection {
    PanelSection {
        id: title.to_owned(),
        title: title.to_owned(),
        collapsed: false,
        controls,
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> Control {
    Control::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn text(id: &str, label: &str, value: impl ToString) -> Control {
    Control::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.to_string(),
        required: false,
    }
}

fn choice(id: &str, label: &str, options: &[&str], selected: &str) -> Control {
    Control::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|&option| option.to_owned()).collect(),
        selected: selected.into(),
        radio: false,
    }
}

#[cfg(test)]
#[path = "style_editor_tests.rs"]
mod tests;
