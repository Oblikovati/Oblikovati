// SPDX-License-Identifier: GPL-2.0-only
//! The window with one check box for each object.

use super::{
    COMMAND,
    objects::{CATEGORIES, ExportObject},
};
use crate::document_editor::{DocumentEditor, EditorValues};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};

const SORT: &str = "sort";
const ORDERS: [&str; 3] = [
    "Default",
    "Alphabetical Ascending",
    "Alphabetical Descending",
];

pub(super) struct ExportObjects {
    objects: Vec<ExportObject>,
    order: &'static str,
}

impl ExportObjects {
    pub(super) fn new(objects: Vec<ExportObject>) -> Self {
        let order = ORDERS[0];
        Self { objects, order }
    }

    fn sorted(&self, start: &str) -> Vec<&ExportObject> {
        let objects = self.objects.iter();
        let mut objects: Vec<_> = objects.filter(|it| it.key.starts_with(start)).collect();
        if self.order != ORDERS[0] {
            objects.sort_by_key(|it| it.name.to_lowercase());
        }
        if self.order == ORDERS[2] {
            objects.reverse();
        }
        objects
    }

    fn sort_section(&self) -> PanelSection {
        PanelSection {
            id: "order".into(),
            title: "Order".into(),
            collapsed: false,
            controls: vec![PanelControlSpec::EnumChoice {
                id: SORT.into(),
                label: "Sort".into(),
                options: ORDERS.map(String::from).to_vec(),
                selected: self.order.into(),
                radio: true,
            }],
        }
    }

    fn category_section(&self, title: &str, start: &str) -> Option<PanelSection> {
        let objects = self.sorted(start).into_iter();
        let controls = objects.map(|object| PanelControlSpec::Toggle {
            id: object.key.clone(),
            label: object.name.clone(),
            checked: object.exported,
        });
        let controls: Vec<_> = controls.collect();
        (!controls.is_empty()).then(|| PanelSection {
            id: start.into(),
            title: title.into(),
            collapsed: false,
            controls,
        })
    }
}

impl DocumentEditor for ExportObjects {
    const COMMAND: &'static str = COMMAND;
    const NAME: &'static str = "Export Objects";
    const PROMPT: &'static str = "Select the objects that a derived part gets from this part";
    const DONE: &'static str = "Stored the export status of the objects";

    fn panel(&self) -> PropertyPanelSpec {
        let mut spec = PropertyPanelSpec::new(COMMAND, Self::NAME);
        spec.actions.can_apply = false;
        spec.sections = vec![self.sort_section()];
        let categories = CATEGORIES.iter();
        let categories =
            categories.filter_map(|(title, start, _)| self.category_section(title, start));
        spec.sections.extend(categories);
        spec
    }

    fn edit(&mut self, field: &str, value: PanelValue) -> Result<(), String> {
        match value {
            PanelValue::Choice(name) if field == SORT => {
                let order = ORDERS.into_iter().find(|order| *order == name);
                let expected = || format!("sort {name:?}: expected one of {ORDERS:?}");
                self.order = order.ok_or_else(expected)?;
            }
            PanelValue::Toggle(exported) => {
                let object = self.objects.iter_mut().find(|it| it.key == field);
                let expected = || format!("object {field:?}: expected an object of the part");
                object.ok_or_else(expected)?.exported = exported;
            }
            other => return Err(format!("field {field:?}: unexpected value {other:?}")),
        }
        Ok(())
    }

    fn values(&self) -> EditorValues {
        let objects = self.objects.iter();
        objects
            .map(|it| (it.key.clone(), PanelValue::Toggle(it.exported)))
            .collect()
    }
}
