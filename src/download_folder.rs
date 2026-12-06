//! Per-prompt download-folder choice. Selecting a folder alone never changes
//! the saved default; the caller applies an explicit opt-in on Download.

use std::path::{Path, PathBuf};

/// The folder override and optional default change for one download prompt.
#[derive(Debug, Clone, Default)]
pub struct DownloadFolderChoice {
    selected: Option<PathBuf>,
    set_as_default: bool,
}

impl DownloadFolderChoice {
    /// `None` follows the current default; `Some` is a per-download override.
    pub fn selected(&self) -> Option<&Path> {
        self.selected.as_deref()
    }

    /// Accept a folder-picker result. Cancellation keeps the existing choice;
    /// choosing a different folder requires a fresh default opt-in.
    pub fn choose(&mut self, selected: Option<PathBuf>, current_default: &Path) {
        if let Some(selected) = selected {
            if self.selected.as_deref() != Some(selected.as_path()) {
                self.set_as_default = false;
            }
            self.selected = Some(selected);
        }
        self.reconcile(current_default);
    }

    pub fn reset(&mut self) {
        self.selected = None;
        self.set_as_default = false;
    }

    pub fn can_set_as_default(&self, current_default: &Path) -> bool {
        self.selected
            .as_deref()
            .is_some_and(|selected| !same_folder(selected, current_default))
    }

    pub fn set_as_default_requested(&self) -> bool {
        self.set_as_default
    }

    pub fn request_set_as_default(&mut self, requested: bool, current_default: &Path) {
        self.set_as_default = requested && self.can_set_as_default(current_default);
    }

    /// Clear a hidden opt-in if the default changed while the prompt was open.
    pub fn reconcile(&mut self, current_default: &Path) {
        if !self.can_set_as_default(current_default) {
            self.set_as_default = false;
        }
    }

    /// Apply only when the user confirms Download; returns whether to save settings.
    pub fn apply_on_download(&self, current_default: &mut PathBuf) -> bool {
        let Some(selected) = &self.selected else {
            return false;
        };
        if !self.set_as_default || same_folder(selected, current_default) {
            return false;
        }
        *current_default = selected.clone();
        true
    }
}

/// Compare lexical paths without touching potentially unavailable network
/// folders. Windows drive letters and ASCII path components are ordinarily
/// case-insensitive; Path's component iteration also normalizes separators.
fn same_folder(first: &Path, second: &Path) -> bool {
    if first == second {
        return true;
    }
    #[cfg(windows)]
    {
        let mut first = first.components();
        let mut second = second.components();
        loop {
            match (first.next(), second.next()) {
                (Some(a), Some(b)) if a.as_os_str().eq_ignore_ascii_case(b.as_os_str()) => {}
                (None, None) => return true,
                _ => return false,
            }
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkbox_requires_a_different_explicit_folder() {
        let default = Path::new("downloads/default");
        let mut choice = DownloadFolderChoice::default();
        assert!(!choice.can_set_as_default(default));
        choice.request_set_as_default(true, default);
        assert!(!choice.set_as_default_requested());

        choice.choose(Some(PathBuf::from("downloads/default/")), default);
        assert!(!choice.can_set_as_default(default));
        choice.request_set_as_default(true, default);
        assert!(!choice.set_as_default_requested());

        choice.choose(Some(PathBuf::from("downloads/other")), default);
        assert!(choice.can_set_as_default(default));
        assert!(!choice.set_as_default_requested());
    }

    #[test]
    fn only_a_checked_download_changes_the_default() {
        let original = PathBuf::from("downloads/default");
        let selected = PathBuf::from("downloads/other");
        let mut default = original.clone();
        let mut choice = DownloadFolderChoice::default();
        choice.choose(Some(selected.clone()), &default);
        assert!(!choice.apply_on_download(&mut default));
        assert_eq!(default, original);
        assert_eq!(choice.selected(), Some(selected.as_path()));

        choice.request_set_as_default(true, &default);
        assert_eq!(default, original, "checking alone must not persist");
        assert!(choice.apply_on_download(&mut default));
        assert_eq!(default, selected);
        assert_eq!(choice.selected(), Some(selected.as_path()));
        assert!(!choice.apply_on_download(&mut default));
    }

    #[test]
    fn picker_cancel_preserves_but_changing_or_resetting_clears_the_opt_in() {
        let default = PathBuf::from("downloads/default");
        let first = PathBuf::from("downloads/first");
        let second = PathBuf::from("downloads/second");
        let mut choice = DownloadFolderChoice::default();
        choice.choose(Some(first.clone()), &default);
        choice.request_set_as_default(true, &default);
        choice.choose(None, &default);
        assert_eq!(choice.selected(), Some(first.as_path()));
        assert!(choice.set_as_default_requested());
        choice.choose(Some(first), &default);
        assert!(choice.set_as_default_requested());

        choice.choose(Some(second), &default);
        assert!(choice.can_set_as_default(&default));
        assert!(!choice.set_as_default_requested());
        choice.request_set_as_default(true, &default);
        choice.reset();
        assert_eq!(choice.selected(), None);
        assert!(!choice.set_as_default_requested());
        assert!(!choice.can_set_as_default(&default));
    }

    #[test]
    fn returning_to_or_externally_changing_the_default_clears_hidden_state() {
        let original = PathBuf::from("downloads/default");
        let selected = PathBuf::from("downloads/other");
        let mut choice = DownloadFolderChoice::default();
        choice.choose(Some(selected.clone()), &original);
        choice.request_set_as_default(true, &original);
        choice.choose(Some(original.clone()), &original);
        assert!(!choice.can_set_as_default(&original));
        assert!(!choice.set_as_default_requested());

        choice.choose(Some(selected.clone()), &original);
        choice.request_set_as_default(true, &original);
        choice.reconcile(&selected);
        assert!(!choice.set_as_default_requested());
        assert!(choice.can_set_as_default(&original));
        let mut restored_default = original.clone();
        assert!(!choice.apply_on_download(&mut restored_default));
        assert_eq!(restored_default, original);
    }

    #[test]
    fn unchecking_and_dismissing_do_not_change_the_default() {
        let original = PathBuf::from("downloads/default");
        let mut default = original.clone();
        let mut choice = DownloadFolderChoice::default();
        choice.choose(Some(PathBuf::from("downloads/other")), &default);
        choice.request_set_as_default(true, &default);
        choice.request_set_as_default(false, &default);
        assert!(!choice.apply_on_download(&mut default));
        assert_eq!(default, original);

        choice.request_set_as_default(true, &default);
        drop(choice); // Dismiss, Later, Ignore, close, and timeout never apply it.
        assert_eq!(default, original);
        assert!(!DownloadFolderChoice::default().set_as_default_requested());
    }

    #[cfg(windows)]
    #[test]
    fn windows_comparison_handles_case_and_separators_without_disk_io() {
        let default = PathBuf::from(r"C:\Users\Example\Downloads");
        let mut choice = DownloadFolderChoice::default();
        choice.choose(Some(PathBuf::from("c:/users/example/downloads/")), &default);
        assert!(!choice.can_set_as_default(&default));
        choice.choose(Some(PathBuf::from("C:/Users/Example/Other")), &default);
        assert!(choice.can_set_as_default(&default));
    }
}
