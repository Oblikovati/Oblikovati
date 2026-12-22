// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `threads.tableQuery` and `threads.resolve` (2 methods).
//! Ports Go legacy's `thread_catalog.go`, `thread_tables.go`, and `thread_spec.go`.
use oblikovati_api::{Error, wire::*};

/// All `threads.*` wire methods.
pub const THREAD_API_METHODS: [&str; 2] = [METHOD_THREADS_RESOLVE, METHOD_THREADS_TABLE_QUERY];

const INCH_PER_MM: f64 = 25.4;

struct ThreadSizeEntry {
    name: &'static str,
    imperial: bool,
    pitches: &'static [f64],
}

const METRIC_SIZES: &[ThreadSizeEntry] = &[
    ThreadSizeEntry {
        name: "M2",
        imperial: false,
        pitches: &[0.4, 0.25],
    },
    ThreadSizeEntry {
        name: "M2.5",
        imperial: false,
        pitches: &[0.45, 0.35],
    },
    ThreadSizeEntry {
        name: "M3",
        imperial: false,
        pitches: &[0.5, 0.35],
    },
    ThreadSizeEntry {
        name: "M4",
        imperial: false,
        pitches: &[0.7, 0.5],
    },
    ThreadSizeEntry {
        name: "M5",
        imperial: false,
        pitches: &[0.8, 0.5],
    },
    ThreadSizeEntry {
        name: "M6",
        imperial: false,
        pitches: &[1.0, 0.75],
    },
    ThreadSizeEntry {
        name: "M8",
        imperial: false,
        pitches: &[1.25, 1.0],
    },
    ThreadSizeEntry {
        name: "M10",
        imperial: false,
        pitches: &[1.5, 1.25, 1.0],
    },
    ThreadSizeEntry {
        name: "M12",
        imperial: false,
        pitches: &[1.75, 1.5, 1.25],
    },
    ThreadSizeEntry {
        name: "M16",
        imperial: false,
        pitches: &[2.0, 1.5],
    },
    ThreadSizeEntry {
        name: "M20",
        imperial: false,
        pitches: &[2.5, 1.5],
    },
    ThreadSizeEntry {
        name: "M24",
        imperial: false,
        pitches: &[3.0, 2.0],
    },
];

const ANSI_SIZES: &[ThreadSizeEntry] = &[
    ThreadSizeEntry {
        name: "#4",
        imperial: true,
        pitches: &[INCH_PER_MM / 40.0, INCH_PER_MM / 48.0],
    },
    ThreadSizeEntry {
        name: "#6",
        imperial: true,
        pitches: &[INCH_PER_MM / 32.0, INCH_PER_MM / 40.0],
    },
    ThreadSizeEntry {
        name: "#8",
        imperial: true,
        pitches: &[INCH_PER_MM / 32.0, INCH_PER_MM / 36.0],
    },
    ThreadSizeEntry {
        name: "#10",
        imperial: true,
        pitches: &[INCH_PER_MM / 24.0, INCH_PER_MM / 32.0],
    },
    ThreadSizeEntry {
        name: "1/4",
        imperial: true,
        pitches: &[INCH_PER_MM / 20.0, INCH_PER_MM / 28.0],
    },
    ThreadSizeEntry {
        name: "5/16",
        imperial: true,
        pitches: &[INCH_PER_MM / 18.0, INCH_PER_MM / 24.0],
    },
    ThreadSizeEntry {
        name: "3/8",
        imperial: true,
        pitches: &[INCH_PER_MM / 16.0, INCH_PER_MM / 24.0],
    },
    ThreadSizeEntry {
        name: "1/2",
        imperial: true,
        pitches: &[INCH_PER_MM / 13.0, INCH_PER_MM / 20.0],
    },
];

struct JisPipeEntry {
    size: &'static str,
    designation: &'static str,
    major_mm: f64,
    pitch_mm: f64,
}

const JIS_PIPE_SIZES: &[JisPipeEntry] = &[
    JisPipeEntry {
        size: "13.157",
        designation: "G 1/4",
        major_mm: 13.157,
        pitch_mm: INCH_PER_MM / 19.0,
    },
    JisPipeEntry {
        size: "16.662",
        designation: "G 3/8",
        major_mm: 16.662,
        pitch_mm: INCH_PER_MM / 19.0,
    },
    JisPipeEntry {
        size: "20.955",
        designation: "G 1/2",
        major_mm: 20.955,
        pitch_mm: INCH_PER_MM / 14.0,
    },
];

