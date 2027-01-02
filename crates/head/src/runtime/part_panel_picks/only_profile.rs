// SPDX-License-Identifier: GPL-2.0-only
//! The only profile of a part goes into a new panel without a click (#4405).

use super::{DesktopRuntime, SelectorField, selector_fields};
use oblikovati_command_core::SelectorKind;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A new panel starts with the selected items, and then with the only profile.
    pub(in crate::runtime) fn fill_new_panel(&mut self) {
        self.use_selection_in_panel();
        self.take_only_profile();
    }

    /// Give the only closed profile of the visible sketches to a field that needs one profile. An
    /// open sketch can still change, thus its panel waits for the end of the sketch.
    fn take_only_profile(&mut self) {
        let Some(field) = self.empty_profile_field() else {
            return;
        };
        if self.active_sketch().is_some() {
            return;
        }
        let Ok(Some(profile)) = self.workspace.only_profile() else {
            return;
        };
        let is_refused = self
            .refused_pick(&field, std::slice::from_ref(&profile), &[])
            .is_some();
        if !is_refused && self.store_items(&field.id, vec![profile.clone()]).is_ok() {
            self.frame.own_profile = Some(profile);
        }
    }

    fn empty_profile_field(&self) -> Option<SelectorField> {
        let spec = self.shell.property_panel().active_spec()?;
        let mut fields = selector_fields(spec).into_iter();
        fields.find(|field| {
            field.kind == SelectorKind::Profile && field.least == 1 && field.count == 0
        })
    }

    /// Select the group, or remove it when all of it is selected already. A click on the profile
    /// that the panel took without a click keeps it: the user selects it, and does not remove it.
    pub(super) fn put_group(
        &mut self,
        items: &mut Vec<String>,
        group: Vec<String>,
        most: Option<usize>,
    ) -> &'static str {
        let own = self.frame.own_profile.take();
        if own.is_some_and(|own| group == [own.as_str()] && items.contains(&own)) {
            return "selected";
        }
        toggle_item_group(items, group, most)
    }
}

fn toggle_item_group(
    items: &mut Vec<String>,
    group: Vec<String>,
    most: Option<usize>,
) -> &'static str {
    let all_present = group.iter().all(|item| items.contains(item));
    items.retain(|item| !group.contains(item));
    if all_present {
        return "removed";
    }
    // A full selector takes the new items in place of its newest ones.
    items.truncate(most.unwrap_or(usize::MAX).saturating_sub(group.len()));
    items.extend(group);
    "selected"
}

#[cfg(test)]
#[path = "only_profile_tests.rs"]
mod tests;
