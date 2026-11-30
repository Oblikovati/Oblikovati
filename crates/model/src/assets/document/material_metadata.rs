// SPDX-License-Identifier: GPL-2.0-only
//! Application-owned identity and physical editor metadata for a document material.

/// Material classification shown in the Identity tab's Type dropdown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MaterialType {
    Plastic,
    Metal,
    Wood,
    Glass,
    Ceramic,
    Stone,
    Liquid,
    Gas,
    Masonry,
    Textile,
    PaintCoating,
    Earth,
    #[default]
    Generic,
    Concrete,
}

impl MaterialType {
    /// All choices offered by the Material Editor Identity Type dropdown.
    pub const ALL: [Self; 14] = [
        Self::Plastic,
        Self::Metal,
        Self::Wood,
        Self::Glass,
        Self::Ceramic,
        Self::Stone,
        Self::Liquid,
        Self::Gas,
        Self::Masonry,
        Self::Textile,
        Self::PaintCoating,
        Self::Earth,
        Self::Generic,
        Self::Concrete,
    ];

    /// Display label for this material type; example: `MaterialType::PaintCoating.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Plastic => "Plastic",
            Self::Metal => "Metal",
            Self::Wood => "Wood",
            Self::Glass => "Glass",
            Self::Ceramic => "Ceramic",
            Self::Stone => "Stone",
            Self::Liquid => "Liquid",
            Self::Gas => "Gas",
            Self::Masonry => "Masonry",
            Self::Textile => "Textile",
            Self::PaintCoating => "Paint/Coating",
            Self::Earth => "Earth",
            Self::Generic => "Generic",
            Self::Concrete => "Concrete",
        }
    }
}

/// Application-owned Identity and extended Physical fields for one document material.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MaterialMetadata {
    pub description: String,
    pub material_type: MaterialType,
    pub comments: String,
    pub keywords: String,
    pub manufacturer: String,
    pub model: String,
    pub cost: String,
    pub url: String,
    pub keynote: String,
    pub mark: String,
    pub shear_modulus: f64,
    pub damping_coefficient: f64,
    pub thermally_treated: bool,
    pub thermal_conductivity_xyz: [f64; 3],
}

impl MaterialMetadata {
    /// Validate identity strings and physical numbers; example: `metadata.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        let text_fields = [
            ("description", &self.description),
            ("comments", &self.comments),
            ("keywords", &self.keywords),
            ("manufacturer", &self.manufacturer),
            ("model", &self.model),
            ("cost", &self.cost),
            ("url", &self.url),
            ("keynote", &self.keynote),
            ("mark", &self.mark),
        ];
        for (name, value) in text_fields {
            if value.contains('\0') {
                return Err(format!(
                    "material metadata {name}: expected text without NUL characters"
                ));
            }
        }
        let numeric_fields = [
            ("shearModulus", self.shear_modulus),
            ("dampingCoefficient", self.damping_coefficient),
            ("thermalConductivityX", self.thermal_conductivity_xyz[0]),
            ("thermalConductivityY", self.thermal_conductivity_xyz[1]),
            ("thermalConductivityZ", self.thermal_conductivity_xyz[2]),
        ];
        for (name, value) in numeric_fields {
            if !value.is_finite() || value < 0. {
                return Err(format!(
                    "material metadata {name} {value}: expected a finite nonnegative value"
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_type_labels_cover_all_fourteen_choices() {
        let labels: Vec<_> = MaterialType::ALL.iter().map(|t| t.label()).collect();
        assert_eq!(
            labels,
            [
                "Plastic",
                "Metal",
                "Wood",
                "Glass",
                "Ceramic",
                "Stone",
                "Liquid",
                "Gas",
                "Masonry",
                "Textile",
                "Paint/Coating",
                "Earth",
                "Generic",
                "Concrete",
            ]
        );
    }

    #[test]
    fn material_metadata_rejects_nul_and_negative_physical_values() {
        let bad_text = MaterialMetadata {
            comments: "bad\0text".into(),
            ..Default::default()
        };
        assert!(bad_text.validate().is_err());

        let bad_num = MaterialMetadata {
            shear_modulus: -1.0,
            ..Default::default()
        };
        assert!(bad_num.validate().is_err());

        let ok = MaterialMetadata {
            comments: "Fixture comment".into(),
            material_type: MaterialType::Metal,
            shear_modulus: 79.3,
            ..Default::default()
        };
        assert!(ok.validate().is_ok());
    }
}
