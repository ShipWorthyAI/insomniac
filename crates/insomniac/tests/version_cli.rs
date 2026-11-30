use std::process::Command;

#[test]
fn version_long_flag_prints_version_and_exits_zero() {
    let output = Command::new(env!("CARGO_BIN_EXE_insomniac"))
        .arg("--version")
        .output()
        .unwrap();

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("insomniac {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn version_short_flag_prints_version_and_exits_zero() {
    let output = Command::new(env!("CARGO_BIN_EXE_insomniac"))
        .arg("-V")
        .output()
        .unwrap();

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("insomniac {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn version_exits_before_config_load_and_beats_status_and_once() {
    let output = Command::new(env!("CARGO_BIN_EXE_insomniac"))
        .args([
            "--version",
            "--config",
            "/nonexistent/path/invalid.unsupported",
            "--status",
            "--once",
        ])
        .output()
        .unwrap();

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("insomniac {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn help_takes_precedence_over_version() {
    for args in [&["--help", "--version"][..], &["-V", "-h"][..]] {
        let output = Command::new(env!("CARGO_BIN_EXE_insomniac"))
            .args(args)
            .output()
            .unwrap();

        assert!(output.status.success(), "args: {args:?}");
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            insomniac::cli::HELP_TEXT,
            "args: {args:?}"
        );
        assert!(output.stderr.is_empty(), "args: {args:?}");
    }
}

#[test]
fn version_does_not_bypass_parse_errors() {
    let output = Command::new(env!("CARGO_BIN_EXE_insomniac"))
        .args(["--version", "--not-a-flag"])
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("Error: UnknownArgument\n"), "{stderr}");
    assert!(stderr.ends_with(insomniac::cli::HELP_TEXT), "{stderr}");
}
