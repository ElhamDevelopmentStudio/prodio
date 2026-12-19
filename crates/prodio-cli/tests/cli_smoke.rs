use std::process::Command;

use tempfile::tempdir;

#[test]
fn cli_init_and_inspect_round_trips_abproj() {
    let dir = tempdir().expect("tempdir");
    let abproj = dir.path().join("demo.abproj");
    let bin = env!("CARGO_BIN_EXE_prodio-cli");

    let init_out = Command::new(bin)
        .args(["init", "--name", "Demo Project", "--out"])
        .arg(&abproj)
        .output()
        .expect("run prodio-cli init");
    assert!(
        init_out.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&init_out.stderr)
    );

    let inspect_out = Command::new(bin)
        .args(["inspect"])
        .arg(&abproj)
        .output()
        .expect("run prodio-cli inspect");
    assert!(
        inspect_out.status.success(),
        "inspect failed: {}",
        String::from_utf8_lossy(&inspect_out.stderr)
    );

    let stdout = String::from_utf8_lossy(&inspect_out.stdout);
    assert!(stdout.contains("Demo Project"));
    assert!(stdout.contains("\"schemaVersion\": 1"));
}
