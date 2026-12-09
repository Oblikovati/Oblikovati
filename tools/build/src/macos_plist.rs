// SPDX-License-Identifier: GPL-2.0-only
//! macOS `Info.plist`, UTI declarations, and Quick Look thumbnail extension plist rendering.

use crate::{channel::Channel, executable_names::GUI_BINARY, process::BuildResult};

pub(crate) const THUMB_EXT_NAME: &str = "OblikovatiThumbnailExtension";

const DOC_TYPES: &[(&str, &str, &str)] = &[
    ("opd", "org.oblikovati.part", "Oblikovati Part Document"),
    (
        "oad",
        "org.oblikovati.assembly",
        "Oblikovati Assembly Document",
    ),
    (
        "odd",
        "org.oblikovati.drawing",
        "Oblikovati Drawing Document",
    ),
    (
        "ord",
        "org.oblikovati.presentation",
        "Oblikovati Presentation Document",
    ),
    (
        "oif",
        "org.oblikovati.ifeature",
        "Oblikovati iFeature Document",
    ),
    ("obk", "org.oblikovati.legacy", "Oblikovati Legacy Document"),
];

const PLIST_PROLOG: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\"><dict>\n";

/// Convert a release version (e.g. `0.0015400.1.0-nightly.26101012`) into an Apple 3-part short version (`0.15400.1`).
pub(crate) fn short_version(version: &str) -> BuildResult<String> {
    let base = version.split('-').next().unwrap_or(version);
    let parts: Vec<u64> = base
        .split('.')
        .take(3)
        .map(|part| {
            part.parse::<u64>()
                .map_err(|err| format!("version {version:?}: invalid numeric component: {err}"))
        })
        .collect::<BuildResult<_>>()?;
    if parts.len() < 3 {
        return Err(format!(
            "version {version:?}: expected at least three numeric components"
        ));
    }
    Ok(format!("{}.{}.{}", parts[0], parts[1], parts[2]))
}

pub(crate) fn apple_build_number(epoch: &str) -> BuildResult<String> {
    let minutes = epoch
        .parse::<u64>()
        .map_err(|error| format!("commit time {epoch:?}: expected UNIX seconds: {error}"))?
        / 60;
    if minutes >= 100_000_000 {
        return Err(format!(
            "commit minutes {minutes}: expected an Apple build number below 100000000"
        ));
    }
    Ok(format!(
        "{}.{}.{}",
        minutes / 10000,
        (minutes / 100) % 100,
        minutes % 100
    ))
}

pub(crate) fn plist(version: &str, epoch: &str) -> BuildResult<String> {
    let channel = Channel::from_version(version);
    let id = channel.identity();
    let (short, build) = (short_version(version)?, apple_build_number(epoch)?);
    let docs = plist_document_types(channel);
    let utis = plist_exported_utis();
    let head = app_plist_head(id.macos_bundle_id, id.display_name, &short, &build, version);
    Ok(format!("{PLIST_PROLOG}{head}{docs}{utis}</dict></plist>\n"))
}

fn app_plist_head(bundle: &str, name: &str, short: &str, build: &str, version: &str) -> String {
    format!(
        "<key>CFBundleExecutable</key><string>{GUI_BINARY}</string>\n\
<key>CFBundleIdentifier</key><string>{bundle}</string>\n\
<key>CFBundleName</key><string>{name}</string>\n\
<key>CFBundleIconFile</key><string>icons/Oblikovati</string>\n\
<key>CFBundlePackageType</key><string>APPL</string>\n\
<key>CFBundleShortVersionString</key><string>{short}</string>\n\
<key>CFBundleVersion</key><string>{build}</string>\n\
<key>OblikovatiProductVersion</key><string>{version}</string>\n\
<key>LSMinimumSystemVersion</key><string>11.0</string>\n\
<key>NSHighResolutionCapable</key><true/>\n"
    )
}

