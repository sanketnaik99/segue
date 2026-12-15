use semver::Version;
use serde_json::Value;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const LATEST_API: &str = "https://api.github.com/repos/sanketnaik99/segue/releases/latest";
const RELEASES: &str = "https://github.com/sanketnaik99/segue/releases";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Default)]
pub enum Check {
    #[default]
    Idle,
    Checking,
    Finished(Result<Version, &'static str>),
}

pub fn latest_release() -> Result<Version, &'static str> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .https_only(true)
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent();
    let mut response = agent
        .get(LATEST_API)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", concat!("Segue/", env!("CARGO_PKG_VERSION")))
        .call()
        .map_err(|error| match error {
            ureq::Error::StatusCode(404) => "No published release was found.",
            ureq::Error::StatusCode(403 | 429) => "GitHub refused the check. Try again later.",
            _ => "Could not check for updates. Try again in a moment.",
        })?;
    let bytes = response
        .body_mut()
        .with_config()
        .limit(1024 * 1024)
        .read_to_vec()
        .map_err(|_| "Could not read the GitHub release. Try again in a moment.")?;
    parse_release(&bytes)
}

fn parse_release(bytes: &[u8]) -> Result<Version, &'static str> {
    let invalid = "GitHub returned unexpected release information.";
    let release: Value = serde_json::from_slice(bytes).map_err(|_| invalid)?;
    let version = release["tag_name"]
        .as_str()
        .and_then(|tag| tag.strip_prefix('v'))
        .and_then(|version| Version::parse(version).ok())
        .filter(|version| version.pre.is_empty() && version.build.is_empty())
        .ok_or(invalid)?;
    if !release["assets"].as_array().is_some_and(|assets| {
        assets
            .iter()
            .any(|asset| asset["name"] == "Segue.exe" && asset["state"] == "uploaded")
    }) {
        return Err("The latest release has no Windows download yet. Try again later.");
    }
    Ok(version)
}

pub fn is_newer(version: &Version) -> bool {
    version
        .cmp_precedence(&Version::parse(VERSION).expect("Cargo package version is valid"))
        .is_gt()
}

pub fn release_page(version: &Version) -> String {
    format!("{RELEASES}/tag/v{version}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_a_stable_version_and_a_published_windows_asset() {
        let release =
            br#"{"tag_name":"v0.10.0","assets":[{"name":"Segue.exe","state":"uploaded"}]}"#;
        let version = parse_release(release).unwrap();
        assert_eq!(version, Version::new(0, 10, 0));
        assert!(version > Version::new(0, 9, 0));
        assert_eq!(release_page(&version), format!("{RELEASES}/tag/v0.10.0"));

        for bad in [
            br#"{"tag_name":"v0.10.0-rc.1","assets":[{"name":"Segue.exe","state":"uploaded"}]}"#
                .as_slice(),
            br#"{"tag_name":"v0.10.0","assets":[{"name":"Segue.exe","state":"new"}]}"#,
            br#"{"tag_name":"v0.10.0","assets":[]}"#,
            br#"{"message":"API rate limit exceeded"}"#,
        ] {
            assert!(parse_release(bad).is_err());
        }
    }
}
