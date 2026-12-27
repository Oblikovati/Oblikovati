// SPDX-License-Identifier: GPL-2.0-only
//! Read the vertices of a `.ply` file, as text or as binary records.

use super::samples::{CM_PER_MILLIMETER, Sample, Samples, check_count};

const HEADER_END: &str = "end_header";
/// The vertex properties that a scan uses, in the order of `Layout::columns`.
const COLUMNS: [&str; 7] = ["x", "y", "z", "intensity", "red", "green", "blue"];

#[derive(Clone, Copy, PartialEq)]
enum Encoding {
    Text,
    LittleEndian,
    BigEndian,
}

#[derive(Clone, Copy)]
enum Scalar {
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    F32,
    F64,
}

struct Header {
    encoding: Encoding,
    vertices: usize,
    layout: Layout,
    body: usize,
}

/// The type of each vertex property, and the place of each used property.
#[derive(Default)]
struct Layout {
    scalars: Vec<Scalar>,
    columns: [Option<usize>; 7],
}

pub(super) fn read(bytes: &[u8]) -> Result<Samples, String> {
    let header = Header::parse(bytes)?;
    check_count(header.vertices)?;
    let body = &bytes[header.body..];
    match header.encoding {
        Encoding::Text => read_text(&header, body),
        _ => read_records(&header, body),
    }
}

impl Header {
    fn parse(bytes: &[u8]) -> Result<Self, String> {
        let (lines, body) = header_lines(bytes)?;
        let mut words = lines.iter().map(|line| line.split_whitespace().collect());
        let mut header = Self {
            encoding: Encoding::Text,
            vertices: 0,
            layout: Layout::default(),
            body,
        };
        let mut elements = 0;
        words.try_for_each(|words: Vec<&str>| header.take(&words, &mut elements))?;
        header.layout.check()?;
        Ok(header)
    }

    /// The vertices must come first, because only their records have a known length.
    fn take(&mut self, words: &[&str], elements: &mut usize) -> Result<(), String> {
        match words {
            ["format", name, ..] => self.encoding = encoding(name)?,
            ["element", "vertex", count] if *elements == 0 => {
                *elements = 1;
                let count_of = |_| format!("PLY vertex count {count:?}: expected a whole number");
                self.vertices = count.parse().map_err(count_of)?;
            }
            ["element", name, ..] if *elements == 0 => {
                return Err(format!("PLY element {name:?}: expected \"vertex\" first"));
            }
            ["element", ..] => *elements += 1,
            ["property", kind, .., name] if *elements == 1 => self.layout.add(kind, name)?,
            _ => {}
        }
        Ok(())
    }
}

/// The lines before `end_header`, and the place of the first byte after it.
fn header_lines(bytes: &[u8]) -> Result<(Vec<String>, usize), String> {
    if !bytes.starts_with(b"ply") {
        return Err("expected the PLY signature \"ply\"".into());
    }
    let (mut lines, mut place) = (Vec::new(), 0);
    for line in bytes.split_inclusive(|byte| *byte == b'\n') {
        place += line.len();
        let line = String::from_utf8_lossy(line).trim().to_owned();
        if line == HEADER_END {
            return Ok((lines, place));
        }
        lines.push(line);
    }
    Err(format!("PLY header: expected a line {HEADER_END:?}"))
}

fn encoding(name: &str) -> Result<Encoding, String> {
    match name {
        "ascii" => Ok(Encoding::Text),
        "binary_little_endian" => Ok(Encoding::LittleEndian),
        "binary_big_endian" => Ok(Encoding::BigEndian),
        _ => Err(format!(
            "PLY format {name:?}: expected ascii, binary_little_endian, or binary_big_endian"
        )),
    }
}

impl Layout {
    fn add(&mut self, kind: &str, name: &str) -> Result<(), String> {
        let scalar = Scalar::named(kind).ok_or_else(|| {
            format!("PLY vertex property {name:?} of type {kind:?}: expected a number type")
        })?;
        if let Some(column) = COLUMNS.iter().position(|column| *column == name) {
            self.columns[column] = Some(self.scalars.len());
        }
        self.scalars.push(scalar);
        Ok(())
    }

    fn check(&self) -> Result<(), String> {
        match self.columns[..3].iter().position(Option::is_none) {
            Some(missing) => Err(format!(
                "PLY vertex: expected the property {:?}",
                COLUMNS[missing]
            )),
            None => Ok(()),
        }
    }

    /// The end of each property in the bytes of a record.
    fn ends(&self) -> Vec<usize> {
        let ends = self.scalars.iter().scan(0, |end, scalar| {
            *end += scalar.size();
            Some(*end)
        });
        ends.collect()
    }