/// Render channel-specific `OblikovatiThumbnailExtension.appex/Contents/Info.plist` with expanded principal class.
pub(crate) fn thumbnail_extension_plist(version: &str, epoch: &str) -> BuildResult<String> {
    let id = Channel::from_version(version).identity();
    let (short, build) = (short_version(version)?, apple_build_number(epoch)?);
    let ext_id = format!("{}.thumbnailer", id.macos_bundle_id);
    let display = format!("{} Quick Look Thumbnails", id.display_name);
    let head = thumb_plist_head(&display, &ext_id, &short, &build);
    let ext = thumb_plist_ns_extension();
    Ok(format!("{PLIST_PROLOG}{head}{ext}</dict></plist>\n"))
}

fn thumb_plist_head(display: &str, ext_id: &str, short: &str, build: &str) -> String {
    format!(
        "  <key>CFBundleDevelopmentRegion</key><string>en</string>\n\
  <key>CFBundleDisplayName</key><string>{display}</string>\n\
  <key>CFBundleExecutable</key><string>{THUMB_EXT_NAME}</string>\n\
  <key>CFBundleIdentifier</key><string>{ext_id}</string>\n\
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>\n\
  <key>CFBundleName</key><string>{THUMB_EXT_NAME}</string>\n\
  <key>CFBundlePackageType</key><string>XPC!</string>\n\
  <key>CFBundleShortVersionString</key><string>{short}</string>\n\
  <key>CFBundleVersion</key><string>{build}</string>\n\
  <key>LSMinimumSystemVersion</key><string>13.0</string>\n"
    )
}

fn thumb_plist_ns_extension() -> String {
    let utis: String = DOC_TYPES
        .iter()
        .map(|(_, uti, _)| format!("        <string>{uti}</string>\n"))
        .collect();
    format!(
        "  <key>NSExtension</key><dict>\n\
    <key>NSExtensionAttributes</key><dict>\n\
      <key>QLIsThumbnailGenerator</key><true/>\n\
      <key>QLSupportedContentTypes</key><array>\n{utis}      </array>\n\
      <key>QLThumbnailMinimumDimension</key><integer>16</integer>\n\
    </dict>\n\
    <key>NSExtensionPointIdentifier</key><string>com.apple.quicklook.thumbnail</string>\n\
    <key>NSExtensionPrincipalClass</key><string>{THUMB_EXT_NAME}.ThumbnailProvider</string>\n\
  </dict>\n"
    )
}

fn plist_document_types(channel: Channel) -> String {
    let rank = if channel == Channel::Nightly {
        "Alternate"
    } else {
        "Owner"
    };
    let mut out = String::from("<key>CFBundleDocumentTypes</key><array>\n");
    for (ext, uti, desc) in DOC_TYPES {
        out.push_str(&format!(
            "<dict><key>CFBundleTypeName</key><string>{desc}</string>\
<key>CFBundleTypeIconFile</key><string>icons/documents/{ext}</string>\
<key>CFBundleTypeRole</key><string>Editor</string>\
<key>LSHandlerRank</key><string>{rank}</string>\
<key>LSItemContentTypes</key><array><string>{uti}</string></array></dict>\n"
        ));
    }
    out.push_str("</array>\n");
    out
}

fn plist_exported_utis() -> String {
    let mut out = String::from("<key>UTExportedTypeDeclarations</key><array>\n");
    for (ext, uti, desc) in DOC_TYPES {
        out.push_str(&format!(
            "<dict><key>UTTypeIdentifier</key><string>{uti}</string>\
<key>UTTypeDescription</key><string>{desc}</string>\
<key>UTTypeIconFile</key><string>icons/documents/{ext}</string>\
<key>UTTypeConformsTo</key><array><string>public.data</string><string>public.yaml</string></array>\
<key>UTTypeTagSpecification</key><dict><key>public.filename-extension</key><array><string>{ext}</string></array></dict></dict>\n"
        ));
    }
    out.push_str("</array>\n");
    out
}
