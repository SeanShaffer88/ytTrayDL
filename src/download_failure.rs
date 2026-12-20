//! Conservative guidance for terminal downloader errors; never an automatic action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureKind {
    SiteAccess,
    UnsupportedLink,
    MissingFfmpeg,
    Processing,
    UnavailableFormat,
    NoSpace,
    Network,
    SiteChanged,
    Permission,
    Other,
}

impl FailureKind {
    /// Inspect a short, local diagnostic. Leave unrecognized errors unclassified.
    pub fn from_error(error: Option<&str>) -> Self {
        let text: String = error
            .unwrap_or_default()
            .chars()
            .take(2048)
            .map(|character| character.to_ascii_lowercase())
            .collect();
        let has = |needles: &[&str]| needles.iter().any(|needle| text.contains(needle));
        if has(&[
            "no space left on device",
            "not enough space on the disk",
            "disk quota exceeded",
        ]) {
            Self::NoSpace
        } else if has(&[
            "sign in to confirm",
            "login required",
            "private video",
            "members-only",
        ]) {
            Self::SiteAccess
        } else if has(&["unsupported url", "no suitable extractor"]) {
            Self::UnsupportedLink
        } else if has(&[
            "ffmpeg not found",
            "ffmpeg is not installed",
            "ffprobe and ffmpeg not found",
            "ffmpeg/ffprobe not found",
        ]) {
            Self::MissingFfmpeg
        } else if has(&[
            "postprocessing:",
            "postprocessing error:",
            "error merging formats",
            "conversion failed",
            "error while merging",
        ]) {
            Self::Processing
        } else if has(&[
            "requested format is not available",
            "no video formats found",
        ]) {
            Self::UnavailableFormat
        } else if has(&[
            "timed out",
            "connection reset",
            "temporary failure in name resolution",
            "network is unreachable",
            "http error 429",
        ]) {
            Self::Network
        } else if has(&["unable to extract", "extractor error"]) {
            Self::SiteChanged
        } else if has(&["permission denied", "access is denied"]) {
            Self::Permission
        } else {
            Self::Other
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::SiteAccess => "The site requires access",
            Self::UnsupportedLink => "This link is not supported",
            Self::MissingFfmpeg => "ffmpeg is required",
            Self::Processing => "Could not merge or convert the media",
            Self::UnavailableFormat => "The requested quality is not available",
            Self::NoSpace => "Not enough disk space",
            Self::Network => "Could not finish the network request",
            Self::SiteChanged => "The site may have changed.",
            Self::Permission => "The app could not write to the download folder.",
            Self::Other => "Download failed",
        }
    }

    pub fn next_step(self) -> &'static str {
        match self {
            Self::SiteAccess => "Open the link in your browser and check whether you have access.",
            Self::UnsupportedLink => "Check that the link points to a supported media page.",
            Self::MissingFfmpeg => "Set up ffmpeg in Tools, then retry.",
            Self::Processing => "Check ffmpeg in Tools before retrying.",
            Self::UnavailableFormat => "Use Review options to choose another quality.",
            Self::NoSpace => "Free space in the download destination, then retry.",
            Self::Network => "Check your connection or wait a moment, then retry.",
            Self::SiteChanged => "Check for an app update, then retry.",
            Self::Permission => "Choose a folder you can write to, then retry.",
            Self::Other => "Open Details to see what the downloader reported.",
        }
    }

    pub fn points_to_tools(self) -> bool {
        matches!(self, Self::MissingFfmpeg | Self::Processing)
    }

    /// Copy only app-generated text. Never include a link, title, path, command
    /// line, browser information, credentials or raw process output.
    pub fn problem_report(self) -> String {
        format!(
            "ytTrayDL {}\nPlatform: {}\nProblem: {}\nNo links, paths, or logs included.",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            self.title()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn related_failures_get_distinct_and_bounded_guidance() {
        for (diagnostic, expected) in [
            (
                "ERROR: Postprocessing: ffmpeg not found",
                FailureKind::MissingFfmpeg,
            ),
            (
                "ERROR: Postprocessing: audio conversion failed",
                FailureKind::Processing,
            ),
            (
                "ERROR: [site] Sign in to confirm you're not a bot",
                FailureKind::SiteAccess,
            ),
            (
                "ERROR: Unsupported URL: https://example.invalid/private",
                FailureKind::UnsupportedLink,
            ),
            (
                "ERROR: Requested format is not available",
                FailureKind::UnavailableFormat,
            ),
            (
                "ERROR: [Errno 28] No space left on device",
                FailureKind::NoSpace,
            ),
            (
                "ERROR: HTTP Error 429: Too Many Requests",
                FailureKind::Network,
            ),
                (
                    "ERROR: Unable to extract video data",
                    FailureKind::SiteChanged,
                ),
        (
            "ERROR: [Errno 13] Permission denied",
            FailureKind::Permission,
            ),
            ("ERROR: HTTP Error 403: Forbidden", FailureKind::Other),
        ] {
            assert_eq!(FailureKind::from_error(Some(diagnostic)), expected);
            assert_ne!(expected.next_step(), "");
        }
        
                assert_eq!(FailureKind::from_error(None), FailureKind::Other);
        let overlong = "x".repeat(2048) + "ffmpeg not found";
        assert_eq!(FailureKind::from_error(Some(&overlong)), FailureKind::Other);
    }

    #[test]
    fn copied_report_cannot_echo_source_diagnostics() {
        let kind = FailureKind::from_error(Some(
            "ERROR: Unsupported URL https://private.invalid/access?token=secret C:/private/file",
        ));
        let report = kind.problem_report();
        assert!(report.contains("This link is not supported"));
        for private in ["private.invalid", "token", "secret", "C:/private", "ERROR:"] {
            assert!(!report.contains(private));
        }
    }
}
