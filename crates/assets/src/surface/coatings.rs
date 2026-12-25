// SPDX-License-Identifier: GPL-2.0-only
//! The kinds of appearances for paint, plastic, glass, stone, water and wood.

use super::parts::{GLASS_COLORS, PLAIN_RELIEF, WHITE, refraction, relief, tint};
use super::schema::{
    CUSTOM,
    Kind::{Choice, Color, Flag, Image},
    Rule, Section, Switch, field, main_section, number, percent, section, share,
};

pub(super) const METALLIC_PAINT: &[Section] = &[
    main_section(
        "paint",
        "Metallic Paint",
        &[
            field("color", "Color", Color([255, 0, 0])),
            field("spread", "Highlight Spread", percent(50.0)),
        ],
    ),
    section(
        "flecks",
        "Flecks",
        Switch::On,
        &[
            field("flecks.color", "Color", Color([255, 90, 90])),
            field("flecks.size", "Size", percent(20.0)),
        ],
    ),
    section(
        "pearl",
        "Pearl",
        Switch::On,
        &[
            field(
                "pearl.type",
                "Type",
                Choice(&["Chromatic", "Second Color"], "Chromatic"),
            ),
            field("pearl.color", "Color", Color([120, 0, 160]))
                .with(Rule::ShownFor("pearl.type", &["Second Color"])),
            field("pearl.blend", "Blend", percent(50.0))
                .with(Rule::ShownFor("pearl.type", &["Second Color"])),
            field("pearl.amount", "Amount", percent(50.0)),
        ],
    ),
    section(
        "coat",
        "Top Coat",
        Switch::Absent,
        &[
            field(
                "coat.type",
                "Type",
                Choice(&["Car Paint", "Chrome", "Matte", CUSTOM], "Car Paint"),
            ),
            field("coat.glossiness", "Glossiness", percent(80.0))
                .with(Rule::ShownFor("coat.type", &[CUSTOM])),
            field("coat.falloff", "Angle Falloff", percent(40.0))
                .with(Rule::ShownFor("coat.type", &[CUSTOM])),
            field(
                "coat.finish",
                "Finish",
                Choice(&["Smooth", "Orange Peel"], "Smooth"),
            ),
        ],
    ),
    tint(),
];

pub(super) const MIRROR: &[Section] = &[
    main_section("mirror", "Mirror", &[field("color", "Color", Color(WHITE))]),
    tint(),
];

pub(super) const PLASTIC: &[Section] = &[
    main_section(
        "plastic",
        "Plastic",
        &[
            field(
                "type",
                "Type",
                Choice(
                    &["Plastic (Solid)", "Plastic (Transparent)", "Vinyl"],
                    "Plastic (Solid)",
                ),
            ),
            field("color", "Color", Color(WHITE)),
            field(
                "finish",
                "Finish",
                Choice(&["Polished", "Glossy", "Matte"], "Polished"),
            ),
        ],
    ),
    section(
        "bump",
        "Finish Bumps",
        Switch::Off,
        &[
            field("bump.image", "Image", Image(None)),
            field("bump.amount", "Amount", share(0.05)),
        ],
    ),
    relief(Switch::Off, PLAIN_RELIEF),
    tint(),
];

pub(super) const SOLID_GLASS: &[Section] = &[
    main_section(
        "solid-glass",
        "Solid Glass",
        &[
            field("glass", "Color", Choice(GLASS_COLORS, "Clear")),
            field("color", "Custom Color", Color(WHITE)).with(Rule::ShownFor("glass", &[CUSTOM])),
            field("reflectance", "Reflectance", percent(15.0)),
            refraction(),
            field("roughness", "Roughness", share(0.0)),
        ],
    ),
    relief(Switch::Off, PLAIN_RELIEF),
    tint(),
];

