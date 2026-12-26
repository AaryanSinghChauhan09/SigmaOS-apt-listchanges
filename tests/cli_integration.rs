// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn cli_json_summary_seen_state_and_version_aaa() {
    // Arrange
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let sample = std::env::temp_dir().join(format!("sigmaos-listchanges-{nanos}.txt"));
    let seen = std::env::temp_dir().join(format!("sigmaos-listchanges-seen-{nanos}.db"));
    fs::write(
        &sample,
        "apt (2.9.0) trixie; urgency=high\n\n* Security fix.\n\nbash (5.2.21) trixie; urgency=low\n\n* Minor cleanup.\n",
    )
    .unwrap();
    let bin = env!("CARGO_BIN_EXE_apt-listchanges");

    // Act
    let ver = Command::new(bin).arg("--version").output().unwrap();
    let json = Command::new(bin)
        .args([
            "--min",
            "medium",
            "--json",
            "--save-seen",
            seen.to_str().unwrap(),
            "--file",
            sample.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let second = Command::new(bin)
        .args([
            "--min",
            "medium",
            "--json",
            "--save-seen",
            seen.to_str().unwrap(),
            "--file",
            sample.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let _ = fs::remove_file(&sample);
    let _ = fs::remove_file(&seen);

    // Assert
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains("sigmaos-apt-listchanges"));
    assert!(json.status.success());
    assert!(String::from_utf8_lossy(&json.stdout).contains("\"count\":1"));
    assert!(second.status.success());
    assert!(String::from_utf8_lossy(&second.stdout).contains("\"count\":0"));
}

#[test]
fn cli_apt_pipeline_and_which_work_aaa() {
    // Arrange
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let pipe = std::env::temp_dir().join(format!("sigmaos-listchanges-apt-{nanos}.txt"));
    fs::write(
        &pipe,
        "VERSION 3\nAPT::Architecture=amd64\n\napt 2.9.0 < 2.9.8 /var/cache/apt/archives/apt_2.9.8_amd64.deb\n",
    )
    .unwrap();
    let bin = env!("CARGO_BIN_EXE_apt-listchanges");

    // Act
    let out = Command::new(bin)
        .args([
            "--apt",
            "--which=news",
            "--json",
            "--file",
            pipe.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    fs::remove_file(&pipe).unwrap();

    // Assert
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"mode\":\"apt\""));
    assert!(stdout.contains("\"which\":\"news\""));
    assert!(stdout.contains("apt_2.9.8_amd64.deb"));
}
