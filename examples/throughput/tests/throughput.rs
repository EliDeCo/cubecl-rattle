//! Throughput is different on every device, so these only check that each benchmark runs without
//! panicking. A benchmark the device can't run reports so and still passes.

use cubecl::config::{CubeClRuntimeConfig, RuntimeConfig};
use std::sync::{Mutex, MutexGuard, Once, PoisonError};

/// Prepares the process for a benchmark, and keeps the others waiting until the guard is dropped.
///
/// Each benchmark allocates large buffers, so running them together could exhaust the device.
fn setup() -> MutexGuard<'static, ()> {
    static CONFIG: Once = Once::new();
    static RUNNING: Mutex<()> = Mutex::new(());

    CONFIG.call_once(|| {
        // Measurements are normally saved on disk and reused by later runs. Those taken here are
        // from a test build, so they must not end up in the results of a real benchmark.
        let mut config = CubeClRuntimeConfig::from_current_dir().override_from_env();
        config.throughput.disable_cache = true;
        CubeClRuntimeConfig::set(config);
    });

    // A benchmark that panicked has already failed its own test, and shouldn't fail the rest.
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

#[test]
fn all() {
    let _guard = setup();
    throughput::dispatch!(device => throughput::all(&device));
}

#[test]
fn compute_cmma() {
    let _guard = setup();
    throughput::dispatch!(device => throughput::compute_cmma(&device));
}

#[test]
fn compute_direct() {
    let _guard = setup();
    throughput::dispatch!(device => throughput::compute_direct(&device));
}

#[test]
fn launch_overhead() {
    let _guard = setup();
    throughput::dispatch!(device => throughput::launch_overhead(&device));
}

#[test]
fn memory() {
    let _guard = setup();
    throughput::dispatch!(device => throughput::memory(&device));
}

#[test]
#[ignore = "slow: measures every buffer size the device can allocate"]
fn memory_curve() {
    let _guard = setup();
    throughput::dispatch!(device => throughput::memory_curve(&device));
}

#[test]
fn memory_read() {
    let _guard = setup();
    throughput::dispatch!(device => throughput::memory_read(&device));
}

#[test]
fn memory_write() {
    let _guard = setup();
    throughput::dispatch!(device => throughput::memory_write(&device));
}
