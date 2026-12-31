//! New versions: what GitHub says about the newest Smooth TR release, and what is remembered from one run to the next.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

/// Where Smooth TR releases come from (independent from upstream `fursonek/smooth`).
pub const REPO: &str = "ardakrt/Smooth-TR";
/// Upstream repository this community edition builds upon.
pub const UPSTREAM_REPO: &str = "fursonek/smooth";
/// Upstream base commit this edition currently tracks.
pub const UPSTREAM_BASE: &str = "54532c4";
/// Smooth TR community revision on top of `CARGO_PKG_VERSION` (`0.5.0` -> `0.5.0-tr.2`).
pub const EDITION_REVISION: u32 = 2;
/// Standalone executable asset name for verified in-place updates on this architecture.
pub const FILE: &str = if cfg!(target_arch = "aarch64") { "smooth-arm64.exe" } else { "smooth.exe" };
/// Checksum manifest filename published alongside release artifacts.
pub const CHECKSUMS_FILE: &str = "SHA256SUMS.txt";
/// Nothing this program has a reason to be bigger than.
pub const LARGEST: u64 = 64 << 20;

/// A stable Smooth or Smooth-TR version.
///
/// Separates the upstream `(major, minor, patch)` version from the Smooth-TR community revision (`tr`).
/// Plain upstream versions have `tr = 0`; Smooth-TR revisions (`0.5.0-tr.1`) have `tr >= 1`.
/// Ordering compares `(major, minor, patch, tr)`, so `0.5.0 < 0.5.0-tr.1 < 0.5.0-tr.2 < 0.5.1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub tr: u32,
}

impl Version {
    pub const fn new(major: u32, minor: u32, patch: u32, tr: u32) -> Self {
        Self { major, minor, patch, tr }
    }

    pub const fn upstream(self) -> (u32, u32, u32) {
        (self.major, self.minor, self.patch)
    }

    pub const fn revision(self) -> u32 {
        self.tr
    }

    /// Parses `0.5.0`, `v0.5.0`, `0.5.0-tr.1`, or `v0.5.0-tr.1`.
    /// Prerelease tags such as `-beta`, `-rc.1`, or `-tr.1-rc.1` are rejected (`None`).
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim();
        let s = s.strip_prefix('v').or_else(|| s.strip_prefix('V')).unwrap_or(s);
        let (core, tr) = match s.split_once('-') {
            Some((core, suffix)) => {
                let rev = suffix.strip_prefix("tr.")?;
                if rev.is_empty() || !rev.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                let rev = rev.parse::<u32>().ok().filter(|&r| r >= 1)?;
                (core, rev)
            }
            None => (s, 0),
        };
        let mut n = core.split('.').map(|p| (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())).then(|| p.parse::<u32>().ok()).flatten());
        let v = Version { major: n.next()??, minor: n.next()??, patch: n.next()??, tr };
        n.next().is_none().then_some(v)
    }

    /// The Smooth-TR version currently running.
    pub fn own() -> Version {
        let mut v = Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default();
        if v.tr == 0 {
            v.tr = EDITION_REVISION;
        }
        v
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.tr > 0 {
            write!(f, "{}.{}.{}-tr.{}", self.major, self.minor, self.patch, self.tr)
        } else {
            write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
        }
    }
}

/// How a published release artifact can be applied safely.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// Verified standalone executable (`smooth.exe`) with SHA-256 digest: supports atomic handover update.
    DirectExe,
    /// Portable ZIP archive (for example `Smooth-0.5.0-TR-Win11-x64.zip`): directs user to the verified release page.
    ManualZip,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Head(String),
    Item(String),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: Version,
    pub notes: Vec<Note>,
    pub delivery: Delivery,
    pub asset_name: String,
    /// Where the release artifact can be fetched, and the same for authenticated `gh` requests.
    pub url: String,
    pub api: String,
    pub size: u64,
    /// SHA-256 in lowercase hexadecimal letters (mandatory for `DirectExe`; optional for `ManualZip`).
    pub sum: String,
    /// Optional verified `SHA256SUMS.txt` download URL from the same release.
    pub checksums_url: Option<String>,
    pub page: String,
}

