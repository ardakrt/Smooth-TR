#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod acts;
mod app;
mod clips;
mod drop;
mod guard;
mod icons;
mod input;
mod install;
mod jobs;
mod layout;
mod overlay;
mod pick;
mod render;
mod search;
mod state;
mod surface;
mod take;
mod ui;
mod uia;
mod update;
mod views;
mod win;

use smooth_platform::{taskbar, util};
use std::time::{Duration, Instant};
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows::Win32::UI::HiDpi::*;

const HELP: &str = "smooth [option]
  (nothing)              start, or open the settings of the running copy
  --try                  start beside the Windows taskbar: nothing is hidden, no keys are taken
  --quit                 end the running copy
  --restore              bring the Windows taskbar back
  --install              copy to your programs, with a shortcut
  --uninstall            remove that copy
  --diagnose [file]      print or save a privacy-sanitized diagnostic report
  --export-config <file> export current settings to a portable JSON file
  --import-config <file> import validated settings from JSON (backs up current config)
  --version";

/// How long to wait for Explorer where there is nothing else to do.
const PATIENCE: Duration = Duration::from_secs(2);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map_or("", |s| s.as_str());
    let first = arg(0);
    if matches!(first, "--render" | "--help" | "-h" | "/?" | "--version" | "--diagnose" | "--export-config" | "--import-config") {
        // A program without a console can still write to the one it was started from.
        let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
    let end = |r: windows::core::Result<()>| {
        if let Err(e) = r {
            install::failed(&e);
            std::process::exit(1);
        }
    };
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    smooth_core::i18n::set_language(util::system_look().language);
    match first {
        "" | "--try" => run(first == "--try"),
        "--render" => {
            if let Err(e) = render::run(&args[1..]) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        "--guard" => guard::detach(arg(1).parse().unwrap_or(0)),
        "--watch" => guard::watch(arg(1).parse().unwrap_or(0)),
        taskbar::PLACE => taskbar::place(&args[1..]),
        "--handover" => update::hand_over(arg(1).parse().unwrap_or(0), arg(2), &args[3.min(args.len())..]),
        "--restore" => taskbar::restore(),
        "--quit" => {
            // Come back only when it is gone, so that whatever follows can start a new one.
            if let Some(pid) = win::call(win::Call::Quit) {
                guard::ended(pid, Duration::from_secs(10));
            }
        }
        "--install" => end(install::install()),
        "--uninstall" => end(install::uninstall()),
        "--claude-statusline" => install::claude_line(),
        "--diagnose" => {
            let cfg = smooth_core::config::Config::load(&app::file("config.toml"));
            let report = collect_diagnostics(&cfg);
            if let Some(dest) = args.get(1) {
                if let Err(e) = smooth_core::store::write_atomic(std::path::Path::new(dest), report.as_bytes()) {
                    eprintln!("failed to write diagnostic report: {e}");
                    std::process::exit(1);
                }
                println!("Diagnostic report saved to {dest}");
            } else {
                print!("{report}");
            }
        }
        "--export-config" => {
            let Some(dest) = args.get(1) else {
                eprintln!("usage: smooth --export-config <file>");
                std::process::exit(2);
            };
            let cfg = smooth_core::config::Config::load(&app::file("config.toml"));
            if let Err(e) = smooth_core::profiles::export_to_file(&cfg, std::path::Path::new(dest)) {
                eprintln!("{e}");
                std::process::exit(1);
            }
            println!("Settings exported to {dest}");
        }
        "--import-config" => {
            let Some(src) = args.get(1) else {
                eprintln!("usage: smooth --import-config <file>");
                std::process::exit(2);
            };
            if let Err(e) = smooth_core::profiles::import_from_file(std::path::Path::new(src), &app::file("config.toml")) {
                eprintln!("{e}");
                std::process::exit(1);
            }
            println!("Settings imported from {src}");
        }
        "--version" => println!("{} {}", smooth_core::APP, smooth_core::release::Version::own()),
        "--help" | "-h" | "/?" => println!("{HELP}"),
        other => {
            eprintln!("unknown option: {other}\n{HELP}");
            std::process::exit(2);
        }
    }
}

fn run(trial: bool) {
    let since = Instant::now();
    while !guard::alone() {
        // The other copy may be about to end. Then this one takes its place.
        match win::call(win::Call::Show) {
            Some(pid) if !guard::ended(pid, Duration::from_millis(1500)) => return,
            _ if since.elapsed() > Duration::from_secs(5) => return,
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    let var = |k: &str| std::env::var(k).ok();
    let screens = var("SMOOTH_SCREEN").map_or(0, |s| s.split(',').filter_map(|n| n.trim().parse::<u32>().ok()).filter(|n| *n < 32).fold(0, |bits, n| bits | 1 << n));
    let how = app::Run { trial, hands_off: var("SMOOTH_TEST").is_some(), screens };
    if !trial {
        // A copy that did not end properly may have left the taskbar hidden.
        taskbar::give_back(PATIENCE);
        guard::start();
    }
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        let text = format!("{} {}\n{p}\n{}\n", smooth_core::APP, smooth_core::release::Version::own(), std::backtrace::Backtrace::force_capture());
        let _ = std::fs::write(util::data_dir().join("crash.txt"), text);
        before(p);
    }));
    match std::panic::catch_unwind(|| app::start(how)) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            taskbar::give_back(PATIENCE);
            install::failed(&e);
            std::process::exit(1);
        }
        Err(_) => {
            taskbar::give_back(PATIENCE);
            std::process::exit(guard::PANIC as i32);
        }
    }
}

pub fn collect_diagnostics(cfg: &smooth_core::config::Config) -> String {
    use smooth_core::diag::{self, DiagnosticInput, DisplaySummary, RecoveryState};
    let monitors = util::monitors();
    let displays: Vec<DisplaySummary> =
        monitors.iter().enumerate().map(|(index, m)| DisplaySummary { index, width: m.w, height: m.h, scale_percent: (m.scale * 100.0).round() as u32, primary: m.primary }).collect();
    let data = util::data_dir();
    let crash_path = data.join("crash.txt");
    let crash_excerpt = std::fs::read_to_string(&crash_path).ok();
    let recovery = RecoveryState {
        taskbar_hidden_marker: data.join("taskbar.txt").exists(),
        broken_config_present: data.join("config.broken.toml").exists(),
        crash_log_present: crash_path.exists(),
        crash_excerpt,
    };
    let win_ver = util::windows_version();
    let os_user = std::env::var("USERNAME").ok();
    diag::format_report(&DiagnosticInput { windows_version: &win_ver, arch: std::env::consts::ARCH, cfg, displays: &displays, recovery: &recovery, os_user: os_user.as_deref() })
}
