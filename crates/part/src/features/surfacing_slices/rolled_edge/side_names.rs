// SPDX-License-Identifier: GPL-2.0-only
//! The names that one side of a rolled edge has in the arguments and in the panel.
use crate::features::spec::InitialPanelValues;

/// The names of one side. The fields of a panel are in one list, thus the two sides of a gap have
/// their own names there. The arguments of a side are in two objects.
pub(super) struct SideNames {
    /// The argument with the section, and its name in a message.
    pub(super) section: [&'static str; 2],
    /// The argument with the flange, and its name in a message.
    pub(super) flange: [&'static str; 2],
    pub(super) mode: Field,
    pub(super) specify: Field,
    /// Radius, center radius, and tangent offset.
    pub(super) sizes: [Field; 3],
    pub(super) factor: Field,
    pub(super) create: Field,
    pub(super) end: Field,
    /// The turn of the roll, and the angle of a flange to its pull direction. They are one argument.
    pub(super) angles: [Field; 2],
    pub(super) length: Field,
    /// The places in the tables of the first section and of the first measure.
    pub(super) first: [usize; 2],
    /// The sizes in cm that the contract gives to a side without them.
    pub(super) default_sizes: [Option<f64>; 3],
    pub(super) default_factor: f64,
}

/// The name and the text of one panel field.
#[derive(Clone, Copy)]
pub(super) struct Field {
    pub(super) id: &'static str,
    pub(super) label: &'static str,
}

const fn field(id: &'static str, label: &'static str) -> Field {
    Field { id, label }
}

const ONE_SIDE_SIZES: [Field; 3] = [
    field("radius", "Radius"),
    field("centerRadius", "Center Radius"),
    field("tangentOffset", "Tangent Offset"),
];
const ONE_SIDE_ANGLES: [Field; 2] = [
    field("angle", "Sweep Angle"),
    field("draftAngle", "Draft Angle"),
];

/// The names of a tool with one side. `messages` has the names of the two objects.
const fn one_side(section: &'static str, flange: &'static str) -> SideNames {
    SideNames {
        section: ["section", section],
        flange: ["flange", flange],
        mode: field("sectionMode", "Continuity"),
        specify: field("specify", "Specify"),
        sizes: ONE_SIDE_SIZES,
        factor: field("formFactor", "Form Factor"),
        create: field("create", "Create Flange"),
        end: field("flangeType", "Flange Type"),
        angles: ONE_SIDE_ANGLES,
        length: field("length", "Length"),
        first: [0, 0],
        default_sizes: [Some(1.0), None, None],
        default_factor: 1.0,
    }
}

pub(super) const FILLET: SideNames = one_side("filletFlange.section", "filletFlange.flange");
pub(super) const TUBE: SideNames = one_side("tubeFlange.section", "tubeFlange.flange");

pub(super) const PRIMARY: SideNames = SideNames {
    section: ["primarySection", "panelGap.primarySection"],
    flange: ["primaryFlange", "panelGap.primaryFlange"],
    mode: field("primarySectionMode", "Primary Section Type"),
    specify: field("primarySpecify", "Primary Specify"),
    sizes: [
        field("primaryRadius", "Primary Radius"),
        field("primaryCenterRadius", "Primary Center radius"),
        field("primaryTangentOffset", "Primary Tangent offset"),
    ],
    factor: field("primaryFormFactor", "Primary Form factor"),
    create: field("primaryCreate", "Create Primary Flange"),
    end: field("primaryFlangeType", "Primary Flange Type"),
    angles: [
        field("primaryAngle", "Primary Sweep angle"),
        field("primaryDraftAngle", "Primary Draft angle"),
    ],
    length: field("primaryLength", "Primary Length"),
    first: [1, 1],
    default_sizes: [Some(1.0), Some(0.5), None],
    default_factor: 0.5,
};
pub(super) const SECONDARY: SideNames = SideNames {
    section: ["secondarySection", "panelGap.secondarySection"],
    flange: ["secondaryFlange", "panelGap.secondaryFlange"],
    mode: field("secondarySectionMode", "Secondary Section Type"),
    specify: field("secondarySpecify", "Secondary Specify"),
    sizes: [
        field("secondaryRadius", "Secondary Radius"),
        field("secondaryCenterRadius", "Secondary Center radius"),
        field("secondaryTangentOffset", "Secondary Tangent offset"),
    ],
    factor: field("secondaryFormFactor", "Secondary Form factor"),
    create: field("secondaryCreate", "Create Secondary Flange"),
    end: field("secondaryFlangeType", "Secondary Flange Type"),
    angles: [
        field("secondaryAngle", "Secondary Sweep angle"),
        field("secondaryDraftAngle", "Secondary Draft angle"),
    ],
    length: field("secondaryLength", "Secondary Length"),
    first: [1, 1],
    default_sizes: [Some(1.0), Some(0.5), None],
    default_factor: 0.5,
};

/// The panel field of the size at a place of the arguments: `primarySection/centerRadius` is the
/// field `primaryCenterRadius`, and `flange/length` is the field `length`. A station has no field.
pub(crate) fn size_field(place: &str, shown: &InitialPanelValues) -> Option<&'static str> {
    let Some((object, size)) = place.split_once('/') else {
        return ["wallAngle", "gapDistance"]
            .into_iter()
            .find(|it| *it == place);
    };
    let sides = [&FILLET, &PRIMARY, &SECONDARY];
    let side = sides
        .into_iter()
        .find(|side| [side.section[0], side.flange[0]].contains(&object))?;
    side.field_of(size, shown)
}

impl SideNames {
    /// The fields of a section that are not always in the panel, with their arguments.
    pub(super) const fn optional(&self) -> [(Field, &'static str); 4] {
        let [radius, center, offset] = self.sizes;
        [
            (radius, "radius"),
            (center, "centerRadius"),
            (offset, "tangentOffset"),
            (self.factor, "formFactor"),
        ]
    }

    /// The two angles are one argument, and the panel has only one of them.
    fn field_of(&self, size: &str, shown: &InitialPanelValues) -> Option<&'static str> {
        let angles = self.angles.map(|angle| angle.id);
        match size {
            "radius" => Some(self.sizes[0].id),
            "centerRadius" => Some(self.sizes[1].id),
            "tangentOffset" => Some(self.sizes[2].id),
            "formFactor" => Some(self.factor.id),
            "angle" => angles.into_iter().find(|id| shown.contains_key(*id)),
            "length" => Some(self.length.id),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "side_names_tests.rs"]
mod tests;
