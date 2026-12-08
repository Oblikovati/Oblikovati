// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    packaging::tests::resources_fixture,
    platform::{Platform, platform},
    process::{BuildResult, Runner},
    release_config::{ReleaseConfig, tests::config},
    tree::{tests::FixtureTree, write_text},
};
use std::{cell::RefCell, path::Path};

pub(crate) const VERSION: &str = "0.0015400.1.0";

/// Named external-command fake; its binary and image bytes are test fixtures only.
pub(crate) struct ReleaseFixture {
    pub(crate) tree: FixtureTree,
    pub(crate) config: ReleaseConfig,
    pub(crate) platform: Platform,
    pub(crate) calls: RefCell<Vec<String>>,
}

impl ReleaseFixture {
    pub(crate) fn new(target: &str) -> Self {
        let fixture = Self {
            tree: FixtureTree::new(),
            config: released_config(),
            platform: platform(target).unwrap(),
            calls: RefCell::new(Vec::new()),
        };
        fixture.prepare_tree();
        fixture
    }

    fn prepare_tree(&self) {
        self.tree
            .put("release.toml", &toml::to_string(&self.config).unwrap());
        self.tree.put("Cargo.toml", "[workspace]\nmembers = []");
        self.tree.put("LICENSE", "GPL fixture");
        self.tree.put(
            "packaging/macos/ThumbnailExtension/ThumbnailProvider.swift",
            "fixture swift",
        );
        self.tree.put(
            "packaging/macos/ThumbnailExtension/oblikovati_thumbnailer.h",
            "fixture header",
        );
        self.tree.put(
            &format!("packaging/smoke/{}.sh", self.platform.target),
            "fixture smoke program",
        );
        resources_fixture(&self.tree);
        let locks = [(&self.config.api, "oblikovati-api"), (&self.config.kernel, "martensite-kernel")].iter().map(|(pin, name)| {
            format!("[[package]]\nname = '{name}'\nversion = '{}'\nsource = 'git+https://github.com/{}?tag=v{}#{}'\n", pin.version, pin.repository, pin.version, pin.revision)
        }).collect::<String>();
        self.tree.put("Cargo.lock", &locks);
        self.prepare_native_libraries();
    }

    fn prepare_native_libraries(&self) {
        for (formula, name) in [
            ("vulkan-loader", "libvulkan.1.dylib"),
            ("molten-vk", "libMoltenVK.dylib"),
            ("glfw", "libglfw.3.dylib"),
        ] {
            self.tree.put(
                &format!("native/{formula}/lib/{name}"),
                "fixture native dylib",
            );
        }
    }

    fn metadata(&self) -> String {
        let packages = [("oblikovati-cli", "oblikovati-cli"), ("oblikovati-head", "oblikovati")].map(|(name, binary)| serde_json::json!({
            "id": name, "name": name, "manifest_path": self.tree.root().join("Cargo.toml"),
            "license": "GPL-2.0-only", "dependencies": [], "targets":[{"name":binary,"kind":["bin"]}]
        }));
        serde_json::json!({"workspace_root":self.tree.root(),"workspace_members":["oblikovati-cli","oblikovati-head"],"packages":packages}).to_string()
    }

    fn git_output(&self, arguments: &[&str]) -> String {
        match arguments {
            ["rev-parse", "--is-shallow-repository"] => "false".into(),
            ["rev-parse", "HEAD"] => "c".repeat(40),
            ["show", ..] => "1791633600".into(),
            ["log", ..] => "feat: fixture application".into(),
            ["ls-remote", repository, tag, ..] => {
                let pin = if repository.contains("Oblikovati.API") {
                    &self.config.api
                } else {
                    &self.config.kernel
                };
                format!("{}\t{tag}\n", pin.revision)
            }
            _ => String::new(),
        }
    }

    fn release_output(&self, endpoint: &str) -> String {
        if endpoint.contains("Oblikovati.API") {
            return serde_json::json!({"draft":false,"prerelease":false,"assets":[{"name":"oblikovati-api-0.154.0.crate"}]}).to_string();
        }
        self.sdk_release_metadata()
    }

    pub(crate) fn sdk_catalog(&self) -> String {
        serde_json::json!({
            "schema":2,"release":self.config.kernel.version,"source_consumption":"source_workspace",
            "source_workspace":{"archive":format!("martensite-{}-source-workspace.tar.gz",self.config.kernel.version),"revision":self.config.kernel.revision,"sha256":"c".repeat(64),"verification":"offline-production-libraries-all-features-and-external-consumer"},
            "packages":[{"name":"martensite-kernel","version":"0.1.0"}]
        }).to_string()
    }
    pub(crate) fn sdk_release_metadata(&self) -> String {
        use sha2::{Digest, Sha256};
        let digest = format!("sha256:{:x}", Sha256::digest(self.sdk_catalog().as_bytes()));
        serde_json::json!({"draft":false,"prerelease":false,"assets":[
            {"name":format!("martensite-{}-packages.json",self.config.kernel.version),"digest":digest},
            {"name":format!("martensite-{}-source-workspace.tar.gz",self.config.kernel.version),"digest":format!("sha256:{}","c".repeat(64))}
        ]}).to_string()
    }

