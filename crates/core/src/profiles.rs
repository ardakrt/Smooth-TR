//! Taskbar layout & usage profiles, plus portable JSON settings backup/restore.
use crate::config::{BarAlign, Config, Hide, Island};
use crate::release::Version;
use crate::store;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub const BUNDLE_SCHEMA_VERSION: u32 = 1;

/// Built-in Smooth TR desktop usage presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfilePreset {
    Work,
    Gaming,
    Minimal,
}

impl ProfilePreset {
    pub const ALL: [ProfilePreset; 3] = [ProfilePreset::Work, ProfilePreset::Gaming, ProfilePreset::Minimal];

    /// Applies layout and focus defaults without discarding user pins, icons, feeds, or accounts.
    pub fn apply(self, cfg: &mut Config) {
        self.to_profile().apply(cfg);
    }

    pub fn to_profile(self) -> LayoutProfile {
        use Island::*;
        match self {
            ProfilePreset::Work => LayoutProfile {
                order: vec![Status, Pill, Apps, Memory, Cpu, Ai],
                hidden_islands: vec![],
                align: BarAlign::Center,
                positions: BTreeMap::new(),
                greeting: true,
                start_in_apps: false,
                floating_panels: false,
                hide: Hide::Never,
                reserve_space: true,
                do_not_disturb: false,
                step_aside: true,
            },
            ProfilePreset::Gaming => LayoutProfile {
                order: vec![Apps, Pill, Status],
                hidden_islands: vec![],
                align: BarAlign::Center,
                positions: BTreeMap::new(),
                greeting: false,
                start_in_apps: false,
                floating_panels: true,
                hide: Hide::Covered,
                reserve_space: false,
                do_not_disturb: true,
                step_aside: true,
            },
            ProfilePreset::Minimal => LayoutProfile {
                order: vec![Apps, Pill, Status],
                hidden_islands: vec![Pill],
                align: BarAlign::Center,
                positions: BTreeMap::new(),
                greeting: false,
                start_in_apps: false,
                floating_panels: false,
                hide: Hide::Never,
                reserve_space: true,
                do_not_disturb: false,
                step_aside: true,
            },
        }
    }
}

/// Snapshot of taskbar layout and focus behavior that can be saved and re-applied safely.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutProfile {
    pub order: Vec<Island>,
    pub hidden_islands: Vec<Island>,
    pub align: BarAlign,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub positions: BTreeMap<Island, u16>,
    pub greeting: bool,
    pub start_in_apps: bool,
    pub floating_panels: bool,
    pub hide: Hide,
    pub reserve_space: bool,
    pub do_not_disturb: bool,
    pub step_aside: bool,
}

impl Default for LayoutProfile {
    fn default() -> Self {
        ProfilePreset::Work.to_profile()
    }
}

impl LayoutProfile {
    pub fn capture(cfg: &Config) -> Self {
        Self {
            order: cfg.bar.order.clone(),
            hidden_islands: cfg.bar.hidden_islands.clone(),
            align: cfg.bar.align,
            positions: cfg.bar.positions.clone(),
            greeting: cfg.bar.greeting,
            start_in_apps: cfg.bar.start_in_apps,
            floating_panels: cfg.bar.floating_panels,
            hide: cfg.bar.hide,
            reserve_space: cfg.bar.reserve_space,
            do_not_disturb: cfg.alerts.do_not_disturb,
            step_aside: cfg.games.step_aside,
        }
    }

    pub fn apply(&self, cfg: &mut Config) {
        cfg.bar.order = self.order.clone();
        cfg.bar.hidden_islands = self.hidden_islands.clone();
        cfg.bar.align = self.align;
        cfg.bar.positions = self.positions.clone();
        cfg.bar.greeting = self.greeting;
        cfg.bar.start_in_apps = self.start_in_apps;
        cfg.bar.floating_panels = self.floating_panels;
        cfg.bar.hide = self.hide;
        if self.hide != Hide::Never {
            cfg.bar.last_auto_hide = self.hide;
        }
        cfg.bar.reserve_space = self.reserve_space;
        cfg.alerts.do_not_disturb = self.do_not_disturb;
        cfg.games.step_aside = self.step_aside;
        // Keep the user's pinned tray island if they have pinned tray icons.
        if !cfg.bar.tray_pins.is_empty() && !cfg.bar.order.contains(&Island::Tray) {
            let at = cfg.bar.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
            cfg.bar.order.insert(at, Island::Tray);
        }
        cfg.repair();
    }
}

/// Versioned portable JSON backup of Smooth TR settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConfigBundle {
    pub schema_version: u32,
    pub edition: String,
    pub version: String,
    pub config: Config,
}

impl ConfigBundle {
    pub fn new(config: Config) -> Self {
        Self { schema_version: BUNDLE_SCHEMA_VERSION, edition: "Smooth-TR".into(), version: Version::own().to_string(), config }
    }
}

pub fn export_json(cfg: &Config) -> Result<String, String> {
    let bundle = ConfigBundle::new(cfg.clone());
    serde_json::to_string_pretty(&bundle).map(|s| s + "\n").map_err(|e| format!("failed to serialize settings: {e}"))
}

pub fn import_json(text: &str) -> Result<Config, String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut bundle: ConfigBundle = serde_json::from_str(text).map_err(|e| format!("invalid settings JSON: {e}"))?;
    if bundle.schema_version == 0 || bundle.schema_version > BUNDLE_SCHEMA_VERSION {
        return Err(format!("unsupported settings schema version: {}", bundle.schema_version));
    }
    bundle.config.repair();
    Ok(bundle.config)
}

