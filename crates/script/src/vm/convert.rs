// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value as JsonValue};
const MAX_DEPTH: usize = 64;
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;
pub(super) fn arguments(table: Table) -> mlua::Result<Vec<u8>> {
    let converted = to_json(Value::Table(table), 0)?;
    serde_json::to_vec(&converted).map_err(failure)
}
pub(super) fn reply(lua: &Lua, bytes: &[u8]) -> mlua::Result<Value> {
    if bytes.is_empty() {
        return lua.create_table().map(Value::Table);
    }
    let mut de = serde_json::Deserializer::from_slice(bytes);
    let value = LuaJsonSeed { lua, depth: 0 }
        .deserialize(&mut de)
        .map_err(failure)?;
    de.end().map_err(failure)?;
    Ok(value)
}
fn require_depth(depth: usize) -> mlua::Result<()> {
    if depth > MAX_DEPTH {
        return Err(failure(format!(
            "table depth {depth}: expected at most {MAX_DEPTH}, with no cycles"
        )));
    }
    Ok(())
}
fn to_json(value: Value, depth: usize) -> mlua::Result<JsonValue> {
    require_depth(depth)?;
    match value {
        Value::Nil => Ok(JsonValue::Null),
        Value::Boolean(boolean) => Ok(JsonValue::Bool(boolean)),
        Value::String(text) => Ok(JsonValue::String(text.to_string_lossy())),
        Value::Integer(integer) => number_to_json(integer as f64),
        Value::Number(number) => number_to_json(number),
        Value::Table(table) => table_to_json(table, depth),
        other => Err(failure(format!(
            "Lua {}: expected nil, boolean, number, string or table",
            other.type_name()
        ))),
    }
}
fn number_to_json(number: f64) -> mlua::Result<JsonValue> {
    if !number.is_finite() {
        return Err(failure(format!(
            "Lua number {number}: expected finite JSON number"
        )));
    }
    // Lua 5.1 has only doubles. Large whole-valued physical scalars remain floats;
    // the canonical typed host rejects floating tokens for integer ID fields (#3563).
    if number.fract() == 0.0 && number.abs() <= MAX_SAFE_INTEGER as f64 {
        return Ok(JsonValue::Number(Number::from(number as i64)));
    }
    Number::from_f64(number)
        .map(JsonValue::Number)
        .ok_or_else(|| failure(format!("number {number}: expected finite JSON number")))
}
fn table_to_json(table: Table, depth: usize) -> mlua::Result<JsonValue> {
    let entries: Vec<(Value, Value)> = table.pairs().collect::<mlua::Result<_>>()?;
    if !entries.is_empty()
        && entries
            .iter()
            .all(|(key, _)| sequence_index(key, entries.len()))
    {
        return sequence_to_json(&table, entries.len(), depth);
    }
    object_to_json(entries, depth)
}
fn sequence_index(key: &Value, length: usize) -> bool {
    match key {
        Value::Integer(index) => *index >= 1 && (*index as u64) <= length as u64,
        Value::Number(index) => index.fract() == 0.0 && *index >= 1.0 && *index <= length as f64,
        _ => false,
    }
}
fn sequence_to_json(table: &Table, length: usize, depth: usize) -> mlua::Result<JsonValue> {
    let mut values = Vec::with_capacity(length);
    for index in 1..=length {
        values.push(to_json(table.raw_get(index)?, depth + 1)?);
    }
    Ok(JsonValue::Array(values))
}
fn object_to_json(entries: Vec<(Value, Value)>, depth: usize) -> mlua::Result<JsonValue> {
    let mut object = Map::new();
    for (key, value) in entries {
        let key = object_key(key)?;
        if object.contains_key(&key) {
            return Err(failure(format!(
                "table key {key:?}: expected unique JSON object keys"
            )));
        }
        object.insert(key, to_json(value, depth + 1)?);
    }
    Ok(JsonValue::Object(object))
}
fn object_key(key: Value) -> mlua::Result<String> {
    match key {
        Value::String(text) => Ok(text.to_string_lossy()),
        Value::Integer(integer) => Ok(integer.to_string()),
        Value::Number(number) if number.is_finite() => Ok(number.to_string()),
        Value::Boolean(boolean) => Ok(boolean.to_string()),
        other => Err(failure(format!(
            "Lua key {}: expected string, finite number or boolean",
            other.type_name()
        ))),
    }
}
struct LuaJsonSeed<'a> {
    lua: &'a Lua,
    depth: usize,
}

