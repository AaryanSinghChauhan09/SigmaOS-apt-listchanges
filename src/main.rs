// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-apt-listchanges — report changelog entries above an urgency.

use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

use apt_listchanges::{
    by_urgency, parse, parse_apt_pipeline_debs, render_json, render_summary, ChangelogState, Entry,
    Urgency, WhichKind,
};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("apt-listchanges: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: apt-listchanges [--min LEVEL] [--file PATH|-] [--apt] [--which=news|changelogs|both] [--since VER] [--show-all] [--summary] [--reverse] [--save-seen FILE] [--dump-seen FILE] [--json] [--dry-run] [--version]\n\
         \n\
         Reads a Debian changelog (or APT Pre-Install-Pkgs pipeline with --apt) and prints each\n\
         entry whose urgency meets the threshold (low|medium|high|emergency; default: low).";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn urgency_name(u: Urgency) -> &'static str {
    match u {
        Urgency::Emergency => "emergency",
        Urgency::High => "high",
        Urgency::Medium => "medium",
        Urgency::Low => "low",
        Urgency::Unknown => "unknown",
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("sigmaos-apt-listchanges {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let mut min = Urgency::Low;
    let mut file: Option<String> = None;
    let mut apt_mode = false;
    let mut which = WhichKind::Both;
    let mut since: Option<String> = None;
    let mut show_all = false;
    let mut summary = false;
    let mut reverse = false;
    let mut json = false;
    let mut dry_run = false;
    let mut save_seen: Option<PathBuf> = None;
    let mut dump_seen: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--min" => {
                i += 1;
                match args.get(i) {
                    Some(v) => min = Urgency::parse(v),
                    None => usage(),
                }
            }
            "--file" => {
                i += 1;
                match args.get(i) {
                    Some(p) => file = Some(p.clone()),
                    None => usage(),
                }
            }
            "--apt" => apt_mode = true,
            "--which" => {
                i += 1;
                let Some(v) = args.get(i) else { usage() };
                match WhichKind::parse(v) {
                    Ok(w) => which = w,
                    Err(e) => return fail(e),
                }
            }
            a if a.starts_with("--which=") => {
                let v = &a["--which=".len()..];
                match WhichKind::parse(v) {
                    Ok(w) => which = w,
                    Err(e) => return fail(e),
                }
            }
            "--since" => {
                i += 1;
                match args.get(i) {
                    Some(v) => since = Some(v.clone()),
                    None => usage(),
                }
            }
            "--show-all" => show_all = true,
            "--save-seen" => {
                i += 1;
                match args.get(i) {
                    Some(p) => save_seen = Some(PathBuf::from(p)),
                    None => usage(),
                }
            }
            "--dump-seen" => {
                i += 1;
                match args.get(i) {
                    Some(p) => dump_seen = Some(PathBuf::from(p)),
                    None => usage(),
                }
            }
            "--summary" => summary = true,
            "--reverse" => reverse = true,
            "--json" => json = true,
            "--dry-run" => dry_run = true,
            a if a.starts_with('-') => {
                eprintln!("apt-listchanges: unknown option: {a}");
                usage();
            }
            _ => usage(),
        }
        i += 1;
    }

    if let Some(dump_path) = dump_seen {
        match std::fs::read_to_string(&dump_path) {
            Ok(raw) => {
                let state = ChangelogState::parse(&raw);
                print!("{}", state.render());
                return ExitCode::SUCCESS;
            }
            Err(e) => return fail(format!("cannot read {}: {e}", dump_path.display())),
        }
    }

    let text = match file.as_deref() {
        Some(path) if path != "-" => match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => return fail(format!("cannot read {path}: {e}")),
        },
        _ => {
            let mut buf = String::new();
            if let Err(e) = std::io::stdin().read_to_string(&mut buf) {
                return fail(format!("cannot read stdin: {e}"));
            }
            buf
        }
    };

    if apt_mode {
        let debs = parse_apt_pipeline_debs(&text);
        let which_str = match which {
            WhichKind::News => "news",
            WhichKind::Changelogs => "changelogs",
            WhichKind::Both => "both",
        };
        if json {
            let items: Vec<String> = debs.iter().map(|d| format!("\"{d}\"")).collect();
            println!(
                "{{\"mode\":\"apt\",\"which\":\"{which_str}\",\"debs\":[{}]}}",
                items.join(",")
            );
        } else {
            println!(
                "apt-listchanges --apt ({which_str}): {} .deb(s)",
                debs.len()
            );
            for d in &debs {
                println!("  {d}");
            }
        }
        return ExitCode::SUCCESS;
    }

    let entries = match parse(&text) {
        Ok(e) => e,
        Err(e) => return fail(e),
    };

    let mut state = match save_seen.as_ref().filter(|p| p.is_file()) {
        Some(p) => std::fs::read_to_string(p)
            .map(|raw| ChangelogState::parse(&raw))
            .unwrap_or_default(),
        None => ChangelogState::new(),
    };

    let mut filtered: Vec<Entry> = by_urgency(&entries, min)
        .into_iter()
        .filter(|e| {
            show_all || save_seen.is_none() || !state.pending(std::slice::from_ref(*e)).is_empty()
        })
        .filter(|e| since.as_deref().is_none_or(|s| e.version.as_str() > s))
        .cloned()
        .collect();
    if reverse {
        filtered.reverse();
    }

    if dry_run {
        if json {
            println!(
                "{{\"dry_run\":true,\"matched\":{},\"min_urgency\":\"{}\"}}",
                filtered.len(),
                urgency_name(min)
            );
        } else {
            println!(
                "dry-run: {} changelog entry(s) >= {}",
                filtered.len(),
                urgency_name(min)
            );
        }
        return ExitCode::SUCCESS;
    }

    if json {
        println!("{}", render_json(&filtered));
    } else if summary {
        print!("{}", render_summary(&filtered));
    } else {
        for e in &filtered {
            println!("{} ({}) {}", e.package, e.version, urgency_name(e.urgency));
            if let Some(a) = &e.author {
                println!("  Author: {a}");
            }
            if let Some(d) = &e.date {
                println!("  Date: {d}");
            }
            if !e.distribution.is_empty() {
                println!("  Distribution: {}", e.distribution);
            }
            for c in &e.changes {
                println!("  * {c}");
            }
            println!();
        }
    }

    if let Some(p) = save_seen {
        state.mark_seen(&filtered);
        if let Err(e) = std::fs::write(&p, state.render()) {
            return fail(format!("cannot write {}: {e}", p.display()));
        }
    }
    ExitCode::SUCCESS
}
