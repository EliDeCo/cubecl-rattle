use cubecl::Device;

#[test]
fn computes_gelu() {
    let output = gelu::launch(&Device::default());

    assert_approx_eq(&output, &[-0.158_655, 0.0, 0.841_345, 5.0]);
}

/// GPUs are allowed to approximate these functions, so results are compared within a tolerance.
fn assert_approx_eq(actual: &[f32], expected: &[f32]) {
    let close = |(a, e): (&f32, &f32)| (a - e).abs() <= 1e-3 * e.abs().max(1.0);

    assert!(
        actual.len() == expected.len() && actual.iter().zip(expected).all(close),
        "expected approximately {expected:?}, got {actual:?}"
    );
}
