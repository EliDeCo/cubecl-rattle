use cubecl::{Device, features::Plane};
use sum_things::KernelKind;

// The inputs are [-1, 10, 1, 5]. Every sum is a small integer, so the results are exact.
#[test]
fn every_kernel_sums_the_input() {
    let device = Device::default();
    let results = sum_things::launch(&device);

    let kinds: Vec<_> = results.iter().map(|(kind, _)| *kind).collect();
    assert_eq!(
        kinds,
        [
            KernelKind::Basic,
            KernelKind::Plane,
            KernelKind::TraitSum,
            KernelKind::SeriesSumThenMul,
        ]
    );

    let client = device.client();
    let uses_planes = client.features().plane.contains(Plane::Ops);
    // A plane sum only covers the whole input where all 4 units fit in one plane. On a device
    // with smaller planes the result depends on the hardware, so running is all that's checked.
    let sums_whole_input = !uses_planes || client.properties().hardware.plane_size_min >= 4;

    for (kind, output) in results {
        let expected = match kind {
            KernelKind::SeriesSumThenMul => [-15.0, 150.0, 15.0, 75.0],
            _ => [15.0; 4],
        };

        if kind == KernelKind::Basic || sums_whole_input {
            assert_eq!(output, expected, "wrong output for {kind:?}");
        }
    }
}