const COARSE_PITCH: &[(f64, f64)] = &[
    (2.0, 0.4),
    (2.5, 0.45),
    (3.0, 0.5),
    (3.5, 0.6),
    (4.0, 0.7),
    (5.0, 0.8),
    (6.0, 1.0),
    (8.0, 1.25),
    (10.0, 1.5),
    (12.0, 1.75),
    (14.0, 2.0),
    (16.0, 2.0),
    (18.0, 2.5),
    (20.0, 2.5),
    (24.0, 3.0),
];

pub(crate) fn dispatch(method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_THREADS_TABLE_QUERY => {
            let args: ThreadTableQueryArgs = if request.is_empty() {
                ThreadTableQueryArgs::default()
            } else {
                crate::host::decode_wire_arguments(method, request)?
            };
            table_query(args)
        }
        METHOD_THREADS_RESOLVE => resolve(crate::host::decode_wire_arguments(method, request)?),
        _ => Err(Error(format!("threads: unsupported method {method:?}"))),
    }
}

fn table_query(args: ThreadTableQueryArgs) -> Result<Vec<u8>, Error> {
    if is_jis_pipe_query(&args) {
        return jis_pipe_table_query(&args);
    }
    let mut out = ThreadTableQueryResult {
        thread_types: Some(vec!["ISO".into(), "ANSI".into(), "JIS".into()]),
        nominal_sizes: None,
        designations: None,
        classes: None,
    };
    if !args.thread_type.is_empty() {
        fill_standard_sizes(&args, &mut out)?;
    }
    if !args.designation.is_empty() {
        let parsed = parse_designation(&args.designation)?;
        out.classes = Some(classes_for_standard(&parsed.thread_type, args.internal)?);
    }
    crate::host::encode_wire_reply(&out)
}

fn resolve(args: ResolveThreadArgs) -> Result<Vec<u8>, Error> {
    if args.designation.trim().is_empty() {
        return Err(Error("threads.resolve: designation is required".into()));
    }
    let spec = parse_designation(&args.designation)?;
    crate::host::encode_wire_reply(&ThreadInfoResult {
        designation: spec.designation,
        thread_type: spec.thread_type,
        nominal_size: spec.nominal_size,
        class: args.class,
        metric: spec.metric,
        internal: args.internal,
        right_handed: spec.right_handed && !args.left_handed,
        tapered: args.tapered,
        pitch: spec.pitch,
        major_diameter: spec.major_diameter,
        minor_diameter: spec.minor_diameter,
        pitch_diameter: spec.pitch_diameter,
        tap_drill_diameter: spec.tap_drill_diameter,
    })
}

/// A JIS query names the pipe family, or the plain JIS family with a pipe nominal size.
fn is_jis_pipe_query(args: &ThreadTableQueryArgs) -> bool {
    let kind = args.thread_type.as_str();
    kind.eq_ignore_ascii_case("JIS Pipe Threads")
        || kind.eq_ignore_ascii_case("JIS Pipe")
        || (kind.eq_ignore_ascii_case("JIS")
            && JIS_PIPE_SIZES.iter().any(|p| p.size == args.nominal_size))
}

fn fill_standard_sizes(
    args: &ThreadTableQueryArgs,
    out: &mut ThreadTableQueryResult,
) -> Result<(), Error> {
    let sizes = sizes_for_standard(&args.thread_type)?;
    out.nominal_sizes = Some(sizes.iter().map(|s| s.name.to_string()).collect());
    if !args.nominal_size.is_empty() {
        out.designations = Some(size_designations(sizes, args)?);
    }
    Ok(())
}

fn size_designations(
    sizes: &[ThreadSizeEntry],
    args: &ThreadTableQueryArgs,
) -> Result<Vec<String>, Error> {
    let entry = sizes
        .iter()
        .find(|s| s.name == args.nominal_size)
        .ok_or_else(|| {
            Error(format!(
                "thread: {} has no size {:?}",
                args.thread_type, args.nominal_size
            ))
        })?;
    Ok(entry
        .pitches
        .iter()
        .map(|&p| format_designation(entry, p))
        .collect())
}

