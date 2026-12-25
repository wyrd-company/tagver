//! TagVer CLI - Command-line tool for minimalistic versioning using Git tags

use clap::{ArgAction, CommandFactory, FromArgMatches, Parser};
use std::path::PathBuf;
use std::process::exit;

use tagver::{calculate_version, Config, TagVerError, Verbosity, VersionPart};
use tracing::{debug, error, info, warn};
use tracing_subscriber::FmtSubscriber;

#[cfg(test)]
mod user_docs;

shadow_rs::shadow!(build);
const CLI_VERSION: &str = env!("TAGVER_CALCULATED_VERSION");

const ENV_TAG_PREFIX: &str = "TAGVER_TAGPREFIX";
const ENV_AUTO_INCREMENT: &str = "TAGVER_AUTOINCREMENT";
const ENV_DEFAULT_PRERELEASE: &str = "TAGVER_DEFAULTPRERELEASEIDENTIFIERS";
const ENV_MINIMUM_MAJOR_MINOR: &str = "TAGVER_MINIMUMMAJORMINOR";
const ENV_IGNORE_HEIGHT: &str = "TAGVER_IGNOREHEIGHT";
const ENV_BUILD_METADATA: &str = "TAGVER_BUILDMETADATA";
const ENV_VERBOSITY: &str = "TAGVER_VERBOSITY";

#[cfg(test)]
struct EnvOptionSpec {
    cli_long: &'static str,
    env_var: &'static str,
    accepted_values: &'static str,
    env_behavior: &'static str,
    flag_behavior: &'static str,
}

#[cfg(test)]
const ENV_OPTION_SPECS: &[EnvOptionSpec] = &[
    EnvOptionSpec {
        cli_long: "tag-prefix",
        env_var: ENV_TAG_PREFIX,
        accepted_values: "String prefix (e.g., `v`, `release-`)",
        env_behavior: "Empty string is ignored and keeps the default",
        flag_behavior:
            "Empty string (`-t \"\"`) sets an empty prefix and overrides `TAGVER_TAGPREFIX`",
    },
    EnvOptionSpec {
        cli_long: "auto-increment",
        env_var: ENV_AUTO_INCREMENT,
        accepted_values: "`major`, `minor`, `patch` (case-insensitive)",
        env_behavior: "Unrecognized values are ignored and keep the default",
        flag_behavior: "Invalid values exit with code `2`",
    },
    EnvOptionSpec {
        cli_long: "default-pre-release-identifiers",
        env_var: ENV_DEFAULT_PRERELEASE,
        accepted_values: "Dot-separated identifiers (e.g., `alpha.0`, `preview.1`)",
        env_behavior: "Empty string is ignored and keeps the default",
        flag_behavior:
            "Empty string (`-p \"\"`) is not ignored and produces invalid SemVer (e.g., `1.2.4-.1`)",
    },
    EnvOptionSpec {
        cli_long: "minimum-major-minor",
        env_var: ENV_MINIMUM_MAJOR_MINOR,
        accepted_values: "`<major>.<minor>` unsigned integers (e.g., `1.0`)",
        env_behavior: "Unparseable values are ignored and keep the default",
        flag_behavior:
            "Unparseable values are silently ignored, keeping any valid `TAGVER_MINIMUMMAJORMINOR` value or none",
    },
    EnvOptionSpec {
        cli_long: "ignore-height",
        env_var: ENV_IGNORE_HEIGHT,
        accepted_values: "`true`, `false`",
        env_behavior: "Non-boolean values are ignored and keep the default",
        flag_behavior:
            "Boolean switch enabling height suppression; cannot clear `TAGVER_IGNOREHEIGHT=true`",
    },
    EnvOptionSpec {
        cli_long: "build-metadata",
        env_var: ENV_BUILD_METADATA,
        accepted_values: "SemVer build metadata string (e.g., `ci.42`)",
        env_behavior: "Empty string is ignored and keeps the default",
        flag_behavior:
            "Empty string (`-b \"\"`) is not ignored and appends a trailing `+` (invalid SemVer)",
    },
    EnvOptionSpec {
        cli_long: "verbosity",
        env_var: ENV_VERBOSITY,
        accepted_values:
            "`quiet`, `normal`, `verbose` (`info`), `debug`, `trace` (case-insensitive)",
        env_behavior:
            "Unrecognized values are ignored; CLI tracing initializes before reading this variable so it does not affect CLI log output",
        flag_behavior:
            "Invalid values exit with code `2`; sets CLI tracing level (written to standard output)",
    },
];

#[derive(Parser, Debug, Clone)]
#[command(name = "tagver")]
#[command(about = "Calculate version numbers from Git tags")]
#[command(version = CLI_VERSION)]
struct Args {
    /// Working directory to analyze (defaults to current directory)
    #[arg(default_value = ".")]
    working_directory: PathBuf,

