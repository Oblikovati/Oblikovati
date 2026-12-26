// SPDX-License-Identifier: GPL-2.0-only
//! The text that a person types in an add-in panel (#4411).

use crate::icons::raster::SvgPicture;
use oblikovati_command_core::AddInControlId;
use std::collections::BTreeMap;

struct Draft {
    /// The value that the add-in declared when the draft started.
    declared: String,
    text: String,
}

type Drawn = Result<SvgPicture, String>;

/// The drafts of all text fields. ImGui needs one text buffer that stays between frames.
#[derive(Default)]
pub(super) struct TextDrafts {
    drafts: BTreeMap<AddInControlId, Draft>,
    /// The last diagram of each canvas and its source. It is too slow to draw it for each frame.
    pictures: BTreeMap<AddInControlId, (String, Drawn)>,
    /// The field that the person uses now; a schematic marks its part of the drawing.
    pub focused: Option<AddInControlId>,
}

impl TextDrafts {
    /// The draft of one field. A new value of the add-in replaces the draft; the echo of the own
    /// edit does not, thus typing stays stable.
    pub(super) fn text(&mut self, at: &AddInControlId, declared: &str) -> &mut String {
        let draft = self.drafts.entry(at.clone()).or_insert_with(|| Draft {
            declared: declared.to_owned(),
            text: declared.to_owned(),
        });
        if draft.declared != declared {
            draft.declared = declared.to_owned();
            draft.text = declared.to_owned();
        }
        &mut draft.text
    }

    /// The picture of the diagram `svg`, drawn again only when the add-in changes it.
    pub(super) fn picture(
        &mut self,
        at: &AddInControlId,
        svg: &str,
        draw: impl FnOnce(&str) -> Drawn,
    ) -> &Drawn {
        self.pictures
            .retain(|known, (source, _)| known != at || source == svg);
        let drawn = || (svg.to_owned(), draw(svg));
        &self.pictures.entry(at.clone()).or_insert_with(drawn).1
    }

    /// Forget the drafts of the panels that are gone, thus a new panel starts with its own values.
    pub(super) fn keep_panels(&mut self, open: impl Fn(&str) -> bool) {
        self.drafts.retain(|at, _| open(&at.panel));
        self.pictures.retain(|at, _| open(&at.panel));
        self.focused.take_if(|at| !open(&at.panel));
    }
}
