//! Local, privacy-sanitized diagnostic report for bug reports and recovery checks.
use crate::config::Config;
use crate::release::{Version, REPO, UPSTREAM_BASE, UPSTREAM_REPO};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplaySummary {
    pub index: usize,
    pub width: i32,
    pub height: i32,
    pub scale_percent: u32,
    pub primary: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecoveryState {
    pub taskbar_hidden_marker: bool,
    pub broken_config_present: bool,
    pub crash_log_present: bool,
    pub crash_excerpt: Option<String>,
}

pub struct DiagnosticInput<'a> {
    pub windows_version: &'a str,
    pub arch: &'a str,
    pub cfg: &'a Config,
    pub displays: &'a [DisplaySummary],
    pub recovery: &'a RecoveryState,
    pub os_user: Option<&'a str>,
}

/// Redacts Windows user profile paths (`C:\Users\<name>`) and explicit usernames from diagnostic excerpts.
pub fn sanitize_text(text: &str, user_names: &[&str]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = find_users_segment(rest) {
        let prefix_end = pos + 7; // "\users\" or "/users/"
        out.push_str(&rest[..prefix_end]);
        let after = &rest[prefix_end..];
        let seg_end = after.find(['\\', '/', '\r', '\n', ' ', '"', '\'', ')', ':']).unwrap_or(after.len());
        if seg_end > 0 {
            out.push_str("<USER>");
            rest = &after[seg_end..];
        } else {
            rest = after;
        }
    }
    out.push_str(rest);
    for &name in user_names {
        let name = name.trim();
        if name.len() >= 2 {
            out = out.replace(name, "<USER>");
        }
    }
    out
}

fn find_users_segment(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    if bytes.len() < 7 {
        return None;
    }
    for i in 0..=bytes.len() - 7 {
        let first = bytes[i];
        let last = bytes[i + 6];
        if (first == b'\\' || first == b'/') && (last == b'\\' || last == b'/') && bytes[i + 1..i + 6].eq_ignore_ascii_case(b"users") {
            return Some(i);
        }
    }
    None
}