pub(super) const STONE: &[Section] = &[
    main_section(
        "stone",
        "Stone",
        &[
            field("image", "Image", Image(Some("Granite.png"))),
            field(
                "finish",
                "Finish",
                Choice(&["Polished", "Glossy", "Matte", "Unfinished"], "Polished"),
            ),
        ],
    ),
    section(
        "bump",
        "Finish Bumps",
        Switch::Off,
        &[
            field(
                "bump.type",
                "Type",
                Choice(
                    &["Polished Granite", "Stone Wall", "Glossy Marble", CUSTOM],
                    "Polished Granite",
                ),
            ),
            field("bump.image", "Image", Image(None)).with(Rule::ShownFor("bump.type", &[CUSTOM])),
            field("bump.amount", "Amount", share(0.3)),
        ],
    ),
    relief(
        Switch::On,
        &[
            field("relief.image", "Image", Image(Some("Granite.png"))),
            field("relief.amount", "Amount", share(0.3)),
        ],
    ),
    tint(),
];

pub(super) const WALL_PAINT: &[Section] = &[
    main_section(
        "wall-paint",
        "Wall Paint",
        &[
            field("color", "Color", Color([240, 240, 230])),
            field(
                "finish",
                "Finish",
                Choice(
                    &[
                        "Flat/Matte",
                        "Eggshell",
                        "Platinum",
                        "Pearl",
                        "Semi-gloss",
                        "Gloss",
                    ],
                    "Flat/Matte",
                ),
            ),
            field(
                "application",
                "Application",
                Choice(&["Roller", "Brush", "Spray"], "Roller"),
            ),
        ],
    ),
    tint(),
];

pub(super) const WATER: &[Section] = &[
    main_section(
        "water",
        "Water",
        &[
            field(
                "type",
                "Type",
                Choice(
                    &[
                        "Swimming Pool",
                        "Generic Reflecting Pool",
                        "Generic Stream/River",
                        "Generic Pond/Lake",
                        "Generic Sea/Ocean",
                    ],
                    "Swimming Pool",
                ),
            ),
            field(
                "water",
                "Color",
                Choice(
                    &[
                        "Tropical",
                        "Algae/Green",
                        "Murky/Brown",
                        "Generic Reflecting Pool",
                        "Generic Stream/River",
                        "Generic Pond/Lake",
                        "Generic Sea/Ocean",
                        CUSTOM,
                    ],
                    "Tropical",
                ),
            )
            .with(Rule::ShownFor(
                "type",
                &[
                    "Generic Stream/River",
                    "Generic Pond/Lake",
                    "Generic Sea/Ocean",
                ],
            )),
            field("color", "Custom Color", Color([40, 110, 140]))
                .with(Rule::ShownFor("water", &[CUSTOM])),
            field("waves", "Wave Height", number(1.0, 0.0, 10.0, 2)),
        ],
    ),
    tint(),
];

pub(super) const WOOD: &[Section] = &[
    main_section(
        "wood",
        "Wood",
        &[
            field("image", "Image", Image(Some("Oak.png"))),
            field("stained", "Stain", Flag(false)),
            field("stain", "Stain Color", Color(WHITE)).with(Rule::ShownWhen("stained")),
            field(
                "finish",
                "Finish",
                Choice(
                    &[
                        "Glossy Varnish",
                        "Semi-gloss Varnish",
                        "Satin Varnish",
                        "Unfinished",
                    ],
                    "Unfinished",
                ),
            ),
            field(
                "used",
                "Used For",
                Choice(&["Flooring", "Furniture"], "Flooring"),
            ),
        ],
    ),
    relief(
        Switch::On,
        &[
            field(
                "relief.type",
                "Type",
                Choice(&["Based on Wood Grain", CUSTOM], "Based on Wood Grain"),
            ),
            field("relief.image", "Image", Image(None))
                .with(Rule::ShownFor("relief.type", &[CUSTOM])),
            field("relief.amount", "Amount", share(0.3)),
        ],
    ),
    tint(),
];
