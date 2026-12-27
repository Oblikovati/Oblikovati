// SPDX-License-Identifier: GPL-2.0-only
//! The length unit that the coordinate system of a `.las` file declares. A survey in feet would
//! otherwise come in with the wrong size.

use super::las::{Header, f64_at, u16_at};

const RECORD_HEADER: usize = 54;
const OWNER: &[u8] = b"LASF_Projection";
const WKT: u16 = 2112;
const GEO_KEYS: u16 = 34735;
const GEO_NUMBERS: u16 = 34736;
const LINEAR_UNIT: u16 = 3076;
const LINEAR_UNIT_SIZE: u16 = 3077;
const OWN_UNIT: u16 = 32767;
const US_SURVEY_FOOT: f64 = 1200. / 3937.;

/// Meters for each unit of the file, or `None` when the file does not declare a length unit.
pub(super) fn declared_metres(bytes: &[u8], header: &Header) -> Option<f64> {
    let records = projection_records(bytes, header);
    let payload = |id| {
        records
            .iter()
            .find(|record| record.0 == id)
            .map(|record| record.1)
    };
    let text = payload(WKT).map(String::from_utf8_lossy);
    let metres = text
        .and_then(|text| metres_in_text(&text))
        .or_else(|| metres_in_keys(payload(GEO_KEYS)?, payload(GEO_NUMBERS).unwrap_or_default()));
    metres.filter(|metres| metres.is_normal() && *metres > 0.)
}

fn projection_records<'a>(bytes: &'a [u8], header: &Header) -> Vec<(u16, &'a [u8])> {
    let mut place = header.size;
    let mut found = Vec::new();
    for _ in 0..header.extra_records {
        let Some((owner, id, payload)) = record_at(bytes, place) else {
            break;
        };
        place += RECORD_HEADER + payload.len();
        if owner.starts_with(OWNER) {
            found.push((id, payload));
        }
    }
    found
}

fn record_at(bytes: &[u8], place: usize) -> Option<(&[u8], u16, &[u8])> {
    let head = bytes.get(place..place.checked_add(RECORD_HEADER)?)?;
    let body = place + RECORD_HEADER;
    let payload = bytes.get(body..body + usize::from(u16_at(head, 20)?))?;
    Some((&head[2..18], u16_at(head, 18)?, payload))
}

/// Only a projected system has a length unit. Its last unit is the one of the coordinates; an
/// earlier one is the angle unit of the geographic system in it.
fn metres_in_text(text: &str) -> Option<f64> {
    let text = text.to_ascii_uppercase();
    if !text.contains("PROJCRS") && !text.contains("PROJCS") {
        return None;
    }
    let (_, unit) = text
        .rsplit_once("LENGTHUNIT[")
        .or_else(|| text.rsplit_once("UNIT["))?;
    let after_name = unit.split('"').nth(2)?;
    let factor = after_name.trim_start_matches(',');
    factor.split([',', ']']).next()?.trim().parse().ok()
}

fn metres_in_keys(keys: &[u8], numbers: &[u8]) -> Option<f64> {
    let value_of = |wanted: u16| {
        let count = usize::from(u16_at(keys, 6)?);
        let mut entries = (1..=count).map(|entry| entry * 8);
        let entry = entries.find(|entry| u16_at(keys, *entry) == Some(wanted))?;
        u16_at(keys, entry + 6)
    };
    match value_of(LINEAR_UNIT)? {
        9001 => Some(1.),
        9002 => Some(0.3048),
        9003 => Some(US_SURVEY_FOOT),
        OWN_UNIT => f64_at(numbers, usize::from(value_of(LINEAR_UNIT_SIZE)?) * 8),
        _ => None,
    }
}
