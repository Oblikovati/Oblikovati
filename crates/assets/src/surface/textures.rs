// SPDX-License-Identifier: GPL-2.0-only
//! The textures that an image slot can have, with their sections and first values.

use super::schema::{
    CUSTOM, Field,
    Kind::{Choice, Color, Flag, Ramp},
    Rule, Section, Switch, angle, field, length, main_section, number, offset, percent, section,
    share,
};

/// A picture from a file is a texture of this kind.
pub(super) const PICTURE: &str = "Image";

const BLACK: [u8; 3] = [0; 3];
const WHITE: [u8; 3] = [255; 3];
const NOISE_TYPES: &[&str] = &["Regular", "Fractal", "Turbulence"];
/// A sample of 12 inches.
const SAMPLE: f64 = 304.8;

/// A kind of texture.
pub(super) struct Texture {
    pub(super) name: &'static str,
    pub(super) sections: &'static [Section],
}

const LINK_ALL: Field = field("linked", "Link texture transforms", Flag(false));

const fn flat(size: &'static [Field]) -> Section {
    main_section("transforms", "Transforms", size)
}

const FLAT: &[Field] = &[
    LINK_ALL,
    field("x", "X Offset", offset(0.0)),
    field("y", "Y Offset", offset(0.0)),
    field("offsets-linked", "Link Position", Flag(false)),
    field("rotation", "Rotation", angle()),
    field("width", "Sample Width", length(SAMPLE)),
    field("height", "Sample Height", length(SAMPLE)),
    field("size-linked", "Link Sample Size", Flag(true)),
    field(
        "repeat-x",
        "Horizontal Repeat",
        Choice(&["None", "Tile"], "Tile"),
    ),
    field(
        "repeat-y",
        "Vertical Repeat",
        Choice(&["None", "Tile"], "Tile"),
    ),
];

const SOLID: Section = main_section(
    "transforms",
    "Transforms",
    &[
        LINK_ALL,
        field("x", "X Offset", offset(0.0)),
        field("y", "Y Offset", offset(0.0)),
        field("z", "Z Offset", offset(0.0)),
        field("rotation-x", "X Rotation", angle()),
        field("rotation-y", "Y Rotation", angle()),
        field("rotation", "Z Rotation", angle()),
    ],
);

const fn first_color(label: &'static str, first: [u8; 3]) -> Field {
    field("color1", label, Color(first))
}

const fn second_color(label: &'static str, first: [u8; 3]) -> Field {
    field("color2", label, Color(first))
}

const IMAGE: &[Section] = &[
    main_section(
        "picture",
        "Image",
        &[
            field("brightness", "Brightness", percent(100.0)),
            field("invert", "Invert Image", Flag(false)),
        ],
    ),
    flat(FLAT),
];

const CHECKER: &[Section] = &[
    main_section(
        "appearance",
        "Appearance",
        &[
            first_color("Color 1", WHITE),
            second_color("Color 2", BLACK),
            field("soften", "Soften", share(0.0)),
        ],
    ),
    flat(FLAT),
];

const GRADIENT: &[Section] = &[
    main_section(
        "appearance",
        "Appearance",
        &[
            field(
                "type",
                "Gradient Type",
                Choice(
                    &[
                        "Linear asymmetrical",
                        "Box",
                        "Diagonal",
                        "Light normal",
                        "Linear",
                        "Camera normal",
                        "Pong",
                        "Radial",
                        "Spiral",
                        "Sweep",
                        "Tartan",
                    ],
                    "Linear",
                ),
            ),
            field("ramp", "Gradient Ramp", Ramp),
            first_color("Color", BLACK),
            second_color("End Color", WHITE),
            field(
                "interpolation",
                "Interpolation",
                Choice(&["Linear", "Ease In", "Ease Out", "Solid"], "Linear"),
            ),
            field("position", "Position", share(0.5)),
            field("invert", "Invert Gradient", Flag(false)),
        ],
    ),
    section(
        "noise",
        "Noise",
        Switch::Off,
        &[
            field("noise.type", "Noise Type", Choice(NOISE_TYPES, "Regular")),
            field("noise.amount", "Amount", share(0.3)),
            field("noise.size", "Size", number(1.0, 0.01, 100.0, 2)),
            field("phase", "Phase", number(0.0, -1000.0, 1000.0, 2)),
            field("levels", "Levels", number(4.0, 1.0, 10.0, 0))
                .with(Rule::GrayFor("noise.type", "Regular")),
        ],
    ),
    section(
        "threshold",
        "Noise Threshold",
        Switch::Absent,
        &[
            field("low", "Low", share(0.0)),
            field("high", "High", share(1.0)),
        ],
    ),
    flat(FLAT),
];

const MARBLE: &[Section] = &[
    main_section(
        "appearance",
        "Appearance",
        &[
            first_color("Stone Color", [225, 220, 210]),
            second_color("Vein Color", [90, 80, 75]),
            field("spacing", "Vein Spacing", number(1.0, 0.01, 1000.0, 2)),
            field("vein", "Vein Width", number(1.0, 0.0, 100.0, 2)),
        ],
    ),
    SOLID,
];

