//! `--tracing otel` isn't covered, since it needs an OpenTelemetry collector to export to.

use std::process::Command;

#[test]
fn reads_back_its_input_without_tracing() {
    assert_reads_back_input(&[]);
}

#[test]
fn reads_back_its_input_with_console_tracing() {
    assert_reads_back_input(&["--tracing", "console"]);
}

fn assert_reads_back_input(args: &[&str]) {
    let output = Command::new(env!("CARGO_BIN_EXE_tracing_example"))
        .args(args)
        .output()
        .expect("The example binary should start");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success() && stdout.contains("Output => [-1.0, 10.0, 1.0, 5.0]"),
        "{}\nstdout:\n{stdout}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}
