// SPDX-License-Identifier: GPL-2.0-only
pub use oblikovati_storage::user_config_directory;
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    #[test]
    fn platform_roots_match_go_and_explicit_root_takes_precedence() {
        let home = Path::new("home");
        let roaming = Path::new("roaming");
        assert_eq!(
            user_config_directory(None, Some(home), Some(roaming), false).unwrap(),
            home.join(".oblikovati")
        );
        assert_eq!(
            user_config_directory(None, Some(home), Some(roaming), true).unwrap(),
            roaming.join("oblikovati")
        );
        let explicit = Path::new("isolated-config");
        for windows in [false, true] {
            assert_eq!(
                user_config_directory(Some(explicit), None, None, windows).unwrap(),
                explicit
            );
            assert!(user_config_directory(None, None, None, windows).is_err());
            assert!(
                user_config_directory(None, Some(Path::new("")), Some(Path::new("")), windows)
                    .is_err()
            );
        }
    }
}