const NOISE: &[Section] = &[
    main_section(
        "appearance",
        "Appearance",
        &[
            field("noise.type", "Noise Type", Choice(NOISE_TYPES, "Regular")),
            field("noise.size", "Size", number(1.0, 0.01, 100.0, 2)),
            first_color("Color 1", BLACK),
            second_color("Color 2", WHITE),
        ],
    ),
    section(
        "threshold",
        "Noise Threshold",
        Switch::Absent,
        &[
            field("low", "Low", share(0.0)),
            field("high", "High", share(1.0)),
            field("levels", "Levels", number(4.0, 1.0, 10.0, 0))
                .with(Rule::GrayFor("noise.type", "Regular")),
            field("phase", "Phase", number(0.0, -1000.0, 1000.0, 2)),
        ],
    ),
    SOLID,
];

const SPECKLE: &[Section] = &[
    main_section(
        "appearance",
        "Appearance",
        &[
            first_color("Color 1", BLACK),
            second_color("Color 2", WHITE),
            field("size", "Size", number(0.04, 0.001, 10.0, 3)),
        ],
    ),
    SOLID,
];

const TILES: &[Section] = &[
    main_section(
        "pattern",
        "Pattern",
        &[
            field(
                "type",
                "Type",
                Choice(
                    &[
                        "Running Bond",
                        "Common Flemish Bond",
                        "English Bond",
                        "1/2 Running Bond",
                        "Stack Bond",
                        "Fine Running Bond",
                        "Fine Stack Bond",
                        CUSTOM,
                    ],
                    "Stack Bond",
                ),
            ),
            field("columns", "Tile Count Per Row", number(4.0, 1.0, 100.0, 2)),
            field("rows", "Tile Count Per Column", number(4.0, 1.0, 100.0, 2)),
        ],
    ),
    section(
        "tile",
        "Tile Appearance",
        Switch::Absent,
        &[
            first_color("Tile Color", [205, 205, 205]),
            field("tile.variance", "Color Variance", share(0.0)),
        ],
    ),
    section(
        "grout",
        "Grout Appearance",
        Switch::Absent,
        &[
            second_color("Grout Color", [45, 45, 45]),
            field("grout", "Gap Width", share(0.08)),
        ],
    ),
    section(
        "stacking",
        "Stacking Layout",
        Switch::Absent,
        &[field("shift", "Line Shift", share(0.5)).with(Rule::GrayFor("type", "Stack Bond"))],
    ),
    section(
        "row",
        "Row Modify",
        Switch::Off,
        &[
            field("row.every", "Every", number(2.0, 1.0, 50.0, 0)),
            field("row.amount", "Amount", number(1.0, 0.1, 5.0, 2)),
        ],
    ),
    section(
        "column",
        "Column Modify",
        Switch::Off,
        &[
            field("column.every", "Every", number(2.0, 1.0, 50.0, 0)),
            field("column.amount", "Amount", number(1.0, 0.1, 5.0, 2)),
        ],
    ),
    flat(FLAT),
];

const WAVES: &[Section] = &[
    main_section(
        "appearance",
        "Appearance",
        &[
            first_color("Color 1", BLACK),
            second_color("Color 2", WHITE),
            field("distribution", "Distribution", Choice(&["2D", "3D"], "3D")),
        ],
    ),
    section(
        "waves",
        "Waves",
        Switch::Absent,
        &[
            field("number", "Number", number(3.0, 1.0, 50.0, 0)),
            field("radius", "Radius", number(39.37, 0.0, 10_000.0, 2)),
            field("shortest", "Len Min", number(1.97, 0.01, 1000.0, 2)),
            field("longest", "Len Max", number(1.97, 0.01, 1000.0, 2)),
            field("amplitude", "Amplitude", number(1.0, 0.0, 100.0, 2)),
            field("phase", "Phase", number(0.0, -1000.0, 1000.0, 2)),
            field("seed", "Random Seed", number(30.159, 0.0, 65_535.0, 3)),
        ],
    ),
    SOLID,
];

const WOOD: &[Section] = &[
    main_section(
        "appearance",
        "Appearance",
        &[
            first_color("Color 1", [200, 140, 70]),
            second_color("Color 2", [120, 70, 30]),
            field("radial", "Radial Noise", number(1.0, 0.0, 100.0, 2)),
            field("axial", "Axial Noise", number(1.0, 0.0, 100.0, 2)),
            field("grain", "Grain Thickness", number(0.5, 0.01, 100.0, 2)),
        ],
    ),
    SOLID,
];

const fn texture(name: &'static str, sections: &'static [Section]) -> Texture {
    Texture { name, sections }
}

/// All kinds; the first is a picture, and the others are computed.
pub(super) const TEXTURES: &[Texture] = &[
    texture(PICTURE, IMAGE),
    texture("Checker", CHECKER),
    texture("Gradient", GRADIENT),
    texture("Marble", MARBLE),
    texture("Noise", NOISE),
    texture("Speckle", SPECKLE),
    texture("Tiles", TILES),
    texture("Waves", WAVES),
    texture("Wood", WOOD),
];
