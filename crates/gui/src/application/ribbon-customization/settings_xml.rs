// SPDX-License-Identifier: GPL-2.0-only
//! A versioned format for ribbon customization settings.
use super::interface_export::{SECTIONS, Sections};
use super::state::{Command, Entry, from_xml_id};
use crate::ribbon::RibbonTab;
use crate::ribbon_command_layout::RibbonAppearance;
use std::collections::{BTreeMap, BTreeSet};
use xml::reader::XmlEvent;
use xml::writer::{EmitterConfig, XmlEvent as WriteEvent};

pub(super) type RibbonSettings = BTreeMap<RibbonTab, Vec<Entry>>;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SettingsDocument {
    pub commands: RibbonSettings,
    pub expanded_builtins: BTreeSet<String>,
    pub ungrouped_builtins: BTreeSet<String>,
    pub large_builtins: BTreeSet<String>,
    pub appearance: RibbonAppearance,
}

pub(super) const MAX_SETTINGS_BYTES: usize = 1024 * 1024;
const TABS: [(RibbonTab, &str); 7] = [
    (RibbonTab::Model, "model"),
    (RibbonTab::Sketch, "sketch"),
    (RibbonTab::Annotate, "annotate"),
    (RibbonTab::Tools, "tools"),
    (RibbonTab::Manage, "manage"),
    (RibbonTab::View, "view"),
    (RibbonTab::Assemble, "assembly-design"),
];

pub(super) fn encode(settings: &SettingsDocument) -> Result<Vec<u8>, String> {
    encode_document(settings, None)
}

pub(super) fn encode_with_interface(
    settings: &SettingsDocument,
    sections: &Sections,
) -> Result<Vec<u8>, String> {
    encode_document(settings, Some(sections))
}

type XmlWriter = xml::EventWriter<Vec<u8>>;

fn encode_version(settings: &SettingsDocument, has_interface: bool) -> &'static str {
    if has_interface {
        "8"
    } else if settings.commands.contains_key(&RibbonTab::Assemble) {
        "7"
    } else if settings.large_builtins.is_empty() {
        "5"
    } else {
        "6"
    }
}

fn encode_document(
    settings: &SettingsDocument,
    interface: Option<&Sections>,
) -> Result<Vec<u8>, String> {
    let version = encode_version(settings, interface.is_some());
    let mut writer = EmitterConfig::new()
        .perform_indent(true)
        .create_writer(Vec::new());
    write_root_open(&mut writer, version, settings.appearance.id())?;
    encode_custom_panels(&mut writer, settings, interface.is_some())?;
    encode_builtins(&mut writer, settings)?;
    encode_interface_sections(&mut writer, interface)?;
    writer
        .write(WriteEvent::end_element())
        .map_err(|e| e.to_string())?;
    Ok(writer.into_inner())
}

fn write_root_open(writer: &mut XmlWriter, version: &str, appearance: &str) -> Result<(), String> {
    let root = WriteEvent::start_element("ribbon-customization")
        .attr("version", version)
        .attr("appearance", appearance);
    writer
        .write(root)
        .map_err(|e| format!("XML root: expected writable settings: {e}"))
}

