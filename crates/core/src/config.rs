//! Configuration for TagVer operations.

use std::path::PathBuf;
use std::str::FromStr;

/// Verbosity levels for logging.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verbosity {
    /// Only error messages.
    Quiet,
    /// Warnings and errors (default).
    Normal,
    /// Informational messages, warnings, and errors (`verbose` or `info`).
    Verbose,
    /// Debug diagnostics and higher severity messages.
    Debug,
    /// Trace diagnostics and higher severity messages.
    Trace,
}

impl FromStr for Verbosity {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "quiet" => Ok(Verbosity::Quiet),
            "normal" => Ok(Verbosity::Normal),
            "verbose" | "info" => Ok(Verbosity::Verbose),
            "debug" => Ok(Verbosity::Debug),
            "trace" => Ok(Verbosity::Trace),
            _ => Err(format!("Invalid verbosity level: {}", s)),
        }
    }
}

/// Version parts that can be auto-incremented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionPart {
    /// Increment the major component and reset minor and patch to 0.
    Major,
    /// Increment the minor component and reset patch to 0.
    Minor,
    /// Increment the patch component (default).
    Patch,
}

impl FromStr for VersionPart {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "major" => Ok(VersionPart::Major),
            "minor" => Ok(VersionPart::Minor),
            "patch" => Ok(VersionPart::Patch),
            _ => Err(format!("Invalid version part: {}", s)),
        }
    }
}

/// Major.minor constraint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MajorMinor {
    /// Minimum major version component.
    pub major: u32,
    /// Minimum minor version component.
    pub minor: u32,
}

impl MajorMinor {
    /// Parse a MajorMinor from a string in the format "major.minor"
    pub fn parse(s: &str) -> Result<Self, String> {
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 2 {
            return Err(format!("Expected format 'major.minor', got: {}", s));
        }

        let major = parts[0]
            .parse::<u32>()
            .map_err(|_| format!("Invalid major version: {}", parts[0]))?;
        let minor = parts[1]
            .parse::<u32>()
            .map_err(|_| format!("Invalid minor version: {}", parts[1]))?;

        Ok(MajorMinor { major, minor })
    }
}

/// Runtime configuration for TagVer operations.
///
/// # Defaults
/// - `work_dir`: `.` (ignored by library functions; pass the repository path as the `work_dir` argument instead)
/// - `tag_prefix`: empty (accept all tags)
/// - `auto_increment`: [`VersionPart::Patch`](crate::config::VersionPart)
/// - `default_prerelease_identifiers`: `"alpha.0"`
/// - `ignore_height`: `false`
/// - `verbosity`: [`Verbosity::Normal`](crate::config::Verbosity) (ignored by library functions; configure logging through the caller's `tracing` subscriber)
///
/// # Examples
/// ```rust
/// use tagver::{Config, VersionPart};
///
/// let mut config = Config::default();
/// config.tag_prefix = "v".into();
/// config.auto_increment = VersionPart::Minor;
/// config.ignore_height = true;
///
/// assert_eq!(config.tag_prefix, "v");
/// assert_eq!(config.auto_increment, VersionPart::Minor);
/// assert!(config.ignore_height);
/// ```
#[derive(Debug, Clone)]
pub struct Config {
    /// Working directory field populated by callers such as the CLI (default: `.`). Ignored by library functions (`calculate_version` and `calculate_version_with_fallback` read the path from their `work_dir` argument).
    pub work_dir: PathBuf,
    /// Tag prefix required on version tags (default: empty string, matching all SemVer tags).
    pub tag_prefix: String,
    /// Version component to increment after an RTM tag (default: `VersionPart::Patch`).
    pub auto_increment: VersionPart,
    /// Optional minimum `major.minor` version floor applied when not directly on a tag.
    pub minimum_major_minor: Option<MajorMinor>,
    /// Pre-release identifiers appended after an RTM tag or when no tags exist (default: `["alpha", "0"]`).
    pub default_prerelease_identifiers: Vec<String>,
    /// Optional build metadata appended after `+`.
    pub build_metadata: Option<String>,
    /// When `true`, uses effective height 0 during version synthesis (default: `false`).
    pub ignore_height: bool,
    /// Logging verbosity field populated by callers such as the CLI (default: `Verbosity::Normal`). Ignored by library functions; configure logging via the caller's `tracing` subscriber.
    pub verbosity: Verbosity,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            work_dir: ".".into(),
            tag_prefix: "".into(),
            auto_increment: VersionPart::Patch,
            minimum_major_minor: None,
            default_prerelease_identifiers: vec!["alpha".into(), "0".into()],
            build_metadata: None,
            ignore_height: false,
            verbosity: Verbosity::Normal,
        }
    }
}
