//! Reads the latest release from the GitHub API.

use crate::Result;
use grin_config::Release;
use semver::Version;
use serde::Deserialize;

/// GitHub leaves drafts and prereleases out of `latest`.
const LATEST_URL: &str = "https://api.github.com/repos/Wavesonics/grin/releases/latest";
const DOWNLOAD_PREFIX: &str = "https://github.com/Wavesonics/grin/releases/download/";
const TIMEOUT_SECS: u64 = 10;

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    html_url: String,
    prerelease: bool,
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}

/// Fetch the latest stable release. Blocks on the network.
pub fn fetch_latest() -> Result<Release> {
    let json = crate::http_agent(TIMEOUT_SECS)
        .get(LATEST_URL)
        .call()
        .and_then(|mut response| response.body_mut().read_to_string())
        .map_err(|e| format!("Could not reach GitHub: {e}"))?;
    parse_release(&json)
}

fn parse_release(json: &str) -> Result<Release> {
    let release: ApiRelease =
        serde_json::from_str(json).map_err(|e| format!("Unexpected reply from GitHub: {e}"))?;
    if release.prerelease {
        return Err("The latest release is a prerelease".into());
    }
    let version = release.tag_name.trim_start_matches('v');
    // The version becomes part of a path when installing.
    if Version::parse(version).is_err() {
        return Err(format!("Release has an invalid version: {version}"));
    }

    let name = format!("grin-{version}-x86_64-linux.tar.gz");
    let asset = release
        .assets
        .into_iter()
        .find(|asset| asset.name == name)
        .ok_or_else(|| format!("Release {version} has no download for this system"))?;
    let sha256 = asset
        .digest
        .as_deref()
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .ok_or_else(|| format!("Release {version} has no checksum"))?;
    if !asset.browser_download_url.starts_with(DOWNLOAD_PREFIX) {
        return Err(format!("Release {version} has an unexpected download URL"));
    }

    Ok(Release {
        version: version.to_string(),
        sha256: sha256.to_string(),
        url: asset.browser_download_url,
        page_url: release.html_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    const SHA: &str = "e978b7d220bf7b7e7bc931b161aaef69efb102e89e42760305ca10a21563ca50";
    const URL: &str =
        "https://github.com/Wavesonics/grin/releases/download/3.1.1/grin-3.1.1-x86_64-linux.tar.gz";

    fn response() -> Value {
        json!({
            "html_url": "https://github.com/Wavesonics/grin/releases/tag/3.1.1",
            "tag_name": "3.1.1",
            "prerelease": false,
            "assets": [{
                "name": "grin-3.1.1-x86_64-linux.tar.gz",
                "digest": format!("sha256:{SHA}"),
                "browser_download_url": URL,
            }],
        })
    }

    #[test]
    fn parses_a_release() {
        let release = parse_release(&response().to_string()).unwrap();
        assert_eq!(release.version, "3.1.1");
        assert_eq!(release.url, URL);
        assert_eq!(release.sha256, SHA);
        assert_eq!(
            release.page_url,
            "https://github.com/Wavesonics/grin/releases/tag/3.1.1"
        );
    }

    #[test]
    fn strips_v_prefix() {
        let mut json = response();
        json["tag_name"] = json!("v3.1.1");
        assert_eq!(parse_release(&json.to_string()).unwrap().version, "3.1.1");
    }

    #[test]
    fn rejects_prerelease() {
        let mut json = response();
        json["prerelease"] = json!(true);
        assert!(parse_release(&json.to_string()).is_err());
    }

    #[test]
    fn rejects_missing_asset() {
        let mut json = response();
        json["assets"][0]["name"] = json!("grin-3.1.1-aarch64-linux.tar.gz");
        assert!(parse_release(&json.to_string()).is_err());
    }

    #[test]
    fn rejects_missing_digest() {
        let mut json = response();
        json["assets"][0]["digest"] = Value::Null;
        assert!(parse_release(&json.to_string()).is_err());
    }

    #[test]
    fn rejects_foreign_download_url() {
        let mut json = response();
        json["assets"][0]["browser_download_url"] = json!("https://example.com/grin.tar.gz");
        assert!(parse_release(&json.to_string()).is_err());
    }

    #[test]
    fn rejects_a_version_that_is_not_semver() {
        let mut json = response();
        json["tag_name"] = json!("../../evil");
        json["assets"][0]["name"] = json!("grin-../../evil-x86_64-linux.tar.gz");
        assert!(parse_release(&json.to_string()).is_err());
    }
}