/// Renders a Markdown report suitable for GitHub issues.
/// Never includes personal names, GitHub handles, calendar URLs, custom AI endpoints, weather town, or clipboard/todo contents.
pub fn format_report(input: &DiagnosticInput<'_>) -> String {
    let cfg = input.cfg;
    let visible: Vec<String> = cfg.bar.visible().map(|i| format!("{i:?}")).collect();
    let mut out = String::new();
    out.push_str("### Smooth TR Diagnostic Report\n\n");
    out.push_str(&format!("- **Smooth TR version:** `{}`\n", Version::own()));
    out.push_str(&format!("- **Update channel:** `{REPO}` (upstream `{UPSTREAM_REPO}` @ `{UPSTREAM_BASE}`)\n"));
    out.push_str(&format!("- **Architecture:** `{}`\n", input.arch));
    out.push_str(&format!("- **Windows:** `{}`\n", input.windows_version.trim()));
    out.push_str(&format!("- **Monitors ({}):** ", input.displays.len()));
    if input.displays.is_empty() {
        out.push_str("none detected\n");
    } else {
        let list: Vec<String> = input.displays.iter().map(|d| format!("#{} {}x{} @ {}%{}", d.index + 1, d.width, d.height, d.scale_percent, if d.primary { " (primary)" } else { "" })).collect();
        out.push_str(&list.join(", "));
        out.push('\n');
    }
    out.push_str("\n#### Configuration Summary (Sanitized)\n\n");
    out.push_str(&format!("- **Language:** `{:?}` | **Theme:** `{:?}` | **Glass:** `{:?}` | **Size:** `{:?}`\n", cfg.general.language, cfg.look.theme, cfg.look.glass, cfg.general.size));
    out.push_str(&format!(
        "- **Bar:** edge=`{:?}`, align=`{:?}`, hide=`{:?}`, reserve_space=`{}`, floating_panels=`{}`, all_screens=`{}`, apps_on=`{:?}`, pinned_positions=`{}`\n",
        cfg.bar.edge,
        cfg.bar.align,
        cfg.bar.hide,
        cfg.bar.reserve_space,
        cfg.bar.floating_panels,
        cfg.bar.all_screens,
        cfg.bar.apps_on,
        cfg.bar.positions.len()
    ));
    out.push_str(&format!("- **Visible islands:** `{}`\n", if visible.is_empty() { "none".into() } else { visible.join(", ") }));
    out.push_str(&format!(
        "- **Integration:** replace_taskbar=`{}`, win_key=`{}`, alt_tab=`{}`, media_keys=`{}`, clips_key=`{}`, game_step_aside=`{}`, updates=`{}`\n",
        cfg.general.replace_taskbar, cfg.general.win_key, cfg.general.alt_tab, cfg.general.media_keys, cfg.general.clips_key, cfg.games.step_aside, cfg.general.updates
    ));
    out.push_str("\n#### Recovery State\n\n");
    out.push_str(&format!(
        "- `taskbar.txt` present: `{}` | `config.broken.toml` present: `{}` | `crash.txt` present: `{}`\n",
        input.recovery.taskbar_hidden_marker, input.recovery.broken_config_present, input.recovery.crash_log_present
    ));
    if let Some(excerpt) = &input.recovery.crash_excerpt {
        let mut names = vec![];
        if let Some(u) = input.os_user {
            names.push(u);
        }
        if !cfg.general.name.is_empty() {
            names.push(cfg.general.name.as_str());
        }
        let cleaned = sanitize_text(excerpt, &names);
        let head: Vec<&str> = cleaned.lines().take(12).collect();
        if !head.is_empty() {
            out.push_str("\n```text\n");
            out.push_str(&head.join("\n"));
            out.push_str("\n```\n");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feeds::Town;

    #[test]
    fn sanitizes_windows_user_paths_and_names() {
        let raw = r"panic at C:\Users\ardak\Documents\secret.rs:10 for Arda";
        let clean = sanitize_text(raw, &["ardak", "Arda"]);
        assert!(!clean.contains("ardak"));
        assert!(!clean.contains("Arda"));
        assert!(clean.contains(r"C:\Users\<USER>\Documents\secret.rs:10"));
    }

    #[test]
    fn report_redacts_personal_config_and_crash_paths() {
        let mut cfg = Config::default();
        cfg.general.name = "ArdaSecretName".into();
        cfg.feeds.github = "private-gh-handle".into();
        cfg.feeds.calendars.push("https://calendar.example.com/private-token-123.ics".into());
        cfg.ai.sources.push("https://internal.example.com/secret-limits.json".into());
        cfg.weather.town = Some(Town { name: "SecretTown".into(), region: "TR".into(), lat: 0.0, lon: 0.0 });
        cfg.bar.icons.insert("app".into(), r"C:\Users\ardak\secret-icon.png".into());

        let report = format_report(&DiagnosticInput {
            windows_version: "Windows 11 24H2 (Build 26100)",
            arch: "x86_64",
            cfg: &cfg,
            displays: &[DisplaySummary { index: 0, width: 2560, height: 1440, scale_percent: 125, primary: true }],
            recovery: &RecoveryState {
                taskbar_hidden_marker: false,
                broken_config_present: false,
                crash_log_present: true,
                crash_excerpt: Some(r"Smooth 0.5.0-tr.1\npanicked at C:\Users\ardak\repo\src\main.rs:42".replace(r"\n", "\n")),
            },
            os_user: Some("ardak"),
        });

        assert!(report.contains("Smooth TR Diagnostic Report"));
        assert!(report.contains("ardakrt/Smooth-TR"));
        assert!(report.contains("2560x1440 @ 125% (primary)"));
        assert!(report.contains(r"C:\Users\<USER>\repo\src\main.rs:42"));
        for secret in ["ArdaSecretName", "private-gh-handle", "private-token-123", "secret-limits", "SecretTown", "secret-icon", "ardak\\"] {
            assert!(!report.contains(secret), "leaked secret `{secret}` in report:\n{report}");
        }
    }
}
