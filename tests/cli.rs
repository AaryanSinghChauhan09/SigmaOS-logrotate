// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_help_and_isolated_rule_lifecycle() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-logrotate");
    let state = std::env::temp_dir().join(format!(
        "sigmaos-logrotate-it-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&state).unwrap();

    // Act
    let help = Command::new(bin).arg("--help").output().expect("help");
    let add = Command::new(bin)
        .env("XDG_STATE_HOME", &state)
        .args(["add", "syslog", "/var/log/syslog", "7", "50"])
        .output()
        .expect("add");
    let list = Command::new(bin)
        .env("XDG_STATE_HOME", &state)
        .arg("list")
        .output()
        .expect("list");
    let bad = Command::new(bin)
        .env("XDG_STATE_HOME", &state)
        .args(["add", "bad", "/var/log/bad", "not-a-number", "50"])
        .output()
        .expect("bad add");

    // Assert
    assert!(help.status.success());
    assert!(
        add.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&add.stderr)
    );
    assert!(String::from_utf8_lossy(&list.stdout).contains("syslog"));
    assert!(!bad.status.success(), "invalid rotate_count must fail fast");
    let _ = std::fs::remove_dir_all(&state);
}
