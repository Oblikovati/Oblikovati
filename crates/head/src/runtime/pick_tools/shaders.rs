// SPDX-License-Identifier: GPL-2.0-only
//! Pick by Shader: one hit takes each body that shows the appearance of the clicked one (#4405).

use super::{BodyKind, bodies::body_item};
use crate::runtime::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The bodies with an appearance of the `hit` items. Bodies without one belong together. A
    /// locked layer gives nothing.
    pub(super) fn with_same_shader(&mut self, hit: Vec<String>) -> Result<Vec<String>, String> {
        let mut bodies = self.bodies_of(BodyKind::Shader)?;
        self.leave_out_locked_layers(&mut bodies);
        let shader = |key: &str| {
            let [_, shown] = self.workspace.body_appearance_ids(key);
            shown.map(str::to_owned)
        };
        let is_hit = |item: &String| hit.contains(item);
        let all = bodies.iter().map(|it| (body_item(it), shader(&it.key)));
        let all: Vec<_> = all.collect();
        let wanted: Vec<_> = all.iter().filter(|(item, _)| is_hit(item)).collect();
        let same = |own: &Option<String>| wanted.iter().any(|(_, shader)| shader == own);
        let found = all.iter().filter(|(_, own)| same(own));
        Ok(found.map(|(item, _)| item.clone()).collect())
    }
}