fn jis_pipe_table_query(args: &ThreadTableQueryArgs) -> Result<Vec<u8>, Error> {
    let types = ["ISO", "ANSI", "JIS", "JIS Pipe Threads"].map(String::from);
    let sizes = JIS_PIPE_SIZES.iter().map(|p| p.size.to_owned()).collect();
    let designations = lookup_jis_pipe_designation(&args.nominal_size)?;
    crate::host::encode_wire_reply(&ThreadTableQueryResult {
        thread_types: Some(types.to_vec()),
        nominal_sizes: Some(sizes),
        designations,
        classes: Some(vec!["A".into(), "B".into()]),
    })
}

fn lookup_jis_pipe_designation(nominal: &str) -> Result<Option<Vec<String>>, Error> {
    if nominal.is_empty() {
        return Ok(None);
    }
    let pipe = JIS_PIPE_SIZES
        .iter()
        .find(|p| p.size == nominal)
        .ok_or_else(|| Error(format!("thread: JIS Pipe has no size {nominal:?}")))?;
    Ok(Some(vec![pipe.designation.to_owned()]))
}

fn sizes_for_standard(thread_type: &str) -> Result<&'static [ThreadSizeEntry], Error> {
    match thread_type {
        "ISO" | "JIS" => Ok(METRIC_SIZES),
        "ANSI" => Ok(ANSI_SIZES),
        other => Err(Error(format!(
            "thread: unknown thread type {other:?} (want one of [\"ISO\", \"ANSI\", \"JIS\"])"
        ))),
    }
}

fn classes_for_standard(thread_type: &str, internal: bool) -> Result<Vec<String>, Error> {
    match (thread_type, internal) {
        ("ISO" | "JIS", true) => Ok(vec!["6H".into()]),
        ("ISO" | "JIS", false) => Ok(vec!["6g".into()]),
        ("ANSI", true) => Ok(vec!["2B".into(), "3B".into()]),
        ("ANSI", false) => Ok(vec!["2A".into(), "3A".into()]),
        (other, _) => Err(Error(format!("thread: unknown thread type {other:?}"))),
    }
}

fn format_designation(entry: &ThreadSizeEntry, pitch: f64) -> String {
    if entry.imperial {
        let tpi = (INCH_PER_MM / pitch + 0.5) as i64;
        format!("{}-{tpi}", entry.name)
    } else {
        format!("{}x{pitch}", entry.name)
    }
}

struct ParsedThread {
    designation: String,
    thread_type: String,
    nominal_size: String,
    metric: bool,
    right_handed: bool,
    pitch: f64,
    major_diameter: f64,
    minor_diameter: f64,
    pitch_diameter: f64,
    tap_drill_diameter: f64,
}

/// Split a trailing `-LH` hand suffix from a designation: `("M8x1.25", false)` for `M8x1.25-LH`.
fn split_thread_hand(raw: &str) -> (&str, bool) {
    let body = raw.trim();
    let cut = body.len().saturating_sub(3);
    match body.get(cut..) {
        Some(tail) if body.len() >= 3 && tail.eq_ignore_ascii_case("-LH") => (&body[..cut], false),
        _ => (body, true),
    }
}

fn parse_designation(raw: &str) -> Result<ParsedThread, Error> {
    let (body, right_handed) = split_thread_hand(raw);
    if body.is_empty() {
        return Err(Error("thread: empty designation".into()));
    }
    if let Some(parsed) = try_parse_jis_pipe(raw, body, right_handed) {
        return Ok(parsed);
    }
    let first = body.as_bytes()[0];
    if first == b'#' || first.is_ascii_digit() {
        parse_imperial(raw, body, right_handed)
    } else if first == b'M' || first == b'm' {
        parse_metric(raw, &body[1..], right_handed)
    } else {
        Err(Error(format!(
            "thread: unrecognised designation {raw:?} (want metric M8x1.25 or inch 1/4-20)"
        )))
    }
}

fn try_parse_jis_pipe(raw: &str, body: &str, right_handed: bool) -> Option<ParsedThread> {
    let pipe = JIS_PIPE_SIZES
        .iter()
        .find(|p| p.designation.eq_ignore_ascii_case(body))?;
    Some(ParsedThread {
        designation: raw.into(),
        thread_type: "JIS Pipe Threads".into(),
        nominal_size: pipe.size.into(),
        metric: true,
        right_handed,
        pitch: pipe.pitch_mm,
        major_diameter: pipe.major_mm,
        minor_diameter: pipe.major_mm - 1.0825 * pipe.pitch_mm,
        pitch_diameter: pipe.major_mm - 0.6495 * pipe.pitch_mm,
        tap_drill_diameter: pipe.major_mm - pipe.pitch_mm,
    })
}

