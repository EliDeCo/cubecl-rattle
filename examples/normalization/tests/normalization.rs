use cubecl::Device;

#[test]
fn both_kernels_normalize_the_vector() {
    // [-1, 0, 1, 5] / sqrt(27)
    let expected = [-0.192_450, 0.0, 0.192_450, 0.962_250];

    let [normalized, divided_by_magnitude] = normalization::launch(&Device::default());

    assert_approx_eq(&normalized, &expected);
    assert_approx_eq(&divided_by_magnitude, &expected);
}

/// GPUs are allowed to approximate these functions, so results are compared within a tolerance.
fn assert_approx_eq(actual: &[f32], expected: &[f32]) {
    let close = |(a, e): (&f32, &f32)| (a - e).abs() <= 1e-3 * e.abs().max(1.0);

    assert!(
        actual.len() == expected.len() && actual.iter().zip(expected).all(close),
        "expected approximately {expected:?}, got {actual:?}"
    );
}
