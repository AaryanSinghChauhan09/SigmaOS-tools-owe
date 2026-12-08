#![forbid(unsafe_code)]
//! SigmaOS-tools-owe — wallpaper descriptor & engine CLI.
//!
//! Commands:
//!   info <file> [--output NAME]     classify media kind, playable?
//!   set <file> --output NAME [...]  feed wallpaper specs to
//!                                   OweEngine::set_wallpaper,
//!                                   print per-output assignments

use sigmaos_tools_owe::{OweEngine, WallpaperDescriptor};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: owe info <file> [--output NAME] | owe set <file> --output NAME [...]");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "info" => {
            let Some(file) = args.get(1) else {
                eprintln!("usage: owe info <file> [--output NAME]");
                return ExitCode::from(2);
            };
            let output = args
                .iter()
                .position(|a| a == "--output")
                .and_then(|i| args.get(i + 1))
                .map(String::as_str)
                .unwrap_or("default");
            let d = WallpaperDescriptor::new(file, output);
            println!(
                "{} -> kind={:?} playable={} loop={} output={}",
                d.path().display(),
                d.kind(),
                d.is_playable(),
                d.loop_video(),
                d.output()
            );
            ExitCode::SUCCESS
        }
        "set" => {
            let mut engine = OweEngine::new();
            let mut i = 1;
            while i < args.len() {
                let file = &args[i];
                if file.starts_with('-') {
                    i += 1;
                    continue;
                }
                let output = if args.get(i + 1).map(String::as_str) == Some("--output") {
                    args.get(i + 2).cloned().unwrap_or_else(|| "default".into())
                } else {
                    "default".to_string()
                };
                let d = WallpaperDescriptor::new(file, &output);
                match engine.set_wallpaper(d) {
                    Ok(()) => println!(
                        "set {} -> {} ({:?})",
                        file,
                        output,
                        engine.get_for_output(&output).map(|w| w.kind())
                    ),
                    Err(e) => {
                        eprintln!("{file}: {e}");
                        return ExitCode::FAILURE;
                    }
                }
                i += if output != "default" { 3 } else { 1 };
            }
            println!("active={}", engine.count());
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
