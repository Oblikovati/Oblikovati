// SPDX-License-Identifier: GPL-2.0-only
//! What a file dialog's type list offers, and which files each of its rows keeps.
use oblikovati_api::types::{
    DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PRESENTATION, DocumentType,
};
use std::path::Path;

pub(super) const ALL_FILES: &str = "All Files (*.*)";

/// One native file kind: the list's words and the extension without its dot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NativeFileType {
    pub(super) label: &'static str,
    pub extension: &'static str,
}
pub(super) const PART_FILES: NativeFileType = NativeFileType {
    label: "Part Files (*.opd)",
    extension: "opd",
};
pub(super) const ASSEMBLY_FILES: NativeFileType = NativeFileType {
    label: "Assembly Files (*.oad)",
    extension: "oad",
};
pub(super) const DRAWING_FILES: NativeFileType = NativeFileType {
    label: "Drawing Files (*.odd)",
    extension: "odd",
};
pub(super) const PRESENTATION_FILES: NativeFileType = NativeFileType {
    label: "Presentation Files (*.ord)",
    extension: "ord",
};
const NATIVE_FILE_TYPES: [NativeFileType; 4] = [
    PART_FILES,
    ASSEMBLY_FILES,
    DRAWING_FILES,
    PRESENTATION_FILES,
];
/// The file type of a document; an unknown kind falls back to the part file a new document is.
pub(crate) fn native_file_type(kind: Option<DocumentType>) -> NativeFileType {
    match kind {
        Some(DOCUMENT_ASSEMBLY) => ASSEMBLY_FILES,
        Some(DOCUMENT_DRAWING) => DRAWING_FILES,
        Some(DOCUMENT_PRESENTATION) => PRESENTATION_FILES,
        _ => PART_FILES,
    }
}
/// Which files a file type row keeps; folders are always listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FileFilter<'a> {
    Everything,
    Extensions(&'a [&'static str]),
    Extension(&'a str),
    /// The ends that an add-in accepts, for example ".step.gz"; an empty end keeps each file.
    Endings(&'a [String]),
}
impl FileFilter<'_> {
    pub(super) fn keeps(self, name: &str) -> bool {
        match self {
            Self::Everything => true,
            Self::Extension(extension) => has_extension(name, extension),
            Self::Extensions(extensions) => extensions
                .iter()
                .any(|extension| has_extension(name, extension)),
            Self::Endings(endings) => {
                let name = name.to_ascii_lowercase();
                endings.iter().any(|end| name.ends_with(end.as_str()))
            }
        }
    }
}
const ALL_DOCUMENTS: (&str, FileFilter<'static>) = (
    "All Documents (*.opd;*.oad;*.odd;*.ord)",
    FileFilter::Extensions(&["opd", "oad", "odd", "ord"]),
);
/// Exchange formats the list can show; opening one reports that it needs a translator.
const EXCHANGE_FILES: [(&str, FileFilter<'static>); 3] = [
    (
        "STEP Files (*.stp;*.step)",
        FileFilter::Extensions(&["stp", "step"]),
    ),
    (
        "IGES Files (*.igs;*.iges)",
        FileFilter::Extensions(&["igs", "iges"]),
    ),
    ("STL Files (*.stl)", FileFilter::Extension("stl")),
];
const SKETCH_IMAGE_FILES: [(&str, FileFilter<'static>); 8] = [
    (
        "All Image Files (*.bmp;*.gif;*.jpg;*.jpeg;*.png)",
        FileFilter::Extensions(&["bmp", "gif", "jpg", "jpeg", "png"]),
    ),
    ("Bitmap Files (*.bmp)", FileFilter::Extension("bmp")),
    ("GIF Files (*.gif)", FileFilter::Extension("gif")),
    (
        "JPEG Files (*.jpg;*.jpeg)",
        FileFilter::Extensions(&["jpg", "jpeg"]),
    ),
    ("PNG Files (*.png)", FileFilter::Extension("png")),
    (
        "Workbook Files (*.xls;*.xlsx)",
        FileFilter::Extensions(&["xls", "xlsx"]),
    ),
    (
        "Document Files (*.doc;*.docx)",
        FileFilter::Extensions(&["doc", "docx"]),
    ),
    (ALL_FILES, FileFilter::Everything),
];
const SKETCH_DRAWING_FILES: [(&str, FileFilter<'static>); 4] = [
    (
        "AutoCAD Drawings (*.dwg;*.dxf)",
        FileFilter::Extensions(&["dwg", "dxf"]),
    ),
    ("DWG Files (*.dwg)", FileFilter::Extension("dwg")),
    ("DXF Files (*.dxf)", FileFilter::Extension("dxf")),
    (ALL_FILES, FileFilter::Everything),
];
/// The rows a dialog's file type list offers, each with what it keeps.
pub(crate) struct FileTypeList {
    pub(super) rows: Vec<(&'static str, FileFilter<'static>)>,
    /// The rows of an add-in: the words and the ends of the file names.
    declared: Vec<(String, Vec<String>)>,
}
impl FileTypeList {
    /// The picture files that a texture can use; example: `FileTypeList::pictures()`.
    pub(crate) fn pictures() -> Self {
        Self {
            rows: vec![
                (
                    "Image Files (*.png;*.jpg;*.jpeg;*.bmp)",
                    FileFilter::Extensions(&["png", "jpg", "jpeg", "bmp"]),
                ),
                (ALL_FILES, FileFilter::Everything),
            ],
            declared: Vec::new(),
        }
    }
    /// What the user can put into a sketch as an image; example: `FileTypeList::sketch_images()`.
    pub(crate) fn sketch_images() -> Self {
        Self {
            rows: SKETCH_IMAGE_FILES.to_vec(),
            declared: Vec::new(),
        }
    }
    /// The spreadsheets that Import Points reads; example: `FileTypeList::workbooks()`.
    pub(crate) fn workbooks() -> Self {
        Self {
            rows: vec![
                ("Excel Files (*.xlsx)", FileFilter::Extension("xlsx")),
                (ALL_FILES, FileFilter::Everything),
            ],
            declared: Vec::new(),
        }
    }
    /// The spreadsheets for a 3D sketch; example: `FileTypeList::spatial_workbooks()`. The reader
    /// refuses the binary form with a message, as it does for each file that it cannot read.
    pub(crate) fn spatial_workbooks() -> Self {
        Self {
            rows: vec![
                (
                    "Excel Files (*.xls;*.xlsx)",
                    FileFilter::Extensions(&["xls", "xlsx"]),
                ),
                (ALL_FILES, FileFilter::Everything),
            ],
            declared: Vec::new(),
        }
    }
    /// The drawings that a sketch can import; example: `FileTypeList::drawings()`.
    pub(crate) fn drawings() -> Self {
        Self {
            rows: SKETCH_DRAWING_FILES.to_vec(),
            declared: Vec::new(),
        }
    }
    /// The definition files of line types; example: `FileTypeList::line_types()`.
    pub(crate) fn line_types() -> Self {
        Self {
            rows: vec![(
                "Line Type Definition Files (*.lin)",
                FileFilter::Extension("lin"),
            )],
            declared: Vec::new(),
        }
    }
    /// One document's own type and All Files; example: `FileTypeList::saving(PART_FILES)`.
    pub(crate) fn saving(native: NativeFileType) -> Self {
        Self {
            rows: vec![
                (native.label, FileFilter::Extension(native.extension)),
                (ALL_FILES, FileFilter::Everything),
            ],
            declared: Vec::new(),
        }
    }
    /// All documents, each native type, exchange formats and All Files; example: the Open dialog.
    pub(crate) fn opening() -> Self {
        let native =
            NATIVE_FILE_TYPES.map(|kind| (kind.label, FileFilter::Extension(kind.extension)));
        let mut rows = vec![ALL_DOCUMENTS];
        rows.extend(native);
        rows.extend(EXCHANGE_FILES);
        rows.push((ALL_FILES, FileFilter::Everything));
        Self {
            rows,
            declared: Vec::new(),
        }
    }
    #[cfg(test)]
    pub(crate) fn any() -> Self {
        Self {
            rows: vec![(ALL_FILES, FileFilter::Everything)],
            declared: Vec::new(),
        }
    }
    #[cfg(test)]
    pub(crate) fn assemblies() -> Self {
        Self {
            rows: vec![(
                ASSEMBLY_FILES.label,
                FileFilter::Extension(ASSEMBLY_FILES.extension),
            )],
            declared: Vec::new(),
        }
    }
    /// The files that an assembly can place; example: `FileTypeList::components()`.
    pub(crate) fn components() -> Self {
        Self {
            rows: vec![
                (
                    "Component Files (*.opd;*.oad)",
                    FileFilter::Extensions(&["opd", "oad"]),
                ),
                (
                    PART_FILES.label,
                    FileFilter::Extension(PART_FILES.extension),
                ),
                (
                    ASSEMBLY_FILES.label,
                    FileFilter::Extension(ASSEMBLY_FILES.extension),
                ),
            ],
            declared: Vec::new(),
        }
    }
    /// Image formats accepted by the appearance image chooser.
    pub(crate) fn appearance_images() -> Self {
        Self {
            rows: vec![(
                "Image Files (*.png;*.jpg;*.jpeg;*.bmp)",
                FileFilter::Extensions(&["png", "jpg", "jpeg", "bmp"]),
            )],
            declared: Vec::new(),
        }
    }
    /// The rows of an add-in filter; an empty filter keeps each file.
    /// Example: `FileTypeList::declared("Meshes (*.stl *.obj)|*.stl;*.obj")`.
    pub(crate) fn declared(filter: &str) -> Self {
        let parts: Vec<&str> = filter.split('|').collect();
        let declared: Vec<(String, Vec<String>)> = parts
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[label, filter]| ((*label).to_owned(), endings(filter)))
            .collect();
        let rows = match declared.is_empty() {
            true => vec![(ALL_FILES, FileFilter::Everything)],
            false => Vec::new(),
        };
        Self { rows, declared }
    }
    /// What a row keeps; a row that is gone keeps everything.
    pub(crate) fn filter(&self, row: usize) -> FileFilter<'_> {
        if let Some((_, endings)) = self.declared.get(row) {
            return FileFilter::Endings(endings);
        }
        self.rows
            .get(row)
            .map_or(FileFilter::Everything, |(_, filter)| *filter)
    }
    /// The end that a new file of this row gets when its name has none, for example ".stl".
    pub(crate) fn first_ending(&self, row: usize) -> &str {
        let endings = self.declared.get(row).map(|(_, endings)| endings);
        endings
            .and_then(|all| all.first())
            .map_or("", String::as_str)
    }
    pub(super) fn labels(&self) -> Vec<&str> {
        let declared = self.declared.iter().map(|(label, _)| label.as_str());
        let own = self.rows.iter().map(|(label, _)| *label);
        own.chain(declared).collect()
    }
}
/// The ends of "*.stl;*.obj". The pattern "*.*" keeps each file, also one without an extension.
fn endings(patterns: &str) -> Vec<String> {
    let patterns = patterns.split(';').map(str::trim);
    let ends = patterns.map(|pattern| match pattern {
        "*.*" => String::new(),
        _ => pattern.trim_start_matches('*').to_ascii_lowercase(),
    });
    ends.collect()
}
pub(super) fn has_extension(name: &str, extension: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension))
}
