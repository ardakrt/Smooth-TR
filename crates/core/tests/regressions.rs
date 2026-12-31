//! Regression tests covering Turkish localization edge cases, config migration & corruption,
//! island drag/alignment/DPI widths, notification badges, profiles, diagnostics, and release channel safety.
use smooth_core::badges::{from_hint, Badge, Badges};
use smooth_core::config::{Bar, BarAlign, Config, Edge, Hide, Island, Lang};
use smooth_core::islands::{arrange, drop_island, snap_target, Arrangement, GAP, MARGIN};
use smooth_core::layout::{aligned, pin_row, Item, Placed};
use smooth_core::profiles::{export_json, import_json, ProfilePreset};
use smooth_core::release::{parse_sha256sums, read, Delivery, Memory, News, Version, REPO};
use smooth_core::search::{as_url, fold, score};

#[test]
fn turkish_character_folding_and_search_normalization() {
    for (ch, expected) in [('İ', 'i'), ('I', 'i'), ('ı', 'i'), ('ğ', 'g'), ('Ğ', 'g'), ('ş', 's'), ('Ş', 's'), ('ç', 'c'), ('Ç', 'c'), ('ö', 'o'), ('Ö', 'o'), ('ü', 'u'), ('Ü', 'u')] {
        assert_eq!(fold(ch), expected, "folding `{ch}`");
    }
    for (query, target) in [
        ("istanbul", "İstanbul"),
        ("isparta", "Isparta"),
        ("gorev cubugu", "Görev Çubuğu"),
        ("ceviriler", "Çeviriler"),
        ("islemci", "İşlemci"),
        ("ag ayarlari", "Ağ Ayarları"),
        ("secmek", "Seçmek"),
        ("ogleden sonra", "Öğleden Sonra"),
    ] {
        assert!(score(query, target).is_some(), "`{query}` should match `{target}`");
        assert_eq!(score(query, target), score(target, target), "accent-blind score parity for `{query}` / `{target}`");
    }
    assert_eq!(as_url("ardakaratas.com.tr").as_deref(), Some("https://ardakaratas.com.tr"));
    assert_eq!(as_url("github.com/ardakrt/Smooth-TR").as_deref(), Some("https://github.com/ardakrt/Smooth-TR"));
}