    /// Tag prefix to filter tags (e.g., 'v' for 'v1.0.0')
    #[arg(short = 't', long = "tag-prefix")]
    tag_prefix: Option<String>,

    /// Auto-increment policy for RTM versions (major, minor, patch)
    #[arg(short = 'a', long = "auto-increment", value_parser = parse_version_part)]
    auto_increment: Option<VersionPart>,

    /// Default pre-release identifiers (e.g., 'alpha.0')
    #[arg(short = 'p', long = "default-pre-release-identifiers")]
    default_prerelease_identifiers: Option<String>,

    /// Minimum major.minor version constraint (e.g., '1.0')
    #[arg(short = 'm', long = "minimum-major-minor")]
    minimum_major_minor: Option<String>,

    /// Ignore height in version calculation
    #[arg(short = 'i', long = "ignore-height", action = ArgAction::SetTrue)]
    ignore_height: bool,

    /// Build metadata to append to versions
    #[arg(short = 'b', long = "build-metadata")]
    build_metadata: Option<String>,

    /// Output format (text, json)
    #[arg(short = 'f', long = "format", value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,

    /// Verbosity level (quiet, normal, verbose, debug, trace)
    #[arg(short = 'v', long = "verbosity", value_parser = parse_verbosity)]
    verbosity: Option<Verbosity>,
}

#[derive(clap::ValueEnum, Clone, Debug, Default)]
enum OutputFormat {
    #[default]
    Text,
    Json,
}

fn parse_version_part(s: &str) -> Result<VersionPart, String> {
    s.parse::<VersionPart>()
}

fn parse_verbosity(s: &str) -> Result<Verbosity, String> {
    s.parse::<Verbosity>()
}

fn main() {
    let long_ver: &'static str = Box::leak(long_version().into_boxed_str());

    let mut cmd = Args::command();
    cmd = cmd.version(CLI_VERSION).long_version(long_ver);
    let args = Args::from_arg_matches(&cmd.get_matches()).unwrap_or_else(|e| e.exit());

    // Set up logging based on verbosity level
    let verbosity = args.verbosity.clone().unwrap_or(Verbosity::Normal);
    let tracing_level = match verbosity {
        Verbosity::Quiet => tracing::Level::ERROR,
        Verbosity::Normal => tracing::Level::WARN,
        Verbosity::Verbose => tracing::Level::INFO,
        Verbosity::Debug => tracing::Level::DEBUG,
        Verbosity::Trace => tracing::Level::TRACE,
    };

    let subscriber = FmtSubscriber::builder()
        .with_max_level(tracing_level)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    // Build configuration from CLI arguments and environment variables
    let args_clone = args.clone();
    let config = build_config(&args_clone);

    debug!("Using configuration: {:?}", config);

    // Calculate the version
    let working_dir = args.working_directory.clone();
    let result = match calculate_version(working_dir, &config) {
        Ok(result) => {
            info!("Calculated version: {}", result);
            match args.format {
                OutputFormat::Text => println!("{}", result),
                OutputFormat::Json => {
                    let json = serde_json::json!({
                        "version": result.version.to_string(),
                        "major": result.version.major,
                        "minor": result.version.minor,
                        "patch": result.version.patch,
                        "pre_release": result.version.prerelease,
                        "build_metadata": result.version.build_metadata,
                        "height": result.height,
                        "is_from_tag": result.is_from_tag
                    });
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&json).expect("Failed to serialize version")
                    );
                }
            }

            if result.height > 0 && !config.ignore_height {
                debug!("Height: {}", result.height);
            }

            if !result.is_from_tag {
                debug!("Version derived from ancestor tag (not exact match)");
            }

            0 // Success exit code
        }
        Err(e) => {
            match e {
                TagVerError::GitRepoNotFound(path) => {
                    error!("'{}' is not a valid Git working directory", path);
                }
                TagVerError::NoCommits => {
                    info!("No commits found. Using default version.");
                    println!("0.0.0-alpha.0");
                }
                TagVerError::ShallowRepo => {
                    warn!("Shallow repository detected. Version calculation may be incorrect. Fetch full history with 'git fetch --unshallow'.");
                    // Still try to calculate and return the result
                    if let Ok(result) = calculate_version(args.working_directory, &config) {
                        println!("{}", result);
                    }
                }
                _ => {
                    error!("Version calculation failed: {}", e);
                }
            }
            2 // Error exit code
        }
    };

    exit(result);
}

