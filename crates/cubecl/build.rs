use std::collections::BTreeMap;
use std::{env, process::Command};

fn main() {
    //rattle changes
    println!("cargo::rerun-if-changed=../../link_maraca.sh");
    println!("cargo::rerun-if-changed=../../maraca_lib/src");
    println!("cargo::rerun-if-changed=../../maraca_lib/maraca.toml");
    println!("cargo::rerun-if-changed=../../extras/all_num_traits/all_num_traits/src");
    println!("cargo::rerun-if-changed=../../extras/all_num_traits/all_num_traits/maraca.toml");

    let out = env::var("OUT_DIR").unwrap();
    let status = Command::new("sh").args(["../../link_maraca.sh", &out]).status().unwrap();
    assert!(status.success(), "building link_maraca failed");

    println!("cargo::rustc-link-search=native={out}");
    println!("cargo::rustc-link-lib=dylib=maraca_lib");
    println!("cargo::rustc-link-arg=-Wl,-rpath,{out}");


    //original
    let enable_runtime = cfg!(feature = "test-runtime");

    println!("cargo:rustc-check-cfg=cfg(any_runtime)");
    println!("cargo:rustc-check-cfg=cfg(test_runtime_default)");
    println!("cargo:rustc-check-cfg=cfg(test_runtime_cpu)");
    println!("cargo:rustc-check-cfg=cfg(test_runtime_cuda)");
    println!("cargo:rustc-check-cfg=cfg(test_runtime_hip)");
    println!("cargo:rustc-check-cfg=cfg(test_runtime_metal)");
    println!("cargo:rustc-check-cfg=cfg(test_runtime_wgpu)");

    let map = BTreeMap::from([
        ("cpu", cfg!(feature = "cpu")),
        ("cuda", cfg!(feature = "cuda")),
        ("hip", cfg!(feature = "hip")),
        // `cubecl-metal` compiles to nothing off Apple, so the feature links no
        // runtime there. A build script's own `cfg!` describes the host, so
        // the target has to be asked for.
        (
            "metal",
            cfg!(feature = "metal-native")
                && std::env::var("CARGO_CFG_TARGET_VENDOR").is_ok_and(|vendor| vendor == "apple"),
        ),
        ("wgpu", cfg!(feature = "wgpu")),
    ]);

    let enabled_features = map
        .iter()
        .filter(|(_, enabled)| **enabled)
        .map(|(k, _)| *k)
        .collect::<Vec<_>>();

    // Whether this build has a runtime to reach at all.
    if !enabled_features.is_empty() {
        println!("cargo:rustc-cfg=any_runtime");
    }

    // `test-runtime` turns wgpu on itself, so wgpu is the fallback: the tests
    // run on the one other runtime enabled, or on wgpu when there is none or
    // several.
    if enable_runtime {
        let others = enabled_features
            .iter()
            .filter(|name| **name != "wgpu")
            .collect::<Vec<_>>();
        match others.as_slice() {
            [only] => println!("cargo:rustc-cfg=test_runtime_{only}"),
            [] => println!("cargo:rustc-cfg=test_runtime_wgpu"),
            _ => println!("cargo:rustc-cfg=test_runtime_default"),
        }
    }
}
