// SPDX-License-Identifier: GPL-2.0-only
//! The kinds of appearances that a user can create, with their sections and first values.

use super::coatings::{
    METALLIC_PAINT, MIRROR, PLASTIC, SOLID_GLASS, STONE, WALL_PAINT, WATER, WOOD,
};
use super::parts::{
    GLASS_COLORS, GRAY, LUMINANCE, PLAIN_RELIEF, STONE_GRAY, TEMPERATURE, WHITE, refraction,
    relief, tint,
};
use super::schema::{
    CUSTOM,
    Kind::{Choice, Color, Image},
    Rule, Section, Switch, field, main_section, number, percent, preset, section, share,
};
use oblikovati_command_core::PreviewScene;

/// A kind of appearance.
pub(super) struct Family {
    pub(super) name: &'static str,
    pub(super) scene: PreviewScene,
    pub(super) sections: &'static [Section],
}

const GENERIC: &[Section] = &[
    main_section(
        "generic",
        "Generic",
        &[
            field("color", "Color", Color(GRAY)),
            field("image", "Image", Image(None)),
            field("fade", "Image Fade", percent(100.0)).with(Rule::NeedsImage("image")),
            field("glossiness", "Glossiness", percent(50.0)),
            field(
                "highlights",
                "Highlights",
                Choice(&["Non-Metallic", "Metallic"], "Non-Metallic"),
            ),
        ],
    ),
    section(
        "reflectivity",
        "Reflectivity",
        Switch::Off,
        &[
            field("reflectivity.direct", "Direct", percent(50.0)),
            field("reflectivity.oblique", "Oblique", percent(50.0)),
        ],
    ),
    section(
        "transparency",
        "Transparency",
        Switch::Off,
        &[
            field("transparency.amount", "Amount", percent(30.0)),
            field("transparency.image", "Image", Image(None)),
            field("transparency.fade", "Image Fade", percent(100.0))
                .with(Rule::NeedsImage("transparency.image")),
            field("translucency", "Translucency", percent(0.0)),
            refraction(),
        ],
    ),
    section(
        "cutouts",
        "Cutouts",
        Switch::Off,
        &[field("cutouts.image", "Image", Image(None))],
    ),
    section(
        "illumination",
        "Self Illumination",
        Switch::Off,
        &[
            field("illumination.filter", "Filter Color", Color(WHITE)),
            field(
                "luminance",
                "Luminance",
                preset(LUMINANCE, "Dim Glow", 10.0, [0.0, 1.0e6]),
            ),
            field(
                "temperature",
                "Color Temperature",
                preset(TEMPERATURE, CUSTOM, 6500.0, [500.0, 20_000.0]),
            ),
        ],
    ),
    section(
        "bump",
        "Bump",
        Switch::Off,
        &[
            field("bump.image", "Image", Image(None)),
            field("bump.amount", "Amount", percent(30.0)),
        ],
    ),
    tint(),
];

const CERAMIC: &[Section] = &[
    main_section(
        "ceramic",
        "Ceramic",
        &[
            field(
                "type",
                "Type",
                Choice(&["Ceramic", "Porcelain"], "Porcelain"),
            ),
            field("color", "Color", Color(WHITE)),
            field(
                "finish",
                "Finish",
                Choice(
                    &["High Gloss / Glazed", "Satin", "Matte"],
                    "High Gloss / Glazed",
                ),
            ),
        ],
    ),
    section(
        "bump",
        "Finish Bumps",
        Switch::Off,
        &[
            field("bump.type", "Type", Choice(&["Wavy", CUSTOM], "Wavy")),
            field("bump.image", "Image", Image(None)).with(Rule::ShownFor("bump.type", &[CUSTOM])),
            field("bump.amount", "Amount", share(0.3)),
        ],
    ),
    relief(Switch::Off, PLAIN_RELIEF),
    tint(),
];