fn parse_imperial(raw: &str, body: &str, right_handed: bool) -> Result<ParsedThread, Error> {
    let Some(dash) = body.rfind('-') else {
        return Err(Error(format!(
            "thread: inch designation {raw:?} needs a TPI ('1/4-20')"
        )));
    };
    let size_str = body[..dash].trim();
    let tpi_str = body[dash + 1..].trim();
    let tpi: f64 = tpi_str
        .parse()
        .map_err(|_| Error(format!("thread: bad TPI in {raw:?}")))?;
    if !tpi.is_finite() || tpi <= 0.0 {
        return Err(Error(format!("thread: bad TPI in {raw:?}")));
    }
    let major_in = parse_inch_size(size_str)?;
    let major = major_in * INCH_PER_MM;
    let pitch = INCH_PER_MM / tpi;
    let minor = major - 1.0825 * pitch;
    if minor <= 0.0 {
        return Err(Error(format!(
            "thread: {raw} too coarse (minor diameter <= 0)"
        )));
    }
    Ok(ParsedThread {
        designation: raw.into(),
        thread_type: "ANSI".into(),
        nominal_size: size_str.into(),
        metric: false,
        right_handed,
        pitch,
        major_diameter: major,
        minor_diameter: minor,
        pitch_diameter: major - 0.6495 * pitch,
        tap_drill_diameter: major - pitch,
    })
}

fn parse_metric(raw: &str, body: &str, right_handed: bool) -> Result<ParsedThread, Error> {
    let (major_str, pitch_str) = match body.find(['x', 'X']) {
        Some(idx) => (&body[..idx], body[idx + 1..].trim()),
        None => (body, ""),
    };
    let major: f64 = major_str
        .trim()
        .parse()
        .map_err(|_| Error(format!("thread: bad nominal diameter in {major_str:?}")))?;
    if !major.is_finite() || major <= 0.0 {
        return Err(Error(format!(
            "thread: bad nominal diameter in {major_str:?}"
        )));
    }
    let pitch = if pitch_str.is_empty() {
        COARSE_PITCH
            .iter()
            .find(|(d, _)| (*d - major).abs() < 1e-9)
            .map(|(_, p)| *p)
            .ok_or_else(|| {
                Error(format!(
                    "thread: no coarse pitch for M{major}; give an explicit pitch (e.g. M{major}x1.0)"
                ))
            })?
    } else {
        let p: f64 = pitch_str
            .parse()
            .map_err(|_| Error(format!("thread: bad pitch {pitch_str:?}")))?;
        if !p.is_finite() || p <= 0.0 {
            return Err(Error(format!("thread: bad pitch {pitch_str:?}")));
        }
        p
    };
    let minor = major - 1.0825 * pitch;
    if minor <= 0.0 {
        return Err(Error(format!(
            "thread: pitch {pitch} too coarse for M{major} (minor diameter <= 0)"
        )));
    }
    Ok(ParsedThread {
        designation: raw.into(),
        thread_type: "ISO".into(),
        nominal_size: format!("M{major}"),
        metric: true,
        right_handed,
        pitch,
        major_diameter: major,
        minor_diameter: minor,
        pitch_diameter: major - 0.6495 * pitch,
        tap_drill_diameter: major - pitch,
    })
}

fn parse_inch_size(s: &str) -> Result<f64, Error> {
    let trimmed = s.strip_prefix('#').unwrap_or(s);
    if let Some(slash) = trimmed.find('/') {
        let num: f64 = trimmed[..slash]
            .trim()
            .parse()
            .map_err(|_| Error(format!("thread: bad inch fraction {s:?}")))?;
        let den: f64 = trimmed[slash + 1..]
            .trim()
            .parse()
            .map_err(|_| Error(format!("thread: bad inch fraction {s:?}")))?;
        if !num.is_finite() || !den.is_finite() || den <= 0.0 || num <= 0.0 {
            return Err(Error(format!("thread: bad inch fraction {s:?}")));
        }
        return Ok(num / den);
    }
    let gauge: f64 = trimmed
        .trim()
        .parse()
        .map_err(|_| Error(format!("thread: bad inch size {s:?}")))?;
    if !gauge.is_finite() || gauge < 0.0 {
        return Err(Error(format!("thread: bad inch size {s:?}")));
    }
    Ok(0.060 + 0.013 * gauge)
}
