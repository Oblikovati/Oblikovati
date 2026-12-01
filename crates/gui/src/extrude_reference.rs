// SPDX-License-Identifier: GPL-2.0-only
use crate::{GuiExtrudeEndCondition, GuiExtrudeReferenceExtent};
use imgui::{StyleColor, Ui};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum ExtentMode {
    #[default]
    Distance,
    DistanceFromPlane,
    ThroughAll,
    UpToNext,
    ToFace,
    OffsetFromSurface,
    UpToVertex,
    UpToBody,
    FromTo,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum SecondMode {
    #[default]
    Blind,
    ThroughAll,
    UpToNext,
    UpToSurface,
    OffsetFromSurface,
    UpToVertex,
    UpToBody,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    From,
    To,
    To2,
}

pub(super) struct ReferenceDraft {
    mode: ExtentMode,
    from: Option<String>,
    to: Option<String>,
    offset: String,
    reverse_offset: bool,
    vertex: String,
    body: Option<String>,
    second_enabled: bool,
    second_mode: SecondMode,
    second_distance: String,
    second_to: Option<String>,
    second_offset: String,
    second_reverse_offset: bool,
    second_vertex: String,
    second_body: Option<String>,
    active: Option<Slot>,
    changed_by_pick: bool,
}

impl Default for ReferenceDraft {
    fn default() -> Self {
        Self {
            mode: ExtentMode::Distance,
            from: None,
            to: None,
            offset: "5 mm".into(),
            reverse_offset: false,
            vertex: "0, 0, 10".into(),
            body: None,
            second_enabled: false,
            second_mode: SecondMode::Blind,
            second_distance: "5 mm".into(),
            second_to: None,
            second_offset: "5 mm".into(),
            second_reverse_offset: false,
            second_vertex: "0, 0, -10".into(),
            second_body: None,
            active: None,
            changed_by_pick: false,
        }
    }
}

impl ReferenceDraft {
    pub(super) fn numeric(&self) -> bool {
        !self.second_enabled
            && matches!(
                self.mode,
                ExtentMode::Distance | ExtentMode::DistanceFromPlane
            )
    }

    pub(super) fn needs_start_plane(&self) -> bool {
        self.mode == ExtentMode::DistanceFromPlane
    }

    pub(super) fn through_all(&self) -> bool {
        !self.second_enabled && self.mode == ExtentMode::ThroughAll
    }

    pub(super) fn request(&self, distance: &str) -> Option<GuiExtrudeReferenceExtent> {
        let wants_directional = self.second_enabled
            || matches!(
                self.mode,
                ExtentMode::UpToNext
                    | ExtentMode::OffsetFromSurface
                    | ExtentMode::UpToVertex
                    | ExtentMode::UpToBody
            );
        if wants_directional {
            let first = self.first_condition(distance)?;
            let second = if self.second_enabled {
                Some(self.second_condition()?)
            } else {
                None
            };
            return Some(GuiExtrudeReferenceExtent::Directional { first, second });
        }
        match self.mode {
            ExtentMode::Distance => None,
            ExtentMode::DistanceFromPlane => Some(GuiExtrudeReferenceExtent::DistanceFromPlane {
                from: self.from.clone()?,
            }),
            ExtentMode::ThroughAll => Some(GuiExtrudeReferenceExtent::ThroughAll),
            ExtentMode::ToFace => Some(GuiExtrudeReferenceExtent::ToFace {
                to: self.to.clone()?,
            }),
            ExtentMode::FromTo => Some(GuiExtrudeReferenceExtent::FromTo {
                from: self.from.clone()?,
                to: self.to.clone()?,
            }),
            _ => None,
        }
    }

    fn first_condition(&self, distance: &str) -> Option<GuiExtrudeEndCondition> {
        match self.mode {
            ExtentMode::Distance | ExtentMode::DistanceFromPlane => (!distance.trim().is_empty())
                .then(|| GuiExtrudeEndCondition::Blind {
                    distance: distance.to_owned(),
                }),
            ExtentMode::ThroughAll => Some(GuiExtrudeEndCondition::ThroughAll),
            ExtentMode::UpToNext => Some(GuiExtrudeEndCondition::UpToNext),
            ExtentMode::ToFace | ExtentMode::FromTo => Some(GuiExtrudeEndCondition::UpToSurface {
                target: self.to.clone()?,
            }),
            ExtentMode::OffsetFromSurface => (!self.offset.trim().is_empty()).then(|| {
                Some(GuiExtrudeEndCondition::OffsetFromSurface {
                    target: self.to.clone()?,
                    offset: self.offset.clone(),
                    reverse_offset: self.reverse_offset,
                })
            })?,
            ExtentMode::UpToVertex => {
                (!self.vertex.trim().is_empty()).then(|| GuiExtrudeEndCondition::UpToVertex {
                    point: self.vertex.clone(),
                })
            }
            ExtentMode::UpToBody => Some(GuiExtrudeEndCondition::UpToBody {
                target: self.body.clone(),
            }),
        }
    }

    fn second_condition(&self) -> Option<GuiExtrudeEndCondition> {
        match self.second_mode {
            SecondMode::Blind => {
                (!self.second_distance.trim().is_empty()).then(|| GuiExtrudeEndCondition::Blind {
                    distance: self.second_distance.clone(),
                })
            }
            SecondMode::ThroughAll => Some(GuiExtrudeEndCondition::ThroughAll),
            SecondMode::UpToNext => Some(GuiExtrudeEndCondition::UpToNext),
            SecondMode::UpToSurface => Some(GuiExtrudeEndCondition::UpToSurface {
                target: self.second_to.clone()?,
            }),
            SecondMode::OffsetFromSurface => {
                (!self.second_offset.trim().is_empty()).then(|| {
                    Some(GuiExtrudeEndCondition::OffsetFromSurface {
                        target: self.second_to.clone()?,
                        offset: self.second_offset.clone(),
                        reverse_offset: self.second_reverse_offset,
                    })
                })?
            }
            SecondMode::UpToVertex => (!self.second_vertex.trim().is_empty()).then(|| {
                GuiExtrudeEndCondition::UpToVertex {
                    point: self.second_vertex.clone(),
                }
            }),
            SecondMode::UpToBody => Some(GuiExtrudeEndCondition::UpToBody {
                target: self.second_body.clone(),
            }),
        }
    }

    pub(super) fn clear_picks(&mut self) {
        self.from = None;
        self.to = None;
        self.second_to = None;
        self.active = None;
        self.changed_by_pick = false;
    }

    pub(super) fn awaits_pick(&self) -> bool {
        self.active.is_some()
    }

    pub(super) fn pick(&mut self, face: String) {
        let Some(slot) = self.active.take() else {
            return;
        };
        let target = match slot {
            Slot::From => &mut self.from,
            Slot::To => &mut self.to,
            Slot::To2 => &mut self.second_to,
        };
        self.changed_by_pick |= target.as_ref() != Some(&face);
        *target = Some(face);
    }

    pub(super) fn draw(&mut self, ui: &Ui, through_all_available: bool) -> bool {
        let before = (self.mode, self.second_enabled, self.second_mode);
        let mut edited = false;
        self.draw_extent_modes(ui, through_all_available);
        if matches!(
            self.mode,
            ExtentMode::DistanceFromPlane | ExtentMode::FromTo
        ) {
            self.draw_target(ui, Slot::From);
        }
        if matches!(
            self.mode,
            ExtentMode::ToFace | ExtentMode::FromTo | ExtentMode::OffsetFromSurface
        ) {
            self.draw_target(ui, Slot::To);
        }
        if self.mode == ExtentMode::OffsetFromSurface {
            crate::theme::property_label(ui, "Offset");
            edited |= ui.input_text("##extrude-offset1", &mut self.offset).build();
            edited |= ui.checkbox("Reverse offset", &mut self.reverse_offset);
        }
        if self.mode == ExtentMode::UpToVertex {
            crate::theme::property_label(ui, "Vertex");
            edited |= ui
                .input_text("##extrude-vertex1", &mut self.vertex)
                .hint("x, y, z")
                .build();
        }
        if self.mode != ExtentMode::FromTo {
            edited |= ui.checkbox("Direction 2", &mut self.second_enabled);
            if self.second_enabled {
                edited |= self.draw_direction_two(ui, through_all_available);
            }
        } else {
            self.second_enabled = false;
        }
        std::mem::take(&mut self.changed_by_pick)
            || edited
            || (self.mode, self.second_enabled, self.second_mode) != before
    }

    fn draw_extent_modes(&mut self, ui: &Ui, through_all_available: bool) {
        crate::theme::property_label(ui, "From");
        let from = match self.mode {
            ExtentMode::DistanceFromPlane => 1,
            ExtentMode::FromTo => 2,
            _ => 0,
        };
        match extent_combo(
            ui,
            "##extrude-start",
            from,
            ["Sketch Plane", "Reference Plane", "From / To"],
            [true; 3],
        ) {
            Some(0) => self.set_mode(ExtentMode::Distance),
            Some(1) => self.set_mode(ExtentMode::DistanceFromPlane),
            Some(2) => self.set_mode(ExtentMode::FromTo),
            _ => {}
        }

        crate::theme::property_label(ui, "Termination");
        let to = match self.mode {
            ExtentMode::Distance | ExtentMode::DistanceFromPlane => 0,
            ExtentMode::ToFace | ExtentMode::FromTo => 1,
            ExtentMode::ThroughAll => 2,
            ExtentMode::UpToNext => 3,
            ExtentMode::OffsetFromSurface => 4,
            ExtentMode::UpToVertex => 5,
            ExtentMode::UpToBody => 6,
        };
        match extent_combo(
            ui,
            "##extrude-termination",
            to,
            [
                "Distance",
                "To Face",
                "Through All",
                "Up to Next",
                "Offset from Surface",
                "Up to Vertex",
                "Up to Body",
            ],
            [true, true, through_all_available, true, true, true, true],
        ) {
            Some(0) if self.mode == ExtentMode::FromTo => {
                self.set_mode(ExtentMode::DistanceFromPlane)
            }
            Some(0) => self.set_mode(ExtentMode::Distance),
            Some(1) if self.mode == ExtentMode::DistanceFromPlane => {
                self.set_mode(ExtentMode::FromTo)
            }
            Some(1) => self.set_mode(ExtentMode::ToFace),
            Some(2) => self.set_mode(ExtentMode::ThroughAll),
            Some(3) => self.set_mode(ExtentMode::UpToNext),
            Some(4) => self.set_mode(ExtentMode::OffsetFromSurface),
            Some(5) => self.set_mode(ExtentMode::UpToVertex),
            Some(6) => self.set_mode(ExtentMode::UpToBody),
            _ => {}
        }
    }

    fn draw_direction_two(&mut self, ui: &Ui, through_all_available: bool) -> bool {
        let mut edited = false;
        crate::theme::property_label(ui, "Termination 2");
        let sel = match self.second_mode {
            SecondMode::Blind => 0,
            SecondMode::UpToSurface => 1,
            SecondMode::ThroughAll => 2,
            SecondMode::UpToNext => 3,
            SecondMode::OffsetFromSurface => 4,
            SecondMode::UpToVertex => 5,
            SecondMode::UpToBody => 6,
        };
        if let Some(next) = extent_combo(
            ui,
            "##extrude-termination-2",
            sel,
            [
                "Distance",
                "To Face",
                "Through All",
                "Up to Next",
                "Offset from Surface",
                "Up to Vertex",
                "Up to Body",
            ],
            [true, true, through_all_available, true, true, true, true],
        ) {
            self.second_mode = match next {
                0 => SecondMode::Blind,
                1 => SecondMode::UpToSurface,
                2 => SecondMode::ThroughAll,
                3 => SecondMode::UpToNext,
                4 => SecondMode::OffsetFromSurface,
                5 => SecondMode::UpToVertex,
                _ => SecondMode::UpToBody,
            };
            self.active = None;
            edited = true;
        }
        match self.second_mode {
            SecondMode::Blind => {
                crate::theme::property_label(ui, "Distance 2");
                edited |= ui
                    .input_text("##extrude-distance-2", &mut self.second_distance)
                    .build();
            }
            SecondMode::UpToSurface => self.draw_target(ui, Slot::To2),
            SecondMode::OffsetFromSurface => {
                self.draw_target(ui, Slot::To2);
                crate::theme::property_label(ui, "Offset 2");
                edited |= ui
                    .input_text("##extrude-offset2", &mut self.second_offset)
                    .build();
                edited |= ui.checkbox("Reverse offset 2", &mut self.second_reverse_offset);
            }
            SecondMode::UpToVertex => {
                crate::theme::property_label(ui, "Vertex 2");
                edited |= ui
                    .input_text("##extrude-vertex2", &mut self.second_vertex)
                    .hint("x, y, z")
                    .build();
            }
            SecondMode::ThroughAll | SecondMode::UpToNext | SecondMode::UpToBody => {}
        }
        edited
    }

    pub(super) fn through_all_control(
        &mut self,
        ui: &Ui,
        icons: &crate::icons::GuiRibbonIcons,
    ) -> bool {
        use crate::icons::IconGlyph;
        let through = self.through_all();
        ui.same_line();
        let label = if through {
            "Restore Distance"
        } else {
            "Through All Cut"
        };
        if !icons.navigation_button(ui, label, IconGlyph::ExtrudeCut, [ui.frame_height(); 2]) {
            return false;
        }
        self.set_mode(if through {
            ExtentMode::Distance
        } else {
            ExtentMode::ThroughAll
        });
        true
    }

    fn set_mode(&mut self, mode: ExtentMode) {
        self.mode = mode;
        self.active = None;
    }

    fn draw_target(&mut self, ui: &Ui, slot: Slot) {
        let (label, face, id) = match slot {
            Slot::From => ("From", &self.from, "extrude-from-face"),
            Slot::To => ("To", &self.to, "extrude-to-face"),
            Slot::To2 => ("To 2", &self.second_to, "extrude-to-face-2"),
        };
        crate::theme::property_label(ui, label);
        let caption = match face.as_deref() {
            Some(reference)
                if reference.starts_with("origin/plane/") || reference.starts_with("datum/v1/") =>
            {
                "Work Plane"
            }
            Some(_) => "Face",
            None => "Select Face",
        };
        let color = ui.style_color(StyleColor::ButtonActive);
        let _active =
            (self.active == Some(slot)).then(|| ui.push_style_color(StyleColor::Button, color));
        if ui.button(format!("{caption}##{id}")) {
            self.active = Some(slot);
        }
    }
}

impl super::ExtrudeDialog {
    pub(crate) fn awaits_reference_pick(&self) -> bool {
        self.document.is_some() && self.reference.awaits_pick()
    }
    pub(crate) fn pick_reference(&mut self, document: u64, reference: String) {
        if self.document == Some(document) {
            self.reference.pick(reference);
        }
    }
}

// Selecting the already active row only dismisses the popup.
fn extent_combo<const N: usize>(
    ui: &Ui,
    id: &str,
    selected: usize,
    labels: [&str; N],
    enabled: [bool; N],
) -> Option<usize> {
    let _combo = ui.begin_combo(id, labels[selected])?;
    labels.into_iter().enumerate().find_map(|(index, label)| {
        (ui.selectable_config(label)
            .selected(index == selected)
            .disabled(!enabled[index])
            .build()
            && index != selected)
            .then_some(index)
    })
}
