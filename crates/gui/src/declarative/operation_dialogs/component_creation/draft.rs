// SPDX-License-Identifier: GPL-2.0-only
//! The values in the Create In-Place Component window before OK.

use super::types::{
    GuiComponentCreation, GuiComponentSource, GuiComponentTemplate, GuiNewComponent,
};
use crate::{GuiProjectTemplate, GuiTemplateFolder, GuiTemplateKind, GuiTemplateUnits};
use oblikovati_api::types::{BOM_NORMAL, BOMStructure};

const METRIC: GuiTemplateFolder = GuiTemplateFolder::Units(GuiTemplateUnits::Metric);

#[derive(Default)]
pub(super) struct ComponentDraft {
    pub(super) request: u64,
    taken_names: Vec<String>,
    pub(super) name: String,
    /// The name of the component with a file, while the component is virtual.
    file_name: String,
    /// The name of the part, while the template is an assembly.
    part_name: String,
    pub(super) templates: Vec<GuiComponentTemplate>,
    template: usize,
    pub(super) location: String,
    pub(super) structure: BOMStructure,
    pub(super) is_virtual: bool,
    pub(super) constrain: bool,
    /// The next frame selects the whole name, thus typed text replaces it.
    pub(super) select_name: bool,
}

impl ComponentDraft {
    pub(super) fn new(open: &GuiComponentCreation, files: &[GuiProjectTemplate]) -> Self {
        let templates = GuiComponentTemplate::offered(files);
        let mut draft = Self {
            request: open.request,
            taken_names: open.taken_names.clone(),
            template: standard_part(&templates),
            templates,
            location: open.location.clone(),
            structure: BOM_NORMAL,
            constrain: open.constrain_to_plane,
            select_name: true,
            ..Self::default()
        };
        draft.name = draft.unused_name("Part");
        draft
    }

    pub(super) fn template(&self) -> Option<&GuiComponentTemplate> {
        self.templates.get(self.template)
    }

    pub(super) fn template_index(&self) -> usize {
        self.template
    }

    fn makes_assembly(&self) -> bool {
        self.template()
            .is_some_and(GuiComponentTemplate::is_assembly)
    }

    /// A virtual component and a subassembly have no sketch plane.
    pub(super) fn takes_plane_option(&self) -> bool {
        !self.is_virtual && !self.makes_assembly()
    }

    pub(super) fn set_virtual(&mut self, is_virtual: bool) {
        self.is_virtual = is_virtual;
        self.select_name = true;
        self.name = if is_virtual {
            self.file_name = std::mem::take(&mut self.name);
            self.unused_name("Component")
        } else {
            std::mem::take(&mut self.file_name)
        };
    }

    /// A part and an assembly have different proposed names. The structure of a part has no
    /// meaning for an assembly, thus it goes back to Normal.
    pub(super) fn choose_template(&mut self, index: usize) {
        let was_assembly = self.makes_assembly();
        self.template = index;
        let is_assembly = self.makes_assembly();
        if was_assembly == is_assembly {
            return;
        }
        self.select_name = true;
        self.structure = BOM_NORMAL;
        self.name = if is_assembly {
            self.part_name = std::mem::take(&mut self.name);
            self.unused_name("Assembly")
        } else {
            std::mem::take(&mut self.part_name)
        };
    }

    /// The component that OK asks for; none when the name is empty.
    pub(super) fn component(&self) -> Option<GuiNewComponent> {
        let name = self.name.trim();
        if name.is_empty() {
            return None;
        }
        Some(GuiNewComponent {
            name: name.to_owned(),
            structure: self.structure.clone(),
            source: self.source()?,
        })
    }

    fn source(&self) -> Option<GuiComponentSource> {
        if self.is_virtual {
            return Some(GuiComponentSource::Virtual);
        }
        Some(GuiComponentSource::File {
            template: self.template()?.clone(),
            location: self.location.trim().to_owned(),
            constrain_to_plane: self.constrain && self.takes_plane_option(),
        })
    }

    /// `Part1`, or the next number that no component and no document has.
    fn unused_name(&self, prefix: &str) -> String {
        let is_free = |name: &String| {
            let mut taken = self.taken_names.iter();
            taken.all(|other| !component_of(other).eq_ignore_ascii_case(name))
        };
        let names = (1_u32..).map(|number| format!("{prefix}{number}"));
        names
            .into_iter()
            .find(is_free)
            .unwrap_or_else(|| prefix.to_owned())
    }
}

/// `Part1` for the component `Part1:2`.
fn component_of(name: &str) -> &str {
    name.rsplit_once(':')
        .map_or(name, |(component, _)| component)
}

/// The standard metric part, or a different part.
fn standard_part(templates: &[GuiComponentTemplate]) -> usize {
    let is_part = |it: &&GuiComponentTemplate| it.kind == GuiTemplateKind::Part;
    let is_standard = |it: &GuiComponentTemplate| it.folder == METRIC && it.title.contains("(mm)");
    let parts = || templates.iter().filter(is_part);
    let wanted = parts()
        .find(|it| is_standard(it))
        .or_else(|| parts().next());
    templates
        .iter()
        .position(|it| Some(it) == wanted)
        .unwrap_or(0)
}
