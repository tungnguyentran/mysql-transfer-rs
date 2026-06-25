use std::process::Command;

#[test]
fn help_lists_all_subcommands() {
    let out = Command::new(env!("CARGO_BIN_EXE_mysql-transfer"))
        .arg("--help")
        .output()
        .expect("run binary");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    for sub in ["transfer", "schema", "data", "inspect", "diff"] {
        assert!(stdout.contains(sub), "help missing `{sub}`");
    }
}

#[test]
fn transfer_help_shows_select_flag() {
    let out = Command::new(env!("CARGO_BIN_EXE_mysql-transfer"))
        .args(["transfer", "--help"])
        .output()
        .expect("run binary");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("--select"));
    assert!(stdout.contains("--dry-run"));
}