    fn sample(&self, value: impl Fn(usize) -> Option<f64>) -> Option<Sample> {
        let [x, y, z, intensity, red, green, blue] = self.columns;
        let color = |place: Option<usize>| {
            let place = place?;
            Some((value(place)? / self.scalars[place].white() * 255.).round() as u8)
        };
        let rgb = [color(red), color(green), color(blue)];
        Some(Sample {
            at: [value(x?)?, value(y?)?, value(z?)?],
            color: rgb[0].zip(rgb[1]).zip(rgb[2]).map(|((r, g), b)| [r, g, b]),
            intensity: intensity.and_then(&value).map(|value| value as f32),
        })
    }
}

fn read_text(header: &Header, body: &[u8]) -> Result<Samples, String> {
    let mut samples = Samples::in_unit(CM_PER_MILLIMETER);
    let text = String::from_utf8_lossy(body);
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    for row in 0..header.vertices {
        let line = lines.next().unwrap_or_default();
        let fields: Vec<&str> = line.split_whitespace().collect();
        let value = |place: usize| fields.get(place)?.parse::<f64>().ok();
        let sample = header.layout.sample(value);
        samples.push(sample.ok_or_else(|| {
            format!(
                "PLY vertex {row} {line:?}: expected {} numbers",
                header.layout.scalars.len()
            )
        })?)?;
    }
    Ok(samples)
}

fn read_records(header: &Header, body: &[u8]) -> Result<Samples, String> {
    let mut samples = Samples::in_unit(CM_PER_MILLIMETER);
    let big = header.encoding == Encoding::BigEndian;
    let ends = header.layout.ends();
    let stride = ends.last().copied().unwrap_or(1);
    let records = body.chunks_exact(stride).take(header.vertices);
    if records.len() < header.vertices {
        return Err(format!(
            "PLY body of {} bytes: expected {} records of {stride} bytes",
            body.len(),
            header.vertices
        ));
    }
    for record in records {
        decode_ply_sample(header, record, &ends, big)
            .map_or(Ok(()), |sample| samples.push(sample))?;
    }
    Ok(samples)
}

fn decode_ply_sample(header: &Header, record: &[u8], ends: &[usize], big: bool) -> Option<Sample> {
    let scalars = &header.layout.scalars;
    header.layout.sample(|place| {
        let scalar = scalars[place];
        scalar.value(&record[ends[place] - scalar.size()..ends[place]], big)
    })
}

impl Scalar {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "char" | "int8" => Self::I8,
            "uchar" | "uint8" => Self::U8,
            "short" | "int16" => Self::I16,
            "ushort" | "uint16" => Self::U16,
            "int" | "int32" => Self::I32,
            "uint" | "uint32" => Self::U32,
            "float" | "float32" => Self::F32,
            "double" | "float64" => Self::F64,
            _ => return None,
        })
    }

    fn size(self) -> usize {
        match self {
            Self::I8 | Self::U8 => 1,
            Self::I16 | Self::U16 => 2,
            Self::I32 | Self::U32 | Self::F32 => 4,
            Self::F64 => 8,
        }
    }

    /// The value of a full color channel. A color of a float type goes from 0 to 1.
    fn white(self) -> f64 {
        match self {
            Self::I8 | Self::U8 => f64::from(u8::MAX),
            Self::I16 | Self::U16 => f64::from(u16::MAX),
            Self::I32 | Self::U32 => f64::from(u32::MAX),
            Self::F32 | Self::F64 => 1.,
        }
    }

    /// `None` when `field` does not have the size of this type.
    fn value(self, field: &[u8], big: bool) -> Option<f64> {
        Some(match self {
            Self::I8 => f64::from(i8::from_le_bytes(ordered(field, big)?)),
            Self::U8 => f64::from(u8::from_le_bytes(ordered(field, big)?)),
            Self::I16 => f64::from(i16::from_le_bytes(ordered(field, big)?)),
            Self::U16 => f64::from(u16::from_le_bytes(ordered(field, big)?)),
            Self::I32 => f64::from(i32::from_le_bytes(ordered(field, big)?)),
            Self::U32 => f64::from(u32::from_le_bytes(ordered(field, big)?)),
            Self::F32 => f64::from(f32::from_le_bytes(ordered(field, big)?)),
            Self::F64 => f64::from_le_bytes(ordered(field, big)?),
        })
    }
}

/// The bytes of a field with the least significant byte first.
fn ordered<const SIZE: usize>(field: &[u8], big: bool) -> Option<[u8; SIZE]> {
    let mut bytes: [u8; SIZE] = field.try_into().ok()?;
    if big {
        bytes.reverse();
    }
    Some(bytes)
}
