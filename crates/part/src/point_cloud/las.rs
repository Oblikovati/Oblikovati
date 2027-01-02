// SPDX-License-Identifier: GPL-2.0-only
//! Read the point records of an uncompressed ASPRS `.las` file.

use super::{
    las_unit::declared_metres,
    samples::{Sample, Samples, check_count},
};

/// The header fields that are used end here in all versions of the format.
const HEADER_SIZE: usize = 227;
const LONG_COUNT: usize = 247;
const COMPRESSED: u8 = 0x80;
const CM_PER_METRE: f64 = 100.;
const METRES_PER_MILLIMETER: f64 = 0.001;

pub(super) struct Header {
    pub(super) size: usize,
    pub(super) extra_records: u32,
    first_point: usize,
    format: u8,
    record_length: usize,
    points: usize,
    scale: [f64; 3],
    offset: [f64; 3],
}

pub(super) fn read(bytes: &[u8]) -> Result<Samples, String> {
    let header = Header::parse(bytes)?;
    check_count(header.points)?;
    let records = las_records(bytes, &header)?;
    let metres = declared_metres(bytes, &header).unwrap_or_else(|| header.usual_metres());
    let mut samples = Samples::in_unit(metres * CM_PER_METRE);
    for record in records {
        header
            .sample(record)
            .map_or(Ok(()), |sample| samples.push(sample))?;
    }
    Ok(samples)
}

fn las_records<'a>(bytes: &'a [u8], header: &Header) -> Result<Vec<&'a [u8]>, String> {
    let records = bytes.get(header.first_point..).unwrap_or_default();
    let chunks: Vec<_> = records
        .chunks_exact(header.record_length)
        .take(header.points)
        .collect();
    if chunks.len() < header.points {
        return Err(format!(
            "LAS file of {} bytes: expected {} records of {} bytes from byte {}",
            bytes.len(),
            header.points,
            header.record_length,
            header.first_point
        ));
    }
    Ok(chunks)
}

impl Header {
    fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < HEADER_SIZE || !bytes.starts_with(b"LASF") {
            return Err(format!(
                "LAS header of {} bytes: expected the signature \"LASF\" and {HEADER_SIZE} bytes",
                bytes.len()
            ));
        }
        let header = Self::fields(bytes).ok_or("LAS header: expected complete fields")?;
        header.check()?;
        Ok(header)
    }

    fn fields(bytes: &[u8]) -> Option<Self> {
        Some(Self {
            size: usize::from(u16_at(bytes, 94)?),
            first_point: u32_at(bytes, 96)? as usize,
            extra_records: u32_at(bytes, 100)?,
            format: *bytes.get(104)?,
            record_length: usize::from(u16_at(bytes, 105)?),
            points: point_count(bytes)?,
            scale: triple_at(bytes, 131)?,
            offset: triple_at(bytes, 155)?,
        })
    }

    fn check(&self) -> Result<(), String> {
        if self.format & COMPRESSED != 0 {
            return Err(
                "compressed LAS points are not supported yet; expected point formats 0 to 10"
                    .into(),
            );
        }
        let needed = self.color_place().map_or(12, |place| place + 6);
        if self.format > 10 || self.record_length < needed {
            return Err(format!(
                "LAS point format {} with records of {} bytes: expected format 0 to 10 and at least {needed} bytes",
                self.format, self.record_length
            ));
        }
        Ok(())
    }

    /// The convention is meters. No scanner has steps of one meter, thus a file with such steps
    /// is in millimeters.
    fn usual_metres(&self) -> f64 {
        match self.scale.iter().all(|step| *step >= 1.) {
            true => METRES_PER_MILLIMETER,
            false => 1.,
        }
    }

    fn color_place(&self) -> Option<usize> {
        match self.format {
            2 => Some(20),
            3 | 5 => Some(28),
            7 | 8 | 10 => Some(30),
            _ => None,
        }
    }

    fn sample(&self, record: &[u8]) -> Option<Sample> {
        let steps = [i32_at(record, 0)?, i32_at(record, 4)?, i32_at(record, 8)?];
        let at = |axis: usize| f64::from(steps[axis]) * self.scale[axis] + self.offset[axis];
        // The high byte of a 16-bit channel is its value with 8 bits.
        let channel = |place| u16_at(record, place).map(|value| (value >> 8) as u8);
        let color = self
            .color_place()
            .and_then(|place| Some([channel(place)?, channel(place + 2)?, channel(place + 4)?]));
        Some(Sample {
            at: std::array::from_fn(at),
            color,
            intensity: u16_at(record, 12).map(f32::from),
        })
    }
}

/// Version 1.4 has a second count with 64 bits; the first one is then zero for a large file.
fn point_count(bytes: &[u8]) -> Option<usize> {
    let count = u32_at(bytes, 107)?;
    if count != 0 || [bytes[24], bytes[25]] < [1, 4] {
        return Some(count as usize);
    }
    let long = u64::from_le_bytes(field(bytes, LONG_COUNT)?);
    usize::try_from(long).ok()
}

fn field<const SIZE: usize>(bytes: &[u8], place: usize) -> Option<[u8; SIZE]> {
    bytes.get(place..place.checked_add(SIZE)?)?.try_into().ok()
}

pub(super) fn u16_at(bytes: &[u8], place: usize) -> Option<u16> {
    field(bytes, place).map(u16::from_le_bytes)
}

fn u32_at(bytes: &[u8], place: usize) -> Option<u32> {
    field(bytes, place).map(u32::from_le_bytes)
}

fn i32_at(bytes: &[u8], place: usize) -> Option<i32> {
    field(bytes, place).map(i32::from_le_bytes)
}

pub(super) fn f64_at(bytes: &[u8], place: usize) -> Option<f64> {
    field(bytes, place).map(f64::from_le_bytes)
}

fn triple_at(bytes: &[u8], place: usize) -> Option<[f64; 3]> {
    Some([
        f64_at(bytes, place)?,
        f64_at(bytes, place + 8)?,
        f64_at(bytes, place + 16)?,
    ])
}
