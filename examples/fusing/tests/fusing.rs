use cubecl::Device;

#[test]
fn computes_exp_and_ln() {
    let [exp, ln] = fusing::launch(&Device::default());

    assert_approx_eq(&exp, &[-1.0, 0.0, 1.0, 5.0].map(f32::exp));

    // The first two inputs are -1 and 0, whose logarithms differ from one GPU to another.
    assert_eq!(ln.len(), 4);
    assert_approx_eq(&ln[2..], &[1.0, 5.0].map(f32::ln));
}

/// GPUs are allowed to approximate these functions, so results are compared within a tolerance.
fn assert_approx_eq(actual: &[f32], expected: &[f32]) {
    let close = |(a, e): (&f32, &f32)| (a - e).abs() <= 1e-3 * e.abs().max(1.0);

    assert!(
        actual.len() == expected.len() && actual.iter().zip(expected).all(close),
        "expected approximately {expected:?}, got {actual:?}"
    );
}
