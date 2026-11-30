use crate::constants::KARABINER_CLI_PATHS;
use crate::error::{AppError, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct KarabinerController {
    cli_candidates: Vec<PathBuf>,
}

impl KarabinerController {
    pub fn new() -> Self {
        Self::with_candidates(KARABINER_CLI_PATHS.iter().map(PathBuf::from).collect())
    }

    fn with_candidates(cli_candidates: Vec<PathBuf>) -> Self {
        KarabinerController { cli_candidates }
    }

    /// Returns the first candidate that exists. Resolved on every call so a
    /// Karabiner-Elements upgrade that relocates the CLI is picked up without
    /// restarting `watch`.
    fn resolve_cli_path(&self) -> Result<&Path> {
        self.cli_candidates
            .iter()
            .map(PathBuf::as_path)
            .find(|path| path.is_file())
            .ok_or_else(|| {
                let searched = self
                    .cli_candidates
                    .iter()
                    .map(|path| format!("  - {}", path.display()))
                    .collect::<Vec<_>>()
                    .join("\n");
                AppError::Karabiner(format!(
                    "karabiner_cli not found. Is Karabiner-Elements installed? Searched:\n{}",
                    searched
                ))
            })
    }

    pub fn switch_profile(&self, profile_name: &str) -> Result<()> {
        let cli_path = self.resolve_cli_path()?;
        let output = Command::new(cli_path)
            .arg("--select-profile")
            .arg(profile_name)
            .output()
            .map_err(|e| {
                AppError::Karabiner(format!(
                    "Failed to execute karabiner_cli ({}): {}",
                    cli_path.display(),
                    e
                ))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(AppError::Karabiner(format!(
                "Karabiner CLI failed: {}",
                stderr
            )));
        }

        println!("Switched to profile: {}", profile_name);
        Ok(())
    }
}

impl Default for KarabinerController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_resolve_prefers_first_existing_candidate() {
        let dir = tempdir().unwrap();
        let new_path = dir.path().join("new_cli");
        let old_path = dir.path().join("old_cli");
        fs::write(&new_path, "").unwrap();
        fs::write(&old_path, "").unwrap();

        let controller = KarabinerController::with_candidates(vec![new_path.clone(), old_path]);
        assert_eq!(controller.resolve_cli_path().unwrap(), new_path);
    }

    #[test]
    fn test_resolve_falls_back_to_later_candidate() {
        let dir = tempdir().unwrap();
        let missing = dir.path().join("new_cli");
        let old_path = dir.path().join("old_cli");
        fs::write(&old_path, "").unwrap();

        let controller = KarabinerController::with_candidates(vec![missing, old_path.clone()]);
        assert_eq!(controller.resolve_cli_path().unwrap(), old_path);
    }

    #[test]
    fn test_resolve_errors_listing_all_candidates_when_none_exist() {
        let dir = tempdir().unwrap();
        let a = dir.path().join("a");
        let b = dir.path().join("b");

        let controller = KarabinerController::with_candidates(vec![a.clone(), b.clone()]);
        let message = controller.resolve_cli_path().unwrap_err().to_string();
        assert!(message.contains(&a.display().to_string()));
        assert!(message.contains(&b.display().to_string()));
    }
}
