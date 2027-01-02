// SPDX-License-Identifier: GPL-2.0-only
//! Private `.opd` YAML codec for `sketchSettings` on [`RawDocumentPackage`].

use oblikovati_api::types::SketchSettings;
use oblikovati_storage::{PackageCodecError, RawDocumentPackage};
use serde::Deserialize;
use serde_yaml_ng::{Mapping, Value};

/// Restore explicit settings, keeping absent/null records distinct from document defaults.
pub(crate) fn restore_sketch_settings(
    package: &RawDocumentPackage,
) -> Result<Option<SketchSettings>, PackageCodecError> {
    let Some(section) = package
        .root()
        .get("sketchSettings")
        .filter(|value| !value.is_null())
    else {
        return Ok(None);
    };
    let settings = serde_yaml_ng::from_value(section.clone()).map_err(|error| {
        PackageCodecError(format!(
            "sketchSettings {section:?}: expected a typed authoring record: {error}"
        ))
    })?;
    require_finite_spacing(&settings)?;
    Ok(Some(settings))
}

/// Replace known settings while retaining extension fields and all other package sections.
pub(crate) fn with_sketch_settings(
    package: &RawDocumentPackage,
    settings: Option<&SketchSettings>,
) -> Result<RawDocumentPackage, PackageCodecError> {
    if restore_sketch_settings(package)?.as_ref() == settings {
        return Ok(package.clone());
    }
    let mut candidate = package.clone();
    candidate.root_mut().remove("sketchSettings");
    if let Some(settings) = settings {
        candidate.root_mut().insert(
            "sketchSettings".into(),
            Value::Mapping(updated_sketch_settings(package, settings)?),
        );
    }
    Ok(candidate)
}

fn updated_sketch_settings(
    package: &RawDocumentPackage,
    settings: &SketchSettings,
) -> Result<Mapping, PackageCodecError> {
    require_finite_spacing(settings)?;
    let mut section = existing_settings_mapping(package);
    for name in sketch_setting_names()? {
        section.remove(Value::String((*name).to_owned()));
    }
    let encoded = serde_yaml_ng::to_value(settings)
        .map_err(|err| PackageCodecError(format!("sketchSettings encode failed: {err}")))?;
    section.extend(
        encoded
            .as_mapping()
            .expect("SketchSettings serializes as a struct")
            .clone(),
    );
    Ok(section)
}

fn existing_settings_mapping(package: &RawDocumentPackage) -> Mapping {
    package
        .root()
        .get("sketchSettings")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default()
}

fn require_finite_spacing(settings: &SketchSettings) -> Result<(), PackageCodecError> {
    for (name, spacing) in [
        ("xSnapSpacing", settings.x_snap_spacing),
        ("ySnapSpacing", settings.y_snap_spacing),
    ] {
        if !spacing.is_finite() {
            return Err(PackageCodecError(format!(
                "sketchSettings {name} {spacing:?}: expected finite centimetres"
            )));
        }
    }
    Ok(())
}

fn sketch_setting_names() -> Result<&'static [&'static str], PackageCodecError> {
    let mut names = None;
    let _ = SketchSettings::deserialize(SketchSettingsFieldNames(&mut names));
    names.ok_or_else(|| PackageCodecError("sketchSettings: expected a serde struct".into()))
}

struct SketchSettingsFieldNames<'a>(&'a mut Option<&'static [&'static str]>);

impl<'de> serde::Deserializer<'de> for SketchSettingsFieldNames<'_> {
    type Error = serde::de::value::Error;

    fn deserialize_struct<V>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        _visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        *self.0 = Some(fields);
        Err(serde::de::Error::custom("field names captured"))
    }

    fn deserialize_any<V>(self, _visitor: V) -> Result<V::Value, Self::Error>
    where
        V: serde::de::Visitor<'de>,
    {
        Err(serde::de::Error::custom("expected a struct"))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string bytes
        byte_buf option unit unit_struct newtype_struct seq tuple tuple_struct
        map enum identifier ignored_any
    }
}
