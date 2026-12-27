// SPDX-License-Identifier: GPL-2.0-only
//! The files of the browser host: their place, and what the page must put in permanent storage.
use oblikovati_workspace::MemoryDocumentFiles;
use std::path::{Component, Path, PathBuf};

/// The folder of all files of the page; the document dialogs start here.
pub(crate) const WEB_HOME: &str = "/web";

/// The place of a file that the user gives with its folders, for example `rig/parts/post.opd`.
/// The links of an assembly need the same folders and names, thus nothing is renamed.
pub(crate) fn place_of(relative: &str) -> Result<PathBuf, String> {
    let relative = relative.replace('\\', "/");
    let names: Option<Vec<_>> = Path::new(&relative).components().map(plain_name).collect();
    let names = names.filter(|names| !names.is_empty());
    let names =
        names.ok_or_else(|| format!("file {relative:?}: expected a name or folders and a name"))?;
    Ok(names
        .into_iter()
        .fold(PathBuf::from(WEB_HOME), |place, name| place.join(name)))
}

fn plain_name(part: Component<'_>) -> Option<&std::ffi::OsStr> {
    match part {
        Component::Normal(name) => Some(name),
        _ => None,
    }
}

/// Give each changed file to `keep`; one without contents was removed. A change stays marked until
/// `keep` accepts it, thus a fault loses none.
pub(crate) fn keep_changes<E>(
    files: &MemoryDocumentFiles,
    mut keep: impl FnMut(&str, Option<&[u8]>) -> Result<(), E>,
) -> Result<(), E> {
    while let Some(path) = files.next_change() {
        let name = path.to_string_lossy();
        let kept = files.read_with(&path, |bytes| keep(&name, Some(bytes)));
        kept.unwrap_or_else(|| keep(&name, None))?;
        files.clear_change(&path);
    }
    Ok(())
}

/// The path and the size of each file.
pub(crate) fn listing(files: &MemoryDocumentFiles) -> Vec<(PathBuf, u64)> {
    let sized = |path: PathBuf| {
        let size = files.read_with(&path, <[u8]>::len)?;
        Some((path, size as u64))
    };
    files.paths().into_iter().filter_map(sized).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_keeps_its_folders_and_its_name() {
        let place = |text: &str| place_of(text).unwrap().to_string_lossy().replace('\\', "/");
        assert_eq!(place("Part 1.opd"), "/web/Part 1.opd");
        assert_eq!(place("rig/über/post.opd"), "/web/rig/über/post.opd");
        assert_eq!(place("rig\\post.opd"), "/web/rig/post.opd");
        for bad in ["", "..", "../a.opd", "rig/../../a.opd", "/etc/a.opd"] {
            assert!(place_of(bad).is_err(), "expected a refusal of {bad:?}");
        }
    }

    #[test]
    fn a_change_stays_until_the_page_has_it() {
        let mut files = MemoryDocumentFiles::default();
        let kept = files.insert("/web/a.opd", b"one".to_vec()).unwrap();
        let gone = files.insert("/web/b.opd", b"two".to_vec()).unwrap();
        files.remove(&gone);
        assert_eq!(keep_changes(&files, |_, _| Err("full")), Err("full"));
        let mut seen = Vec::new();
        let mut keep = |path: &str, bytes: Option<&[u8]>| {
            seen.push((PathBuf::from(path), bytes.map(<[u8]>::to_vec)));
            Ok::<(), ()>(())
        };
        keep_changes(&files, &mut keep).unwrap();
        keep_changes(&files, &mut keep).unwrap();
        assert_eq!(seen, [(kept.clone(), Some(b"one".to_vec())), (gone, None)]);
        assert_eq!(listing(&files), [(kept, 3)]);
    }
}