impl Release {
    /// Only a direct executable with a valid SHA-256 digest is eligible for automated in-place replacement.
    pub fn can_auto_install(&self) -> bool {
        self.delivery == Delivery::DirectExe && is_sha256(&self.sum)
    }
}

pub fn is_sha256(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_manual_zip_asset(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    if !low.ends_with(".zip") {
        return false;
    }
    if ["kaynak", "source", "src"].iter().any(|bad| low.contains(bad)) {
        return false;
    }
    if cfg!(target_arch = "aarch64") {
        low.contains("arm64")
    } else {
        !low.contains("arm64") && (low.contains("x64") || low.contains("win11") || low.contains("win64"))
    }
}

/// Parses a standard `SHA256SUMS.txt` file and extracts the lowercase SHA-256 hash for `asset_name`.
pub fn parse_sha256sums(text: &str, asset_name: &str) -> Option<String> {
    let target = asset_name.trim().to_ascii_lowercase();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let hash = parts.next()?.to_ascii_lowercase();
        let file = parts.next()?.trim_start_matches('*').trim_start_matches("./").to_ascii_lowercase();
        if is_sha256(&hash) && file == target {
            return Some(hash);
        }
    }
    None
}

fn verified_asset_urls(url: &str, api: &str) -> bool {
    url.starts_with(&format!("https://github.com/{REPO}/releases/download/")) && api.starts_with(&format!("https://api.github.com/repos/{REPO}/releases/assets/"))
}

/// Parses the answer of `/repos/ardakrt/Smooth-TR/releases/latest`.
/// Rejects drafts, prereleases, foreign repositories, and artifacts that fail integrity/size constraints.
pub fn read(json: &str) -> Option<Release> {
    let v: Value = serde_json::from_str(json).ok()?;
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if ["draft", "prerelease"].iter().any(|k| v.get(k).and_then(Value::as_bool).unwrap_or(false)) {
        return None;
    }
    let version = Version::parse(&text(&v, "tag_name"))?;
    let page = text(&v, "html_url");
    if !page.starts_with(&format!("https://github.com/{REPO}/releases/")) {
        return None;
    }
    let assets = v.get("assets")?.as_array()?;
    let checksums_url = assets
        .iter()
        .find(|a| text(a, "name").eq_ignore_ascii_case(CHECKSUMS_FILE))
        .map(|a| text(a, "browser_download_url"))
        .filter(|u| u.starts_with(&format!("https://github.com/{REPO}/releases/download/")));

    let extract_sum = |asset: &Value| -> Option<String> {
        let digest = text(asset, "digest").to_ascii_lowercase();
        let sum = digest.strip_prefix("sha256:")?;
        is_sha256(sum).then(|| sum.to_string())
    };

    // 1. Prefer a verified standalone executable matching this architecture.
    if let Some(file) = assets.iter().find(|a| text(a, "name") == FILE) {
        let url = text(file, "browser_download_url");
        let api = text(file, "url");
        let size = file.get("size").and_then(Value::as_u64)?;
        let sum = extract_sum(file)?;
        if verified_asset_urls(&url, &api) && (1..=LARGEST).contains(&size) {
            return Some(Release { version, notes: notes(&text(&v, "body")), delivery: Delivery::DirectExe, asset_name: FILE.into(), url, api, size, sum, checksums_url, page });
        }
        return None;
    }

    // 2. Otherwise accept a Windows binary ZIP archive for safe manual update.
    let zip = assets.iter().find(|a| is_manual_zip_asset(&text(a, "name")))?;
    let asset_name = text(zip, "name");
    let url = text(zip, "browser_download_url");
    let api = text(zip, "url");
    let size = zip.get("size")?.as_u64()?;
    if !verified_asset_urls(&url, &api) || !(1..=LARGEST).contains(&size) {
        return None;
    }
    let sum = extract_sum(zip).unwrap_or_default();
    Some(Release { version, notes: notes(&text(&v, "body")), delivery: Delivery::ManualZip, asset_name, url, api, size, sum, checksums_url, page })
}