pub fn export_to_file(cfg: &Config, dest: &Path) -> Result<(), String> {
    let json = export_json(cfg)?;
    store::write_atomic(dest, json.as_bytes()).map_err(|e| format!("failed to write {}: {e}", dest.display()))
}

/// Imports validated JSON settings into `config_path`, saving a `.backup.toml` copy of the prior file first.
pub fn import_from_file(src: &Path, config_path: &Path) -> Result<Config, String> {
    let text = std::fs::read_to_string(src).map_err(|e| format!("failed to read {}: {e}", src.display()))?;
    let cfg = import_json(&text)?;
    if config_path.exists() {
        let backup = config_path.with_extension("backup.toml");
        std::fs::copy(config_path, &backup).map_err(|e| format!("failed to back up existing config to {}: {e}", backup.display()))?;
    }
    cfg.save(config_path).map_err(|e| format!("failed to save {}: {e}", config_path.display()))?;
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Lang;
    use crate::feeds::Town;

    #[test]
    fn presets_switch_layout_without_losing_user_data() {
        let mut cfg = Config::default();
        cfg.general.language = Lang::Tr;
        cfg.bar.pins = Some(vec!["editor".into(), "browser".into()]);
        cfg.bar.toggle_tray_pin("app:chat:1");
        cfg.weather.town = Some(Town { name: "Istanbul".into(), region: "TR".into(), lat: 41.0, lon: 29.0 });
        cfg.feeds.calendars.push("https://example.com/cal.ics".into());

        ProfilePreset::Gaming.apply(&mut cfg);
        assert_eq!(cfg.bar.hide, Hide::Covered);
        assert!(!cfg.bar.reserve_space);
        assert!(cfg.bar.floating_panels);
        assert!(cfg.alerts.do_not_disturb);
        assert!(cfg.games.step_aside);
        assert!(cfg.bar.order.contains(&Island::Tray), "pinned tray icons remain available");
        assert_eq!(cfg.bar.pins.as_deref(), Some(&["editor".to_string(), "browser".to_string()][..]));
        assert_eq!(cfg.weather.town.as_ref().map(|t| t.name.as_str()), Some("Istanbul"));
        assert_eq!(cfg.feeds.calendars.len(), 1);

        ProfilePreset::Minimal.apply(&mut cfg);
        assert_eq!(cfg.bar.hide, Hide::Never);
        assert!(cfg.bar.reserve_space);
        assert!(!cfg.bar.enabled(Island::Pill));
        assert!(!cfg.alerts.do_not_disturb);

        ProfilePreset::Work.apply(&mut cfg);
        assert_eq!(cfg.bar.hide, Hide::Never);
        assert!(cfg.bar.enabled(Island::Pill));
        assert!(cfg.bar.enabled(Island::Cpu));
        assert!(cfg.bar.enabled(Island::Ai));
        assert_eq!(cfg.general.language, Lang::Tr);
    }

    #[test]
    fn custom_profile_capture_and_restore_round_trips() {
        let mut cfg = Config::default();
        cfg.bar.align = BarAlign::Split;
        cfg.bar.positions.insert(Island::Apps, 1200);
        cfg.bar.start_in_apps = true;
        cfg.bar.floating_panels = true;
        let saved = LayoutProfile::capture(&cfg);

        ProfilePreset::Minimal.apply(&mut cfg);
        assert!(!cfg.bar.start_in_apps && cfg.bar.positions.is_empty());

        saved.apply(&mut cfg);
        assert_eq!(cfg.bar.align, BarAlign::Split);
        assert_eq!(cfg.bar.positions.get(&Island::Apps), Some(&1200));
        assert!(cfg.bar.start_in_apps && cfg.bar.floating_panels);
    }

    #[test]
    fn json_export_import_validates_repairs_and_backs_up() {
        let mut cfg = Config::default();
        cfg.general.language = Lang::Tr;
        cfg.bar.icon_size = 28.0;
        let json = export_json(&cfg).unwrap();
        let imported = import_json(&json).unwrap();
        assert_eq!(imported, cfg);

        // Out-of-range values are clamped on import.
        let mut val: serde_json::Value = serde_json::from_str(&json).unwrap();
        val["config"]["look"]["tint"] = serde_json::json!(99.0);
        val["config"]["alerts"]["seconds"] = serde_json::json!(0);
        let repaired = import_json(&val.to_string()).unwrap();
        assert_eq!(repaired.look.tint, 0.95);
        assert_eq!(repaired.alerts.seconds, 2);

        // Unsupported schema and broken JSON fail cleanly.
        val["schema_version"] = serde_json::json!(99);
        assert!(import_json(&val.to_string()).is_err());
        assert!(import_json("{not json").is_err());

        // File import creates a backup of existing config.toml and leaves it untouched on failure.
        let dir = std::env::temp_dir().join(format!("smooth-profiles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cfg_path = dir.join("config.toml");
        let export_path = dir.join("backup.json");
        let broken_path = dir.join("broken.json");
        Config::default().save(&cfg_path).unwrap();
        let original_toml = std::fs::read_to_string(&cfg_path).unwrap();
        std::fs::write(&broken_path, "{broken").unwrap();
        assert!(import_from_file(&broken_path, &cfg_path).is_err());
        assert_eq!(std::fs::read_to_string(&cfg_path).unwrap(), original_toml);

        export_to_file(&cfg, &export_path).unwrap();
        let loaded = import_from_file(&export_path, &cfg_path).unwrap();
        assert_eq!(loaded.general.language, Lang::Tr);
        assert_eq!(std::fs::read_to_string(cfg_path.with_extension("backup.toml")).unwrap(), original_toml);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
