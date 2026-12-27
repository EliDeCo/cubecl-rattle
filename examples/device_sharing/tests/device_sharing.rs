#![cfg(feature = "wgpu")]

use sum_things::KernelKind;

#[test]
fn kernels_run_on_a_shared_wgpu_device() {
    let setup = device_sharing::create_wgpu_setup_from_raw();
    let device = cubecl::wgpu::init_device(setup, Default::default());
    device_sharing::assert_wgpu_device_existing(&device);

    let results = sum_things::launch(&cubecl::Device::Wgpu(device));

    // The other kernels depend on the device's plane size, which `sum_things` tests itself.
    let (_, output) = results
        .iter()
        .find(|(kind, _)| *kind == KernelKind::Basic)
        .expect("The basic kernel should have run");
    assert_eq!(output, &[15.0; 4]);
}