#[test]
fn legacy_and_corrupt_config_migration_preserves_valid_fields() {
    // Minimal config from an older Smooth 0.2/0.4 release without newer Smooth-TR fields.
    let legacy = r#"
[general]
language = "tr"
replace_taskbar = false
updates = false

[bar]
edge = "top"
order = ["status", "pill", "apps"]
hide = "covered"
pins = ["Microsoft.Windows.Explorer", "MSEdge"]
"#;
    let cfg = Config::parse(legacy);
    assert_eq!(cfg.general.language, Lang::Tr);
    assert!(!cfg.general.replace_taskbar);
    assert!(!cfg.general.updates);
    assert_eq!(cfg.bar.edge, Edge::Top);
    assert_eq!(cfg.bar.hide, Hide::Covered);
    assert_eq!(cfg.bar.align, BarAlign::Center);
    assert!(cfg.bar.snap);
    assert!(cfg.bar.greeting);
    assert!(!cfg.bar.start_in_apps);
    assert!(cfg.bar.tray_pins.is_empty());
    assert_eq!(cfg.bar.pins.as_deref(), Some(&["Microsoft.Windows.Explorer".to_string(), "MSEdge".to_string()][..]));

    // Partially corrupted values fall back per key without discarding valid keys in the same table.
    let partial = r#"
[general]
language = "tr"
size = "nonexistent-size"

[look]
tint = nan
accent = "not-a-hex"
glass = "wallpaper"

[bar]
icon_size = 999.0
edge = "bottom"
order = ["apps", "apps"]
"#;
    let repaired = Config::parse(partial);
    assert_eq!(repaired.general.language, Lang::Tr);
    assert_eq!(repaired.look.tint, 0.62);
    assert!(repaired.look.accent.is_empty());
    assert_eq!(repaired.bar.icon_size, Bar::ICON_SIZE_MAX);
    assert!(repaired.bar.order.contains(&Island::Status));
    assert!(repaired.bar.order.contains(&Island::Pill));
    assert!(repaired.bar.order.contains(&Island::Apps));

    // Completely unreadable TOML file is preserved as config.broken.toml.
    let dir = std::env::temp_dir().join(format!("smooth-reg-cfg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("config.toml");
    std::fs::write(&p, "[[[broken toml").unwrap();
    assert_eq!(Config::load(&p), Config::default());
    assert!(p.with_extension("broken.toml").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn badges_handle_turkish_english_polish_and_ignore_progress_hints() {
    for (hint, expected) in [
        ("3 okunmamış mesaj", Some(Badge::Count(3))),
        ("12 Okunmamış İleti", Some(Badge::Count(12))),
        ("1 yeni bildirim", Some(Badge::Count(1))),
        ("250 unread messages", Some(Badge::Count(250))),
        ("99+ okunmamış mesaj", Some(Badge::MoreThan(99))),
        ("Yeni etkinlik", Some(Badge::Dot)),
        ("Nieprzeczytane wiadomości: 4", Some(Badge::Count(4))),
        ("0 yeni bildirim", None),
        ("Okunmamış ileti yok", None),
        ("Downloading 64%", None),
        ("2 running windows", None),
        ("Discord", None),
    ] {
        assert_eq!(from_hint(hint), expected, "hint: `{hint}`");
    }
    assert_eq!(Badge::Count(100).label(), "99+");
    assert_eq!(Badge::MoreThan(120).label(), "99+");
    assert_eq!(Badge::Dot.label(), "");

    let mut set = Badges::default();
    set.buttons.push(("Discord.App".into(), Badge::Count(5)));
    assert_eq!(set.get("discord.app"), Some(Badge::Count(5)));
    set.disabled = true;
    assert_eq!(set.get("discord.app"), None);
}

#[test]
fn island_drag_alignment_and_dpi_scaled_widths_never_overlap_or_clip() {
    use Island::*;
    let items = [Item { kind: Status, w: 180.0 }, Item { kind: Pill, w: 220.0 }, Item { kind: Apps, w: 320.0 }];
    // Logical widths corresponding to 1080p@150% (1280), 1080p@100% (1920), 1440p@125% (2048), 4K@150% (2560), 4K@100% (3840).
    for width in [1280.0, 1536.0, 1920.0, 2048.0, 2560.0, 3840.0] {
        for align in [BarAlign::Left, BarAlign::Center, BarAlign::Right, BarAlign::Split] {
            let row = aligned(&items, width, GAP, MARGIN, align);
            assert!(row.windows(2).all(|w| w[0].x + w[0].w + GAP <= w[1].x + 0.01), "overlap at width={width} align={align:?}");
            assert!(row.iter().all(|p| p.x >= MARGIN - 0.01 && p.x + p.w <= width - MARGIN + 0.01), "clipped at width={width} align={align:?}");
        }
        let mut bar = Bar { order: vec![Status, Pill, Apps], ..Default::default() };
        let initial = aligned(&items, width, GAP, MARGIN, BarAlign::Center);
        for mode in [Arrangement::Center, Arrangement::Symmetric, Arrangement::Distribute] {
            arrange(&mut bar, initial.clone(), width, mode);
            let mut placed = initial.clone();
            pin_row(&mut placed, width, GAP, MARGIN, None, |id| bar.positions.get(&id).copied());
            assert!(placed.windows(2).all(|w| w[0].x + w[0].w + GAP <= w[1].x + 0.01));
            assert!(placed.iter().all(|p| p.x >= MARGIN - 0.01 && p.x + p.w <= width - MARGIN + 0.01));
        }
        // Snap target & drag drop near centre.
        let mut row: Vec<Placed<Island>> = aligned(&items, width, GAP, MARGIN, BarAlign::Split);
        let center_snap = snap_target(row.iter().copied(), Pill, width * 0.5 + 4.0, width);
        assert!(center_snap.is_some());
        drop_island(&mut bar, row.clone(), Pill, width * 0.5, width);
        pin_row(&mut row, width, GAP, MARGIN, None, |id| bar.positions.get(&id).copied());
        assert!(row.iter().all(|p| p.x >= MARGIN && p.x + p.w <= width - MARGIN));
    }
}

#[test]
fn update_channel_prevents_upstream_hijack_and_handles_revisions() {
    assert_eq!(REPO, "ardakrt/Smooth-TR");
    assert!(Version::parse("v0.5.0-tr.2") > Version::parse("v0.5.0-tr.1"));
    assert!(Version::parse("v0.6.0-tr.1") > Version::parse("v0.5.0-tr.99"));
    assert!(Version::parse("v0.5.0-tr.2-beta.1").is_none());

    let upstream_payload = serde_json::json!({
        "tag_name": "v0.7.1",
        "draft": false,
        "prerelease": false,
        "html_url": "https://github.com/fursonek/smooth/releases/tag/v0.7.1",
        "body": "Upstream release",
        "assets": [{
            "name": "smooth.exe",
            "size": 4_145_664,
            "digest": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            "url": "https://api.github.com/repos/fursonek/smooth/releases/assets/99",
            "browser_download_url": "https://github.com/fursonek/smooth/releases/download/v0.7.1/smooth.exe"
        }]
    });
    assert_eq!(read(&upstream_payload.to_string()), None, "Smooth-TR must never accept upstream fursonek/smooth payloads");

    let tr_zip_payload = serde_json::json!({
        "tag_name": "v0.5.0-tr.2",
        "draft": false,
        "prerelease": false,
        "html_url": "https://github.com/ardakrt/Smooth-TR/releases/tag/v0.5.0-tr.2",
        "body": "## Yenilikler\n- Bağımsız güncelleme kanalı",
        "assets": [{
            "name": "Smooth-0.5.0-TR-Win11-x64.zip",
            "size": 6_600_000,
            "url": "https://api.github.com/repos/ardakrt/Smooth-TR/releases/assets/100",
            "browser_download_url": "https://github.com/ardakrt/Smooth-TR/releases/download/v0.5.0-tr.2/Smooth-0.5.0-TR-Win11-x64.zip"
        }]
    });
    let rel = read(&tr_zip_payload.to_string()).unwrap();
    assert_eq!(rel.delivery, Delivery::ManualZip);
    assert!(!rel.can_auto_install());

    let sums = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  Smooth-0.5.0-TR-Win11-x64.zip\n";
    assert_eq!(parse_sha256sums(sums, &rel.asset_name).as_deref(), Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));

    let mut mem = Memory { ran: "0.5.0-tr.1".into(), told: "0.5.0-tr.1".into(), failed: String::new() };
    assert_eq!(mem.begin(Version::new(0, 5, 0, 2)), Some(News::Updated));
    assert!(mem.tell(Version::new(0, 5, 0, 3)));
    assert!(!mem.tell(Version::new(0, 5, 0, 3)));
}

#[test]
fn profiles_and_json_backup_preserve_integrity() {
    let mut cfg = Config::default();
    ProfilePreset::Gaming.apply(&mut cfg);
    let json = export_json(&cfg).unwrap();
    let restored = import_json(&json).unwrap();
    assert_eq!(restored, cfg);
}