impl<'de> DeserializeSeed<'de> for LuaJsonSeed<'_> {
    type Value = Value;

    fn deserialize<D: de::Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        require_depth(self.depth).map_err(de::Error::custom)?;
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for LuaJsonSeed<'_> {
    type Value = Value;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a canonical JSON value")
    }

    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Nil)
    }

    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Boolean(v))
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Value, E> {
        if v.unsigned_abs() > MAX_SAFE_INTEGER as u64 {
            return Err(E::custom(format!(
                "JSON integer {v}: expected exact Lua identifier within ±{MAX_SAFE_INTEGER}"
            )));
        }
        Ok(Value::Number(v as f64))
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Value, E> {
        if v > MAX_SAFE_INTEGER as u64 {
            return Err(E::custom(format!(
                "JSON integer {v}: expected exact Lua identifier within ±{MAX_SAFE_INTEGER}"
            )));
        }
        Ok(Value::Number(v as f64))
    }

    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Value, E> {
        if !v.is_finite() {
            return Err(E::custom(format!(
                "JSON number {v}: expected finite Lua number"
            )));
        }
        Ok(Value::Number(v))
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Value, E> {
        self.lua
            .create_string(v)
            .map(Value::String)
            .map_err(E::custom)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let table = self
            .lua
            .create_table_with_capacity(seq.size_hint().unwrap_or(0), 0)
            .map_err(de::Error::custom)?;
        let mut index = 1usize;
        while let Some(elem) = seq.next_element_seed(LuaJsonSeed {
            lua: self.lua,
            depth: self.depth + 1,
        })? {
            table.raw_set(index, elem).map_err(de::Error::custom)?;
            index += 1;
        }
        Ok(Value::Table(table))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let Some(first_key) = map.next_key::<String>()? else {
            return self
                .lua
                .create_table()
                .map(Value::Table)
                .map_err(de::Error::custom);
        };
        if first_key == "$serde_json::private::Number" {
            let token: String = map.next_value()?;
            return parse_json_number_token(&token).map_err(de::Error::custom);
        }
        visit_object_entries(self.lua, self.depth, first_key, map)
    }
}

fn visit_object_entries<'de, A: MapAccess<'de>>(
    lua: &Lua,
    depth: usize,
    first_key: String,
    mut map: A,
) -> Result<Value, A::Error> {
    let cap = map.size_hint().unwrap_or(0).saturating_add(1);
    let table = lua
        .create_table_with_capacity(0, cap)
        .map_err(de::Error::custom)?;
    insert_map_entry(&table, lua, depth + 1, first_key, &mut map)?;
    while let Some(key) = map.next_key::<String>()? {
        insert_map_entry(&table, lua, depth + 1, key, &mut map)?;
    }
    Ok(Value::Table(table))
}

fn insert_map_entry<'de, A: MapAccess<'de>>(
    table: &mlua::Table,
    lua: &Lua,
    depth: usize,
    key: String,
    map: &mut A,
) -> Result<(), A::Error> {
    let value = map.next_value_seed(LuaJsonSeed { lua, depth })?;
    table.raw_set(key, value).map_err(de::Error::custom)
}

fn parse_json_number_token(token: &str) -> Result<Value, String> {
    let is_float_token = token.contains(['.', 'e', 'E']);
    let floating: f64 = token
        .parse()
        .map_err(|_| format!("JSON number {token}: expected finite Lua number"))?;
    if !floating.is_finite() {
        return Err(format!("JSON number {token}: expected finite Lua number"));
    }
    if !is_float_token && floating.abs() > MAX_SAFE_INTEGER as f64 {
        return Err(format!(
            "JSON integer {token}: expected exact Lua identifier within ±{MAX_SAFE_INTEGER}"
        ));
    }
    Ok(Value::Number(floating))
}