const CONCRETE: &[Section] = &[
    main_section(
        "concrete",
        "Concrete",
        &[
            field("color", "Color", Color(STONE_GRAY)),
            field(
                "sealant",
                "Sealant",
                Choice(&["None", "Epoxy", "Acrylic"], "None"),
            ),
        ],
    ),
    section(
        "bump",
        "Finish Bumps",
        Switch::Absent,
        &[
            field(
                "bump.type",
                "Type",
                Choice(
                    &[
                        "Broom Straight",
                        "Broom Curved",
                        "Smooth",
                        "Polished",
                        "Stamped/Custom",
                    ],
                    "Smooth",
                ),
            ),
            field("bump.image", "Image", Image(None))
                .with(Rule::ShownFor("bump.type", &["Stamped/Custom"])),
            field("bump.amount", "Amount", share(0.3))
                .with(Rule::ShownFor("bump.type", &["Stamped/Custom"])),
        ],
    ),
    section(
        "weathering",
        "Weathering",
        Switch::On,
        &[
            field(
                "weathering.type",
                "Type",
                Choice(&["Automatic", "Custom Image"], "Automatic"),
            ),
            field("weathering.image", "Image", Image(None))
                .with(Rule::ShownFor("weathering.type", &["Custom Image"])),
        ],
    ),
    tint(),
];

const METAL: &[Section] = &[
    main_section(
        "metal",
        "Metal",
        &[
            field(
                "type",
                "Type",
                Choice(
                    &[
                        "Aluminum",
                        "Anodized Aluminum",
                        "Chrome",
                        "Copper",
                        "Brass",
                        "Bronze",
                        "Stainless Steel",
                        "Zinc",
                    ],
                    "Aluminum",
                ),
            ),
            field("color", "Color", Color([190, 190, 200]))
                .with(Rule::ShownFor("type", &["Anodized Aluminum"])),
            field(
                "finish",
                "Finish",
                Choice(
                    &["Polished", "Semi-polished", "Satin", "Brushed"],
                    "Polished",
                ),
            ),
        ],
    ),
    relief(Switch::Off, PLAIN_RELIEF),
    section(
        "cutouts",
        "Cutouts",
        Switch::Off,
        &[field("cutouts.image", "Image", Image(None))],
    ),
    tint(),
];

const GLAZING: &[Section] = &[
    main_section(
        "glazing",
        "Glazing",
        &[
            field("glass", "Color", Choice(GLASS_COLORS, "Clear")),
            field("color", "Custom Color", Color(WHITE)).with(Rule::ShownFor("glass", &[CUSTOM])),
            field("reflectance", "Reflectance", percent(15.0)),
            field("sheets", "Sheets of Glass", number(2.0, 1.0, 6.0, 0)),
        ],
    ),
    tint(),
];

const MASONRY: &[Section] = &[
    main_section(
        "masonry",
        "Masonry",
        &[
            field("type", "Type", Choice(&["CMU", "Masonry"], "Masonry")),
            field("color", "Color", Color(STONE_GRAY)),
            field(
                "finish",
                "Finish",
                Choice(&["Glossy", "Matte", "Unfinished"], "Unfinished"),
            ),
        ],
    ),
    relief(
        Switch::On,
        &[
            field("relief.image", "Image", Image(Some("Masonry.png"))),
            field("relief.amount", "Amount", share(0.15)),
        ],
    ),
    tint(),
];

/// The name is unique, and a description is long.
impl std::fmt::Debug for Family {
    fn fmt(&self, text: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        text.write_str(self.name)
    }
}

impl PartialEq for Family {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

const fn family(name: &'static str, scene: PreviewScene, sections: &'static [Section]) -> Family {
    Family {
        name,
        scene,
        sections,
    }
}

/// All kinds in the order of the creation menu; Generic is first.
pub(super) const FAMILIES: &[Family] = &[
    family("Generic", PreviewScene::Sphere, GENERIC),
    family("Ceramic", PreviewScene::Sphere, CERAMIC),
    family("Concrete", PreviewScene::Cube, CONCRETE),
    family("Glazing", PreviewScene::GlassCurtainWall, GLAZING),
    family("Masonry", PreviewScene::Walls, MASONRY),
    family("Metal", PreviewScene::Sphere, METAL),
    family("Metallic Paint", PreviewScene::Sphere, METALLIC_PAINT),
    family("Mirror", PreviewScene::Sphere, MIRROR),
    family("Plastic", PreviewScene::Cylinder, PLASTIC),
    family("Solid Glass", PreviewScene::Sphere, SOLID_GLASS),
    family("Stone", PreviewScene::Cube, STONE),
    family("Wall Paint", PreviewScene::Walls, WALL_PAINT),
    family("Water", PreviewScene::PoolOfLiquid, WATER),
    family("Wood", PreviewScene::Cube, WOOD),
];
