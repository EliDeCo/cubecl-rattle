//! Short names for conditions, such as `#[cfg(std_io)]`. The build scripts of the crates that use them
//! include this file. The conditions are plain `bool`s, so that they are easy to port to Rattle.

use std::env;

/// Sets each name that holds for the crate being built.
pub fn set() {
    let std = feature("STD");
    let wasm = target("FAMILY", "wasm");
    let windows = target("OS", "windows");
    let linux = target("OS", "linux");
    let macos = target("OS", "macos");
    let ios = target("OS", "ios");
    let android = target("OS", "android");

    name("multi_threading", std && !wasm);
    // Targets with a working `thread_local!` (includes single-threaded wasm with std).
    name("stream_local", std);
    // Tokio runtime support (never on wasm).
    name("tokio_rt", feature("TOKIO") && !wasm);
    // It asks for `test`, which a build script can't see, so it has always been off.
    // TODO: We can't yet activate it for everything because of how error handling is done in matmul.
    name("backtrace", false);

    // Some features like autotune caching, compilation caching, and config loading
    // require std with OS-level filesystem and environment access.
    let std_io = std && (windows || linux || macos || android);
    name("std_io", std_io);

    // Durable persistence: a file on std_io targets, OPFS in the browser.
    let persistence = feature("PERSISTENCE") && (std_io || wasm);
    name("persistence", persistence);
    // Native durable persistence and bundle tooling.
    name("native_cache", feature("PERSISTENCE") && std_io);
    // Browser durable persistence.
    name("browser_cache", feature("PERSISTENCE") && wasm);
    // The compiled kernels persist natively only: the browser compiles its
    // shaders itself, so it has no artifact to store.
    name("compilation_cache", persistence && !wasm);
    // The results and errors the tune cache stores and the autotune log
    // records derive serde wherever either exists.
    name("serializable", std_io || persistence);

    // `cubecl-runtime` alone decides it for the library. `cubecl-server` only uses it in tests; a test run
    // turns the feature on through that crate's, which forwards there.
    name(
        "exclusive_memory_only",
        feature("EXCLUSIVE_MEMORY_ONLY") || wasm,
    );

    name("apple_silicon", macos && target("ARCH", "aarch64"));
    // Renderdoc adds a compile time error on MacOS and iOS
    name("renderdoc", feature("RENDERDOC") && !(macos || ios));

    // A counter is compiled where its feature is on and its platform keeps it.
    let amdgpu_busy_percent = feature("AMDGPU_BUSY_PERCENT") && linux;
    name("amdgpu_busy_percent", amdgpu_busy_percent);
    let intel_idle_residency = feature("INTEL_IDLE_RESIDENCY") && linux;
    name("intel_idle_residency", intel_idle_residency);
    let nvml = feature("NVML") && linux;
    name("nvml", nvml);
    let gpu_engine_counters = feature("GPU_ENGINE_COUNTERS") && windows;
    name("gpu_engine_counters", gpu_engine_counters);
    let io_accelerator = feature("IO_ACCELERATOR") && macos;
    name("io_accelerator", io_accelerator);
    name(
        "card_counter",
        amdgpu_busy_percent
            || intel_idle_residency
            || nvml
            || gpu_engine_counters
            || io_accelerator,
    );
}

/// Whether the crate being built has this feature on, for example `STD`.
fn feature(name: &str) -> bool {
    env::var_os(format!("CARGO_FEATURE_{name}")).is_some()
}

/// Whether the target system has this value, for example `OS` and `linux`.
fn target(key: &str, value: &str) -> bool {
    env::var(format!("CARGO_CFG_TARGET_{key}"))
        .is_ok_and(|all| all.split(',').any(|one| one == value))
}

/// Tells the compiler that the name exists, and sets it if it holds.
fn name(name: &str, holds: bool) {
    println!("cargo:rustc-check-cfg=cfg({name})");
    if holds {
        println!("cargo:rustc-cfg={name}");
    }
}
