use std::process::Command;

/// The devices found are different on every machine, so this only checks that listing them works.
#[test]
fn runs_without_panicking() {
    let output = Command::new(env!("CARGO_BIN_EXE_device_identity"))
        .output()
        .expect("The example binary should start");

    assert!(
        output.status.success(),
        "{}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