fn encode_custom_panels(
    writer: &mut XmlWriter,
    settings: &SettingsDocument,
    wrapped: bool,
) -> Result<(), String> {
    if wrapped {
        writer
            .write(WriteEvent::start_element("custom-panels"))
            .map_err(|e| e.to_string())?;
    }
    for (tab, entries) in &settings.commands {
        encode_tab(writer, *tab, entries)?;
    }
    if wrapped {
        writer
            .write(WriteEvent::end_element())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn encode_tab(writer: &mut XmlWriter, tab: RibbonTab, entries: &[Entry]) -> Result<(), String> {
    let id = TABS
        .iter()
        .find_map(|&(known, id)| (known == tab).then_some(id))
        .ok_or_else(|| format!("ribbon tab {tab:?}: expected a known ribbon target"))?;
    writer
        .write(WriteEvent::start_element("tab").attr("id", id))
        .map_err(|e| e.to_string())?;
    for entry in entries {
        encode_command(writer, entry)?;
    }
    writer
        .write(WriteEvent::end_element())
        .map_err(|e| e.to_string())
}

fn encode_command(writer: &mut XmlWriter, entry: &Entry) -> Result<(), String> {
    let flag = |b: bool| if b { "true" } else { "false" };
    writer
        .write(
            WriteEvent::start_element("command")
                .attr("id", entry.command.id())
                .attr("large", flag(entry.large))
                .attr("text", flag(entry.text))
                .attr("expanded", flag(entry.expanded)),
        )
        .map_err(|e| e.to_string())?;
    writer
        .write(WriteEvent::end_element())
        .map_err(|e| e.to_string())
}

fn encode_builtins(writer: &mut XmlWriter, settings: &SettingsDocument) -> Result<(), String> {
    for (element, ids) in [
        ("expanded-builtin", &settings.expanded_builtins),
        ("ungrouped-builtin", &settings.ungrouped_builtins),
        ("large-builtin", &settings.large_builtins),
    ] {
        for id in ids {
            validate_builtin_id(id)?;
            writer
                .write(WriteEvent::start_element(element).attr("id", id))
                .map_err(|e| e.to_string())?;
            writer
                .write(WriteEvent::end_element())
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn encode_interface_sections(
    writer: &mut XmlWriter,
    interface: Option<&Sections>,
) -> Result<(), String> {
    let Some(interface) = interface else {
        return Ok(());
    };
    for (name, value) in SECTIONS.into_iter().zip(interface) {
        let state = value.to_string();
        writer
            .write(WriteEvent::start_element(name).attr("state", &state))
            .map_err(|e| e.to_string())?;
        writer
            .write(WriteEvent::end_element())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub(super) fn decode(bytes: &[u8]) -> Result<SettingsDocument, String> {
    let source = std::str::from_utf8(bytes)
        .map_err(|error| format!("settings bytes: expected UTF-8 XML: {error}"))?;
    if source.to_ascii_lowercase().contains("<!doctype") {
        return Err("XML document type: expected settings without a document type".into());
    }
    let mut decoder = SettingsDecoder::default();
    for event in xml::EventReader::from_str(source) {
        decoder.event(event.map_err(|e| format!("settings XML: expected valid XML: {e}"))?)?;
    }
    decoder.finish()
}
#[derive(Default)]
struct SettingsDecoder {
    settings: RibbonSettings,
    expanded_builtins: BTreeSet<String>,
    ungrouped_builtins: BTreeSet<String>,
    large_builtins: BTreeSet<String>,
    path: Vec<String>,
    current: Option<RibbonTab>,
    root: bool,
    version: u8,
    appearance: RibbonAppearance,
    export_sections: BTreeSet<String>,
}
impl SettingsDecoder {
    fn finish(self) -> Result<SettingsDocument, String> {
        if !self.root || !self.path.is_empty() {
            return Err("XML document: expected one complete ribbon-customization root".into());
        }
        Ok(SettingsDocument {
            commands: self.settings,
            expanded_builtins: self.expanded_builtins,
            ungrouped_builtins: self.ungrouped_builtins,
            large_builtins: self.large_builtins,
            appearance: self.appearance,
        })
    }

    fn event(&mut self, event: XmlEvent) -> Result<(), String> {
        match event {
            XmlEvent::StartElement {
                name, attributes, ..
            } => self.start_attrs(name.local_name, &attributes),
            XmlEvent::EndElement { .. } => self.end_element(),
            XmlEvent::Characters(text) if !text.trim().is_empty() => {
                Err(format!("XML text {text:?}: expected no text content"))
            }
            XmlEvent::StartDocument { .. }
            | XmlEvent::EndDocument
            | XmlEvent::Whitespace(_)
            | XmlEvent::Characters(_)
            | XmlEvent::Comment(_) => Ok(()),
            other => Err(format!(
                "XML event {other:?}: expected ribbon settings elements"
            )),
        }
    }

    fn start_attrs(
        &mut self,
        name: String,
        attributes: &[xml::attribute::OwnedAttribute],
    ) -> Result<(), String> {
        let attrs: Vec<_> = attributes
            .iter()
            .map(|a| (a.name.local_name.as_str(), a.value.as_str()))
            .collect();
        self.start(name, &attrs)
    }

    fn end_element(&mut self) -> Result<(), String> {
        self.path.pop();
        if self.path.len() == 1 {
            self.current = None;
        }
        Ok(())
    }
    fn start(&mut self, tag: String, attrs: &[(&str, &str)]) -> Result<(), String> {
        let path: Vec<&str> = self.path.iter().map(String::as_str).collect();
        match (path.as_slice(), tag.as_str()) {
            ([], "ribbon-customization") if !self.root => self.root_element(attrs)?,
            (["ribbon-customization"], child) => self.start_root_child(child, attrs)?,
            (["ribbon-customization", "custom-panels"], "tab") => self.tab(attrs)?,
            (["ribbon-customization", "tab"], "command")
            | (["ribbon-customization", "custom-panels", "tab"], "command") => {
                self.command(attrs)?;
            }
            _ => {
                return Err(format!(
                    "XML element {tag:?}: expected version 1 through 8 ribbon settings"
                ));
            }
        }
        self.path.push(tag);
        Ok(())
    }

    fn start_root_child(&mut self, tag: &str, attrs: &[(&str, &str)]) -> Result<(), String> {
        match tag {
            "tab" if self.version < 8 => self.tab(attrs),
            "custom-panels" if self.version == 8 => self.start_custom_panels(attrs),
            s if self.version == 8 && SECTIONS.contains(&s) => self.export_section(s, attrs),
            "expanded-builtin" if self.version >= 3 => self.builtin(attrs),
            "ungrouped-builtin" if self.version >= 5 => {
                insert_unique_builtin(&mut self.ungrouped_builtins, attrs, "group", "group state")
            }
            "large-builtin" if self.version >= 6 => {
                insert_unique_builtin(&mut self.large_builtins, attrs, "size", "size")
            }
            _ => Err(format!(
                "XML element {tag:?}: expected version 1 through 8 ribbon settings"
            )),
        }
    }

    fn start_custom_panels(&mut self, attrs: &[(&str, &str)]) -> Result<(), String> {
        if !attrs.is_empty() || !self.export_sections.insert("custom-panels".into()) {
            return Err("custom-panels: expected one section without attributes".into());
        }
        Ok(())
    }
    fn root_element(&mut self, attrs: &[(&str, &str)]) -> Result<(), String> {
        let version = attrs.iter().find(|(n, _)| *n == "version").map(|(_, v)| *v);
        self.version = version
            .and_then(|v| v.parse::<u8>().ok())
            .filter(|v| (1..=8).contains(v))
            .ok_or_else(|| format!("ribbon version {version:?}: expected 1 through 8"))?;
        let count = if self.version >= 4 { 2 } else { 1 };
        attribute(attrs, "version", count)?;
        if self.version >= 4 {
            self.appearance = RibbonAppearance::from_id(attribute(attrs, "appearance", count)?)?;
        }
        self.root = true;
        Ok(())
    }
    fn export_section(&mut self, section: &str, attrs: &[(&str, &str)]) -> Result<(), String> {
        let raw = attribute(attrs, "state", 1)?;
        let payload = serde_json::from_str::<serde_json::Value>(raw).map_err(|error| {
            format!("{section}: expected an interface settings object: {error}")
        })?;
        if !payload.is_object() || !self.export_sections.insert(section.to_owned()) {
            return Err(format!("{section}: expected one interface settings object"));
        }
        Ok(())
    }
    fn builtin(&mut self, attrs: &[(&str, &str)]) -> Result<(), String> {
        let id = attribute(attrs, "id", 1)?;
        validate_builtin_id(id)?;
        if !self.expanded_builtins.insert(id.to_owned()) {
            return Err(format!(
                "built-in command {id:?}: expected a unique placement"
            ));
        }
        Ok(())
    }
    fn tab(&mut self, attrs: &[(&str, &str)]) -> Result<(), String> {
        let id = attribute(attrs, "id", 1)?;
        let tab = TABS
            .iter()
            .find(|(_, value)| *value == id)
            .map(|(tab, _)| *tab)
            .ok_or_else(|| format!("ribbon target {id:?}: expected a known ribbon tab"))?;
        if tab == RibbonTab::Assemble && self.version < 7 {
            return Err("assembly design ribbon settings require version 7".into());
        }
        if self.settings.insert(tab, Vec::new()).is_some() {
            return Err(format!("ribbon target {id:?}: expected a single tab entry"));
        }
        self.current = Some(tab);
        Ok(())
    }
    fn command(&mut self, attrs: &[(&str, &str)]) -> Result<(), String> {
        let entry = decode_entry(attrs, self.version)?;
        let tab = self.current.ok_or("command: expected a parent tab")?;
        let rows = self
            .settings
            .get_mut(&tab)
            .ok_or("command: expected a known tab")?;
        if entry.command != Command::Separator
            && rows.iter().any(|row| row.command == entry.command)
        {
            return Err(format!(
                "command {:?}: expected a unique command per tab",
                entry.command.label()
            ));
        }
        rows.push(entry);
        Ok(())
    }
}
fn attribute<'a>(attrs: &[(&'a str, &'a str)], key: &str, count: usize) -> Result<&'a str, String> {
    if attrs.len() != count {
        return Err(format!(
            "XML attributes {attrs:?}: expected {count} known attributes"
        ));
    }
    attrs
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| *value)
        .ok_or_else(|| format!("XML attributes {attrs:?}: expected {key:?}"))
}
fn decode_entry(attrs: &[(&str, &str)], version: u8) -> Result<Entry, String> {
    let count = if version == 1 { 3 } else { 4 };
    let name = attribute(attrs, "id", count)?;
    let command = from_xml_id(name)
        .ok_or_else(|| format!("ribbon command {name:?}: expected a known command"))?;
    let flag = |key| {
        attribute(attrs, key, count)?
            .parse::<bool>()
            .map_err(|_| format!("{key} in {attrs:?}: expected true or false"))
    };
    Ok(Entry {
        command,
        large: flag("large")?,
        text: flag("text")?,
        expanded: version >= 2 && flag("expanded")?,
    })
}

fn validate_builtin_id(id: &str) -> Result<(), String> {
    let parts: Vec<_> = id.split('.').collect();
    if parts.len() == 4
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.len() <= 64
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        })
    {
        return Ok(());
    }
    Err(format!(
        "built-in command id {id:?}: expected four dot-separated lowercase identifiers"
    ))
}

fn insert_unique_builtin(
    target: &mut BTreeSet<String>,
    attrs: &[(&str, &str)],
    kind: &str,
    expected: &str,
) -> Result<(), String> {
    let id = attribute(attrs, "id", 1)?;
    validate_builtin_id(id)?;
    if !target.insert(id.to_owned()) {
        return Err(format!(
            "built-in {kind} {id:?}: expected a unique {expected}"
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "settings_xml_tests.rs"]
mod tests;