    fn build_binaries(&self) {
        let extension = if self.platform.target.contains("windows") {
            ".exe"
        } else {
            ""
        };
        for name in ["oblikovati-cli", "oblikovati"] {
            self.tree.put(
                &format!("target/{}/release/{name}{extension}", self.platform.target),
                "fixture executable bytes",
            );
        }
        let (_, thumb_file) = crate::executable_names::thumbnailer_artifact(self.platform.target);
        self.tree.put(
            &format!("target/{}/release/{thumb_file}", self.platform.target),
            "fixture thumbnailer bytes",
        );
    }
}

fn released_config() -> ReleaseConfig {
    let mut config = config();
    config.api.revision = "a".repeat(40);
    config.kernel.version = "0.1.0".into();
    config.kernel.revision = "b".repeat(40);
    config.product.publication_ready = true;
    config.product.reference_key = "fixture-reference-key".into();
    config.product.c_abi = "fixture-abi".into();
    config.linuxdeploy.url = "https://example.test/fixture-linuxdeploy".into();
    config.linuxdeploy.sha256 = format!(
        "{:x}",
        <sha2::Sha256 as sha2::Digest>::digest(b"fixture tool")
    );
    config
}

impl Runner for ReleaseFixture {
    fn output(&self, root: &Path, program: &str, arguments: &[&str]) -> BuildResult<String> {
        self.calls
            .borrow_mut()
            .push(format!("{program} {}", arguments.join(" ")));
        match (program, arguments) {
            ("cargo", ["metadata", ..]) => Ok(self.metadata()),
            ("cargo", ["build", ..]) => {
                self.build_binaries();
                Ok(String::new())
            }
            ("git", arguments) => Ok(self.git_output(arguments)),
            ("gh", ["api", endpoint]) => Ok(self.release_output(endpoint)),
            ("gh", ["release", "download", ..]) => Ok(self.sdk_catalog()),
            ("rustc", ["-vV"]) => Ok(format!("host: {}", self.platform.target)),
            ("rustc", _) => Ok("rustc 1.99.0 (fixture)".into()),
            ("brew", ["--prefix", formula]) => Ok(self
                .tree
                .root()
                .join("native")
                .join(formula)
                .to_string_lossy()
                .into_owned()),
            ("curl", _) => {
                let index = arguments
                    .iter()
                    .position(|value| *value == "--output")
                    .unwrap();
                write_text(Path::new(arguments[index + 1]), "fixture tool")?;
                Ok(String::new())
            }
            ("swiftc", _) => {
                if let Some(idx) = arguments.iter().position(|v| *v == "-o")
                    && let Some(out) = arguments.get(idx + 1)
                {
                    write_text(Path::new(out), "fixture appex binary")?;
                }
                Ok(String::new())
            }
            ("wix", _) => {
                if let Some(idx) = arguments.iter().position(|v| *v == "-o")
                    && let Some(out) = arguments.get(idx + 1)
                {
                    write_text(Path::new(out), "fixture msi")?;
                }
                Ok(String::new())
            }
            ("hdiutil" | "pkgbuild" | "productbuild" | "productsign", _) => {
                if let Some(out) = arguments.last() {
                    write_text(Path::new(out), "fixture macos installer")?;
                }
                Ok(String::new())
            }
            (_, ["--version"]) => Ok(VERSION.into()),
            _ => {
                let _ = root;
                Ok(String::new())
            }
        }
    }

    fn output_env(
        &self,
        root: &Path,
        program: &str,
        arguments: &[&str],
        environment: &[(&str, &str)],
    ) -> BuildResult<String> {
        if let Some((_, output)) = environment.iter().find(|(name, _)| *name == "OUTPUT") {
            write_text(Path::new(output), "fixture AppImage")?;
        }
        if program == "dpkg-deb"
            && let Some(out) = arguments.last()
        {
            write_text(Path::new(out), "fixture deb")?;
        }
        if program == "rpmbuild"
            && let Some(arch_idx) = arguments.iter().position(|a| *a == "--target")
            && let Some(def_idx) = arguments.iter().position(|a| *a == "--define")
            && let Some(arch) = arguments.get(arch_idx + 1)
            && let Some(topdir) = arguments
                .get(def_idx + 1)
                .and_then(|s| s.strip_prefix("_topdir "))
        {
            let rpm_dir = Path::new(topdir).join("RPMS").join(arch);
            let pkg = crate::channel::Channel::from_version(VERSION)
                .identity()
                .package_name;
            let name = format!("{pkg}-{VERSION}-1.{arch}.rpm");
            write_text(&rpm_dir.join(name), "fixture rpm")?;
        }
        self.output(root, program, arguments)
    }
}
