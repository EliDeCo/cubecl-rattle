// #[cfg(not(target_os = "none"))]
// pub use web_time::{Duration, Instant};
#[cfg(all(target_family = "wasm", not(target_os = "none")))]
pub use web_time::{Duration, Instant};

// Needed because the crate itself only loads `std` with the `std` feature
#[cfg(not(any(target_family = "wasm", target_os = "none")))]
extern crate std as host_std;
#[cfg(not(any(target_family = "wasm", target_os = "none")))]
pub use self::host_std::time::{Duration, Instant};

#[cfg(target_os = "none")]
pub use embassy_time::{Duration, Instant};
