use cubecl::{Device, prelude::*};

#[cube(launch_unchecked)]
fn norm_test<F: Float, N: Size>(
    input: &[Vector<F, N>],
    output_a: &mut [Vector<F, N>],
    output_b: &mut [Vector<F, N>],
) {
    if ABSOLUTE_POS < input.len() {
        output_a[ABSOLUTE_POS] = Vector::normalize(input[ABSOLUTE_POS]);
        // The magnitude is a scalar, so it's broadcast back to a vector before dividing.
        output_b[ABSOLUTE_POS] =
            input[ABSOLUTE_POS] / Vector::new(Vector::magnitude(input[ABSOLUTE_POS]));
    }
}

/// Returns the input normalized with `normalize`, then the input divided by its `magnitude`.
pub fn launch(device: &Device) -> [Vec<f32>; 2] {
    let client = device.client();
    let input = &[-1., 0., 1., 5.];
    let vector_size = 4;
    let input_handle = client.create_from_slice(f32::as_bytes(input));
    let output_a_handle = client.empty(input.len() * core::mem::size_of::<f32>());
    let output_b_handle = client.empty(input.len() * core::mem::size_of::<f32>());

    unsafe {
        norm_test::launch_unchecked::<f32>(
            &client,
            CubeCount::Static(1, 1, 1),
            CubeDim::new_1d(input.len() as u32 / vector_size as u32),
            vector_size,
            BufferArg::from_raw_parts(input_handle, input.len()),
            BufferArg::from_raw_parts(output_a_handle.clone(), input.len()),
            BufferArg::from_raw_parts(output_b_handle.clone(), input.len()),
        )
    };

    let bytes = client.read_one(output_a_handle).unwrap();
    let output_a = f32::from_bytes(&bytes).to_vec();

    println!(
        "Executed normalize with runtime {:?} => {output_a:?}",
        client.name()
    );

    let bytes = client.read_one(output_b_handle).unwrap();
    let output_b = f32::from_bytes(&bytes).to_vec();

    println!(
        "Executed normalize using magnitude with runtime {:?} => {output_b:?}",
        client.name()
    );

    [output_a, output_b]
}