/// The Markdown of a release as plain lines.
fn notes(md: &str) -> Vec<Note> {
    let mut v: Vec<Note> = vec![];
    // Whether the next line still belongs to the last one.
    let mut on = false;
    for l in md.lines().map(str::trim) {
        if l.is_empty() || l.starts_with("<!--") {
            on = false;
        } else if l.starts_with('#') {
            v.push(Note::Head(plain(l.trim_start_matches('#'))));
            on = false;
        } else if let Some(t) = l.strip_prefix("- ").or(l.strip_prefix("* ")) {
            v.push(Note::Item(plain(t)));
            on = true;
        } else if let (true, Some(Note::Item(t) | Note::Text(t))) = (on, v.last_mut()) {
            *t = format!("{t} {}", plain(l));
        } else {
            v.push(Note::Text(plain(l)));
            on = true;
        }
    }
    v.retain(|n| !matches!(n, Note::Head(t) | Note::Item(t) | Note::Text(t) if t.is_empty()));
    v.truncate(60);
    v
}
/// Without the signs that make words bold, and with links reduced to their words.
fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('[') {
        let Some((b, c)) = rest[a..].find("](").and_then(|b| Some((a + b, a + b + rest[a + b..].find(')')?))) else { break };
        out += &rest[..a];
        out += &rest[a + 1..b];
        rest = &rest[c + 1..];
    }
    out += rest;
    out.replace("**", "").replace('`', "").trim().chars().take(400).collect()
}

