// SPDX-License-Identifier: GPL-2.0-only
//! The argument names of a contract type, read from the type itself.
//!
//! A second list of the names in the host can lose a new argument of the contract, and then the
//! argument has no effect and no message. serde gives the names and the JSON type of each field,
//! thus the contract stays the only list (#4405).
use serde::{
    Deserializer,
    de::{
        DeserializeOwned, DeserializeSeed, Error as _, MapAccess, Visitor,
        value::{Error, StrDeserializer},
    },
};

/// The name and the JSON type of each argument.
pub(crate) type ContractFields = Vec<(&'static str, &'static str)>;

/// The arguments of the contract type `T`, in its order.
///
/// Example: `fields_of::<featureargs::Untrim>()` has `("surface", "string")`.
pub(crate) fn fields_of<T: DeserializeOwned>() -> ContractFields {
    let mut names: &'static [&'static str] = &[];
    // The probe never gives a value, thus each read ends with an error that has no meaning.
    let _ = T::deserialize(NameProbe(&mut names));
    let typed = names.iter().map(|name| (*name, json_type::<T>(name)));
    typed.collect()
}

fn json_type<T: DeserializeOwned>(name: &'static str) -> &'static str {
    let mut found = "object";
    let _ = T::deserialize(FieldProbe(name, &mut found));
    found
}

fn no_value() -> Error {
    Error::custom("a probe has no value")
}

/// Takes the field names that a structure gives to its reader.
struct NameProbe<'a>(&'a mut &'static [&'static str]);

impl<'de> Deserializer<'de> for NameProbe<'_> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
        Err(no_value())
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        fields: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Error> {
        *self.0 = fields;
        Err(no_value())
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option
        unit unit_struct newtype_struct seq tuple tuple_struct map enum identifier ignored_any
    }
}

/// A structure with one field, whose value is a [`TypeProbe`].
struct FieldProbe<'a>(&'static str, &'a mut &'static str);

impl<'de> Deserializer<'de> for FieldProbe<'_> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_map(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option
        unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier
        ignored_any
    }
}

impl<'de> MapAccess<'de> for FieldProbe<'_> {
    type Error = Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Error> {
        seed.deserialize(StrDeserializer::new(self.0)).map(Some)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, Error> {
        seed.deserialize(TypeProbe(self.1))
    }
}

/// Keeps the JSON type that the reader of a field asks for.
struct TypeProbe<'a>(&'a mut &'static str);

macro_rules! json_types {
    ($($json:literal: $($method:ident)*;)*) => { $($(
        fn $method<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
            *self.0 = $json;
            Err(no_value())
        }
    )*)* };
}

impl<'de> Deserializer<'de> for TypeProbe<'_> {
    type Error = Error;

    json_types! {
        "boolean": deserialize_bool;
        "integer": deserialize_i8 deserialize_i16 deserialize_i32 deserialize_i64
            deserialize_u8 deserialize_u16 deserialize_u32 deserialize_u64;
        "number": deserialize_f32 deserialize_f64;
        "string": deserialize_char deserialize_str deserialize_string deserialize_identifier;
        "array": deserialize_seq deserialize_bytes deserialize_byte_buf;
        "object": deserialize_any deserialize_map deserialize_unit deserialize_ignored_any;
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_unit(visitor)
    }

    fn deserialize_tuple<V: Visitor<'de>>(self, _: usize, visitor: V) -> Result<V::Value, Error> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: usize,
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_map(visitor)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        self.deserialize_str(visitor)
    }
}
