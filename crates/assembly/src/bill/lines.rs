// SPDX-License-Identifier: GPL-2.0-only
//! The components of each view, with the quantity of each and its place in the structure.

use oblikovati_command_core::BillComponent;

/// One line of a view, with the lines of its own components.
#[derive(Clone, Debug)]
pub(crate) struct Line<'a> {
    pub(crate) component: &'a BillComponent,
    pub(crate) quantity: usize,
    /// The keys of the lines above and of this line.
    pub(crate) key: String,
    pub(crate) children: Vec<Line<'a>>,
}

/// Only a normal or phantom subassembly shows its components; a purchased or inseparable one is
/// one item.
fn is_open(component: &BillComponent) -> bool {
    let shows = matches!(component.structure.as_str(), "Normal" | "Phantom");
    shows && component.is_assembly
}

/// All components of the first level, also the ones that no other view counts.
pub(super) fn model_data(components: &[BillComponent]) -> Vec<Line<'_>> {
    grouped(components.iter(), "")
}

/// The components of each level; those of a phantom subassembly are in the level above it.
pub(crate) fn structured(components: &[BillComponent]) -> Vec<Line<'_>> {
    level(components, "")
}

fn level<'a>(components: &'a [BillComponent], above: &str) -> Vec<Line<'a>> {
    let mut counted = Vec::new();
    promote(components, &mut counted);
    let mut lines = grouped(counted.into_iter(), above);
    for line in &mut lines {
        if is_open(line.component) {
            line.children = level(&line.component.children, &line.key);
        }
    }
    lines
}

fn promote<'a>(components: &'a [BillComponent], counted: &mut Vec<&'a BillComponent>) {
    for component in components {
        match component.structure.as_str() {
            "Reference" => {}
            "Phantom" if component.is_assembly => promote(&component.children, counted),
            _ => counted.push(component),
        }
    }
}

/// Each part one time, with its quantity in the complete assembly.
pub(crate) fn parts_only(components: &[BillComponent]) -> Vec<Line<'_>> {
    let mut counted = Vec::new();
    collect_parts(components, &mut counted);
    grouped(counted.into_iter(), "")
}

fn collect_parts<'a>(components: &'a [BillComponent], counted: &mut Vec<&'a BillComponent>) {
    for component in components {
        if component.structure == "Reference" {
            continue;
        }
        match is_open(component) {
            true => collect_parts(&component.children, counted),
            false => counted.push(component),
        }
    }
}

/// One line for each document and structure, in the order of the first placement.
fn grouped<'a>(components: impl Iterator<Item = &'a BillComponent>, above: &str) -> Vec<Line<'a>> {
    let mut lines: Vec<Line<'a>> = Vec::new();
    let mut known = std::collections::HashMap::new();
    for component in components {
        let same = (component.key.as_str(), component.structure.as_str());
        let index = *known.entry(same).or_insert(lines.len());
        if let Some(line) = lines.get_mut(index) {
            line.quantity += 1;
            continue;
        }
        lines.push(Line {
            component,
            quantity: 1,
            key: line_key(above, component),
            children: Vec::new(),
        });
    }
    lines
}

/// A normal component is the usual case, thus only another structure is in the key.
fn line_key(above: &str, component: &BillComponent) -> String {
    let mut key = component.key.clone();
    if component.structure != "Normal" {
        key = format!("{key} ({})", component.structure);
    }
    match above {
        "" => key,
        above => format!("{above} | {key}"),
    }
}