/// Kept in `update.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// The version that ran last.
    pub ran: String,
    /// The newest one the user was told about.
    pub told: String,
    /// One that did not start and was taken back.
    pub failed: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Updated,
    Failed(String),
}
impl Memory {
    /// Called once at every start: is there something to say about the version now running?
    pub fn begin(&mut self, own: Version) -> Option<News> {
        let was = Version::parse(&std::mem::replace(&mut self.ran, own.to_string()));
        match std::mem::take(&mut self.failed) {
            f if !f.is_empty() => Some(News::Failed(f)),
            _ => was.filter(|w| *w < own).map(|_| News::Updated),
        }
    }
    /// Whether this version is still news. It is only once.
    pub fn tell(&mut self, v: Version) -> bool {
        let new = Version::parse(&self.told).is_none_or(|t| t < v);
        if new {
            self.told = v.to_string();
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(change: impl Fn(&mut Value)) -> Option<Release> {
        let mut v = serde_json::json!({
            "tag_name": "v0.5.0-tr.2", "draft": false, "prerelease": false, "html_url": "https://github.com/ardakrt/Smooth-TR/releases/tag/v0.5.0-tr.2",
            "body": "## New\r\n\r\n- **Updates** from the [program](https://x.y/z) itself,\r\n  with `notes`\r\n* Second\r\n\r\nThanks!\r\n",
            "assets": [{
                "name": "smooth.exe", "size": 3_000_000, "digest": "sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
                "url": "https://api.github.com/repos/ardakrt/Smooth-TR/releases/assets/1",
                "browser_download_url": "https://github.com/ardakrt/Smooth-TR/releases/download/v0.5.0-tr.2/smooth.exe",
            }],
        });
        change(&mut v);
        read(&v.to_string())
    }

    #[test]
    fn versions() {
        let v = Version::parse;
        assert_eq!(v("v0.5.0"), Some(Version::new(0, 5, 0, 0)));
        assert_eq!(v("v0.5.0-tr.1"), Some(Version::new(0, 5, 0, 1)));
        assert_eq!(v("0.5.0-tr.12"), Some(Version::new(0, 5, 0, 12)));
        assert_eq!(v("v0.5.0-tr.1").unwrap().upstream(), (0, 5, 0));
        assert_eq!(v("v0.5.0-tr.1").unwrap().revision(), 1);
        assert_eq!(v("v0.5.0-tr.1").unwrap().to_string(), "0.5.0-tr.1");
        assert_eq!(v("0.5.0").unwrap().to_string(), "0.5.0");
        assert!(v("0.5.0") < v("0.5.0-tr.1"));
        assert!(v("0.5.0-tr.1") < v("0.5.0-tr.2"));
        assert!(v("0.5.0-tr.2") < v("0.5.0-tr.10"));
        assert!(v("0.5.0-tr.99") < v("0.5.1"));
        assert!(v("0.5.1") < v("0.5.1-tr.1"));
        assert!(v("0.5.1-tr.1") < v("0.6.0-tr.1"));
        for bad in ["", "v", "1.2", "1.2.3.4", "0.5.0-beta", "0.5.0-rc.1", "0.5.0-tr.0", "0.5.0-tr.1-rc.1", "0.5.0-tr.", "1.+2.3", "1.2.99999999999"] {
            assert_eq!(v(bad), None, "{bad}");
        }
        assert_eq!(Version::own(), Version::new(0, 5, 0, EDITION_REVISION));
        assert_eq!(Version::own().to_string(), format!("{}-tr.{EDITION_REVISION}", env!("CARGO_PKG_VERSION")));
        assert!(v("v0.5.0-tr.1") < Some(Version::own()));
    }

    #[test]
    fn a_release() {
        let r = answer(|_| {}).unwrap();
        assert_eq!((r.version, r.size, r.delivery), (Version::new(0, 5, 0, 2), 3_000_000, Delivery::DirectExe));
        assert!(r.can_auto_install());
        assert!(r.sum.starts_with("ba7816bf"));
        assert_eq!(r.notes, [Note::Head("New".into()), Note::Item("Updates from the program itself, with notes".into()), Note::Item("Second".into()), Note::Text("Thanks!".into())]);
    }

    #[test]
    fn manual_zip_release_is_supported_without_auto_install() {
        let json = serde_json::json!({
            "tag_name": "v0.5.0-tr.2",
            "draft": false,
            "prerelease": false,
            "html_url": "https://github.com/ardakrt/Smooth-TR/releases/tag/v0.5.0-tr.2",
            "body": "## Yenilikler\n- Türkçe iyileştirmeler",
            "assets": [
                {
                    "name": "SHA256SUMS.txt",
                    "size": 191,
                    "url": "https://api.github.com/repos/ardakrt/Smooth-TR/releases/assets/10",
                    "browser_download_url": "https://github.com/ardakrt/Smooth-TR/releases/download/v0.5.0-tr.2/SHA256SUMS.txt"
                },
                {
                    "name": "Smooth-0.5.0-TR-Kaynak.zip",
                    "size": 4_814_361,
                    "url": "https://api.github.com/repos/ardakrt/Smooth-TR/releases/assets/11",
                    "browser_download_url": "https://github.com/ardakrt/Smooth-TR/releases/download/v0.5.0-tr.2/Smooth-0.5.0-TR-Kaynak.zip"
                },
                {
                    "name": "Smooth-0.5.0-TR-Win11-x64.zip",
                    "size": 6_665_701,
                    "url": "https://api.github.com/repos/ardakrt/Smooth-TR/releases/assets/12",
                    "browser_download_url": "https://github.com/ardakrt/Smooth-TR/releases/download/v0.5.0-tr.2/Smooth-0.5.0-TR-Win11-x64.zip"
                }
            ]
        });
        let r = read(&json.to_string()).unwrap();
        assert_eq!(r.version, Version::new(0, 5, 0, 2));
        assert_eq!(r.delivery, Delivery::ManualZip);
        assert_eq!(r.asset_name, "Smooth-0.5.0-TR-Win11-x64.zip");
        assert!(!r.can_auto_install());
        assert_eq!(r.checksums_url.as_deref(), Some("https://github.com/ardakrt/Smooth-TR/releases/download/v0.5.0-tr.2/SHA256SUMS.txt"));
    }

    #[test]
    fn prefers_direct_exe_when_both_exe_and_zip_exist() {
        let r = answer(|v| {
            v["assets"].as_array_mut().unwrap().insert(
                0,
                serde_json::json!({
                    "name": "Smooth-0.5.0-TR-Win11-x64.zip",
                    "size": 6_500_000,
                    "url": "https://api.github.com/repos/ardakrt/Smooth-TR/releases/assets/2",
                    "browser_download_url": "https://github.com/ardakrt/Smooth-TR/releases/download/v0.5.0-tr.2/Smooth-0.5.0-TR-Win11-x64.zip",
                }),
            );
        })
        .unwrap();
        assert_eq!(r.delivery, Delivery::DirectExe);
        assert!(r.can_auto_install());
    }

    /// Whatever cannot be checked, or comes from upstream or another repository, is not offered.
    #[test]
    fn not_a_release() {
        assert_eq!(answer(|v| v["prerelease"] = true.into()), None);
        assert_eq!(answer(|v| v["draft"] = true.into()), None);
        assert_eq!(answer(|v| v["tag_name"] = "v0.5.0-tr.2-rc.1".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["name"] = "smooth-arm64.exe".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["name"] = "Smooth-0.5.0-TR-Kaynak.zip".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = Value::Null), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = "sha256:12".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["size"] = (1u64 << 40).into()), None);
        // Upstream fursonek/smooth release must never be accepted by Smooth-TR's update channel.
        assert_eq!(
            answer(|v| {
                v["html_url"] = "https://github.com/fursonek/smooth/releases/tag/v0.7.1".into();
                v["assets"][0]["url"] = "https://api.github.com/repos/fursonek/smooth/releases/assets/1".into();
                v["assets"][0]["browser_download_url"] = "https://github.com/fursonek/smooth/releases/download/v0.7.1/smooth.exe".into();
            }),
            None
        );
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = "http://github.com/ardakrt/Smooth-TR/releases/download/v0.5.0-tr.2/smooth.exe".into()), None);
        assert_eq!(read(r#"{"message": "Not Found"}"#), None);
    }

    #[test]
    fn parses_sha256sums_manifest() {
        let sum = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let manifest = format!("# checksums\n{sum}  Smooth-0.5.0-TR-Win11-x64.zip\n0000000000000000000000000000000000000000000000000000000000000000 *smooth.exe\n");
        assert_eq!(parse_sha256sums(&manifest, "Smooth-0.5.0-TR-Win11-x64.zip").as_deref(), Some(sum));
        assert_eq!(parse_sha256sums(&manifest, "smooth.exe").as_deref(), Some("0000000000000000000000000000000000000000000000000000000000000000"));
        assert_eq!(parse_sha256sums(&manifest, "missing.zip"), None);
    }

    #[test]
    fn told_once() {
        let mut m = Memory::default();
        assert!(m.tell(Version::new(0, 5, 0, 2)));
        assert!(!m.tell(Version::new(0, 5, 0, 2)));
        assert!(!m.tell(Version::new(0, 5, 0, 1)));
        assert!(m.tell(Version::new(0, 5, 0, 3)));
    }

    #[test]
    fn after_an_update() {
        let mut m = Memory::default();
        // The very first start is no update.
        assert_eq!(m.begin(Version::new(0, 5, 0, 1)), None);
        assert_eq!(m.begin(Version::new(0, 5, 0, 2)), Some(News::Updated));
        assert_eq!(m.begin(Version::new(0, 5, 0, 2)), None);
        // Upgrading from legacy plain "0.5.0" update.json to "0.5.0-tr.1" is recognized cleanly.
        m.ran = "0.5.0".into();
        assert_eq!(m.begin(Version::new(0, 5, 0, 1)), Some(News::Updated));
        // Back to an old one by hand.
        assert_eq!(m.begin(Version::new(0, 5, 0, 0)), None);
        m.failed = "0.5.0-tr.3".into();
        assert_eq!(m.begin(Version::new(0, 5, 0, 1)), Some(News::Failed("0.5.0-tr.3".into())));
        assert_eq!(m.begin(Version::new(0, 5, 0, 1)), None);
    }
}