fn build_config(args: &Args) -> Config {
    let mut config = Config::default();

    // Environment variables can override defaults
    apply_env_vars(&mut config);

    // CLI arguments take precedence over environment variables
    config.work_dir = args.working_directory.clone();

    if let Some(prefix) = &args.tag_prefix {
        config.tag_prefix = prefix.clone();
    }

    if let Some(auto_inc) = &args.auto_increment {
        config.auto_increment = auto_inc.clone();
    }

    if let Some(identifiers) = &args.default_prerelease_identifiers {
        config.default_prerelease_identifiers =
            identifiers.split('.').map(|s| s.to_string()).collect();
    }

    if let Some(min_mm) = &args.minimum_major_minor {
        if let Ok(minor_major) = tagver::config::MajorMinor::parse(min_mm) {
            config.minimum_major_minor = Some(minor_major);
        }
    }

    if args.ignore_height {
        config.ignore_height = true;
    }

    if let Some(build_meta) = &args.build_metadata {
        config.build_metadata = Some(build_meta.clone());
    }

    if let Some(verbosity) = &args.verbosity {
        config.verbosity = verbosity.clone();
    }

    config
}

fn apply_env_vars(config: &mut Config) {
    use std::env;

    if let Ok(tag_prefix) = env::var(ENV_TAG_PREFIX) {
        if !tag_prefix.is_empty() {
            config.tag_prefix = tag_prefix;
        }
    }

    if let Ok(auto_inc) = env::var(ENV_AUTO_INCREMENT) {
        if let Ok(part) = auto_inc.parse::<VersionPart>() {
            config.auto_increment = part;
        }
    }

    if let Ok(identifiers) = env::var(ENV_DEFAULT_PRERELEASE) {
        if !identifiers.is_empty() {
            config.default_prerelease_identifiers =
                identifiers.split('.').map(|s| s.to_string()).collect();
        }
    }

    if let Ok(min_mm) = env::var(ENV_MINIMUM_MAJOR_MINOR) {
        if let Ok(minor_major) = tagver::config::MajorMinor::parse(&min_mm) {
            config.minimum_major_minor = Some(minor_major);
        }
    }

    if let Ok(ignore_height) = env::var(ENV_IGNORE_HEIGHT) {
        if let Ok(value) = ignore_height.parse::<bool>() {
            config.ignore_height = value;
        }
    }

    if let Ok(build_meta) = env::var(ENV_BUILD_METADATA) {
        if !build_meta.is_empty() {
            config.build_metadata = Some(build_meta);
        }
    }

    if let Ok(verbosity) = env::var(ENV_VERBOSITY) {
        if let Ok(level) = verbosity.parse::<Verbosity>() {
            config.verbosity = level;
        }
    }
}

fn long_version() -> String {
    format!(
        "{version}\ncommit: {commit} ({date})\nbuild: {build}\nrustc: {rustc}",
        version = CLI_VERSION,
        commit = build::SHORT_COMMIT,
        date = build::COMMIT_DATE,
        build = build::BUILD_TIME,
        rustc = build::RUST_VERSION,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_from_args() {
        let args = Args {
            working_directory: PathBuf::from("/tmp"),
            tag_prefix: Some("v".to_string()),
            auto_increment: Some(VersionPart::Minor),
            default_prerelease_identifiers: Some("beta.0".to_string()),
            minimum_major_minor: Some("2.1".to_string()),
            ignore_height: true,
            build_metadata: Some("build.123".to_string()),
            format: OutputFormat::Text,
            verbosity: Some(Verbosity::Debug),
        };

        let config = build_config(&args);

        assert_eq!(config.work_dir, PathBuf::from("/tmp"));
        assert_eq!(config.tag_prefix, "v");
        assert_eq!(config.auto_increment, VersionPart::Minor);
        assert_eq!(config.default_prerelease_identifiers, vec!["beta", "0"]);
        assert!(config.ignore_height);
        assert_eq!(config.build_metadata, Some("build.123".to_string()));
        assert_eq!(config.verbosity, tagver::config::Verbosity::Debug);
    }

    #[test]
    fn test_env_var_sets_verbosity() {
        // Preserve previous value to avoid leaking state
        let original = std::env::var("TAGVER_VERBOSITY").ok();
        std::env::set_var("TAGVER_VERBOSITY", "debug");

        let args = Args {
            working_directory: PathBuf::from("."),
            tag_prefix: None,
            auto_increment: None,
            default_prerelease_identifiers: None,
            minimum_major_minor: None,
            ignore_height: false,
            build_metadata: None,
            format: OutputFormat::Text,
            verbosity: None,
        };

        let config = build_config(&args);
        assert_eq!(config.verbosity, tagver::config::Verbosity::Debug);

        if let Some(val) = original {
            std::env::set_var("TAGVER_VERBOSITY", val);
        } else {
            std::env::remove_var("TAGVER_VERBOSITY");
        }
    }
}
