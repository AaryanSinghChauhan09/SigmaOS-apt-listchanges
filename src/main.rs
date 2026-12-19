// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-apt-listchanges — report changelog entries above an urgency.
//!
//! `apt-listchanges [--min LEVEL] [--file PATH|-]` parses Debian
//! changelog text and prints entries with urgency >= LEVEL
//! (low|medium|high|emergency; default: low). Input defaults to stdin.

use std::io::Read;
use std::process::ExitCode;

use apt_listchanges::{by_urgency, parse, Urgency};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("apt-listchanges: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: apt-listchanges [--min low|medium|high|emergency] [--file PATH|-]\n\
         \n\
         Reads a Debian changelog (stdin by default) and prints each\n\
         entry whose urgency meets the threshold.";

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
    let mut min = Urgency::Low;
    let mut file: Option<String> = None;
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
            a if a.starts_with('-') => {
                eprintln!("apt-listchanges: unknown option: {a}");
                usage();
            }
            _ => usage(),
        }
        i += 1;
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
    let entries = match parse(&text) {
        Ok(e) => e,
        Err(e) => return fail(e),
    };
    for e in by_urgency(&entries, min) {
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
    ExitCode::SUCCESS
}
