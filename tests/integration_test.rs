// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use apt_listchanges::{by_urgency, parse, Urgency};
use std::process::Command;

#[test]
fn parse_and_filter_by_urgency() {
    // Arrange
    let doc = "\
sigma-foo (1.0-1) unstable; urgency=low

  * Minor polish.

sigma-bar (2.0-1) unstable; urgency=high

  * Security fix.
";

    // Act
    let entries = parse(doc).expect("parse changelog");
    let high = by_urgency(&entries, Urgency::High);

    // Assert
    assert_eq!(entries.len(), 2);
    assert_eq!(high.len(), 1);
    assert_eq!(high[0].package, "sigma-bar");
    assert_eq!(high[0].urgency, Urgency::High);
}

#[test]
fn cli_help_and_missing_file_behavior() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_apt-listchanges");

    // Act
    let help = Command::new(bin).arg("--help").output().expect("help");
    let missing = Command::new(bin)
        .args(["--file", "/nonexistent/sigmaos-missing-changelog"])
        .output()
        .expect("missing");

    // Assert
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("apt-listchanges"));
    assert!(!missing.status.success());
}
