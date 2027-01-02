// SPDX-License-Identifier: GPL-2.0-only
//! The XML file of a bill of materials customization: the settings of the views and the columns.

use super::{BillChange, BillTable, BillView, BillViewSettings};
use std::collections::BTreeMap;
use xml::reader::{EventReader, XmlEvent as Read};
use xml::writer::{EmitterConfig, EventWriter, XmlEvent as Write};

const ROOT: &str = "BomCustomization";

type Writer = EventWriter<Vec<u8>>;
type Attributes = BTreeMap<String, String>;

pub(super) fn write(table: &BillTable) -> Result<String, String> {
    let mut out = EmitterConfig::new()
        .perform_indent(true)
        .create_writer(Vec::new());
    elements(&mut out, table).map_err(|cause| format!("BOM customization: {cause}"))?;
    String::from_utf8(out.into_inner()).map_err(|cause| cause.to_string())
}

fn elements(out: &mut Writer, table: &BillTable) -> xml::writer::Result<()> {
    out.write(Write::start_element(ROOT))?;
    for (view, settings) in BillView::ALL.into_iter().zip(&table.settings) {
        write_view(out, view, settings)?;
    }
    for (name, kind) in &table.custom {
        let column = Write::start_element("Column").attr("name", name);
        out.write(column.attr("dataType", kind))?;
        out.write(Write::end_element())?;
    }
    for name in &table.hidden {
        out.write(Write::start_element("Hidden").attr("name", name))?;
        out.write(Write::end_element())?;
    }
    out.write(Write::end_element())
}

fn write_view(
    out: &mut Writer,
    view: BillView,
    settings: &BillViewSettings,
) -> xml::writer::Result<()> {
    write_view_start(out, view, settings)?;
    for (column, descending) in &settings.sort {
        let sort = Write::start_element("Sort").attr("column", column);
        out.write(sort.attr("descending", &descending.to_string()))?;
        out.write(Write::end_element())?;
    }
    out.write(Write::end_element())
}

fn write_view_start(
    out: &mut Writer,
    view: BillView,
    s: &BillViewSettings,
) -> xml::writer::Result<()> {
    let flags = [s.enabled, s.all_levels, s.alphabetic, s.lower_case].map(|f| f.to_string());
    let digits = s.min_digits.to_string();
    let el = Write::start_element("View")
        .attr("name", view.label())
        .attr("enabled", &flags[0])
        .attr("allLevels", &flags[1])
        .attr("alphabetic", &flags[2])
        .attr("lowerCase", &flags[3])
        .attr("minDigits", &digits)
        .attr("delimiter", &s.delimiter);
    out.write(el)
}

#[derive(Default)]
struct Found {
    has_root: bool,
    views: Vec<(BillView, BillViewSettings)>,
    custom: Vec<(String, String)>,
    hidden: Vec<String>,
}

pub(super) fn read(text: &str) -> Result<Vec<BillChange>, String> {
    let mut found = Found::default();
    for event in EventReader::from_str(text) {
        let event = event.map_err(|cause| format!("BOM customization: {cause}"))?;
        let Read::StartElement {
            name, attributes, ..
        } = event
        else {
            continue;
        };
        let pairs = attributes.into_iter();
        let attributes = pairs.map(|it| (it.name.local_name, it.value)).collect();
        found.element(&name.local_name, &attributes)?;
    }
    Ok(found.changes())
}

impl Found {
    fn element(&mut self, name: &str, attributes: &Attributes) -> Result<(), String> {
        if !self.has_root {
            return self.expect_root(name);
        }
        match name {
            "View" => self.views.push(view(attributes)?),
            "Sort" => self.push_sort(attributes)?,
            "Column" => self.custom.push((
                text(name, attributes, "name")?,
                text(name, attributes, "dataType")?,
            )),
            "Hidden" => self.hidden.push(text(name, attributes, "name")?),
            _ => {
                return Err(format!(
                    "element <{name}>: expected View, Sort, Column, or Hidden"
                ));
            }
        }
        Ok(())
    }

    fn expect_root(&mut self, name: &str) -> Result<(), String> {
        self.has_root = name == ROOT;
        self.has_root
            .then_some(())
            .ok_or_else(|| format!("element <{name}>: expected <{ROOT}>"))
    }

    fn push_sort(&mut self, attributes: &Attributes) -> Result<(), String> {
        let sort = (
            text("Sort", attributes, "column")?,
            parsed("Sort", attributes, "descending")?,
        );
        let owner = self
            .views
            .last_mut()
            .ok_or("element <Sort>: expected it inside a <View>")?;
        owner.1.sort.push(sort);
        Ok(())
    }

    fn changes(self) -> Vec<BillChange> {
        let views = self.views.into_iter();
        let mut changes: Vec<_> = views
            .map(|(view, settings)| BillChange::Settings(view, Box::new(settings)))
            .collect();
        changes.push(BillChange::Columns {
            custom: self.custom,
            hidden: self.hidden,
        });
        changes
    }
}

fn view(attributes: &Attributes) -> Result<(BillView, BillViewSettings), String> {
    let name = text("View", attributes, "name")?;
    let view = BillView::ALL.into_iter().find(|view| view.label() == name);
    let expected = "expected Model Data, Structured, or Parts Only";
    let view = view.ok_or_else(|| format!("view {name:?}: {expected}"))?;
    let flag = |key: &str| parsed("View", attributes, key);
    let settings = BillViewSettings {
        enabled: flag("enabled")?,
        all_levels: flag("allLevels")?,
        alphabetic: flag("alphabetic")?,
        lower_case: flag("lowerCase")?,
        min_digits: parsed("View", attributes, "minDigits")?,
        delimiter: text("View", attributes, "delimiter")?,
        sort: Vec::new(),
    };
    Ok((view, settings))
}

fn text(element: &str, attributes: &Attributes, key: &str) -> Result<String, String> {
    let value = attributes.get(key).cloned();
    value.ok_or_else(|| format!("element <{element}>: expected the attribute {key:?}"))
}

fn parsed<T: std::str::FromStr>(
    element: &str,
    attributes: &Attributes,
    key: &str,
) -> Result<T, String> {
    let value = text(element, attributes, key)?;
    let kind = std::any::type_name::<T>();
    let refused = |_| format!("attribute {key:?} of <{element}> is {value:?}: expected a {kind}");
    value.parse().map_err(refused)
}
