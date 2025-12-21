#![no_main]

use libfuzzer_sys::fuzz_target;

// Fuzz FFI boundary for Kalman filter operations
fuzz_target!(|data: &[u8]| {
    // Skip if data is too small to be meaningful
    if data.len() < 16 {
        return;
    }

    // Extract dimensions and values from fuzz input
    let state_dim = (data[0] % 8 + 2) as usize; // 2-10 dimensions
    let meas_dim = (data[1] % 4 + 1) as usize;  // 1-5 dimensions

    // Ensure we have enough data
    if data.len() < 2 + state_dim * 8 + meas_dim * 8 {
        return;
    }

    // Extract state vector from fuzz data
    let mut state_vector = Vec::with_capacity(state_dim);
    let mut offset = 2;
    for _ in 0..state_dim {
        if offset + 8 <= data.len() {
            let bytes: [u8; 8] = data[offset..offset + 8].try_into().unwrap();
            let value = f64::from_le_bytes(bytes);

            // Filter out NaN and infinities
            if value.is_finite() {
                state_vector.push(value.clamp(-1e6, 1e6));
            } else {
                state_vector.push(0.0);
            }
            offset += 8;
        }
    }

    // Extract measurement vector
    let mut measurement = Vec::with_capacity(meas_dim);
    for _ in 0..meas_dim {
        if offset + 8 <= data.len() {
            let bytes: [u8; 8] = data[offset..offset + 8].try_into().unwrap();
            let value = f64::from_le_bytes(bytes);

            if value.is_finite() {
                measurement.push(value.clamp(-1e6, 1e6));
            } else {
                measurement.push(0.0);
            }
            offset += 8;
        }
    }

    // Test FFI calls with fuzzed data
    // Note: This is a placeholder - actual FFI calls would be tested here
    // For example:
    // - Create state with fuzzed values
    // - Call predict/update functions
    // - Check for panics, memory issues, etc.

    // Example fuzzing logic (to be implemented with actual FFI bindings):
    // let _ = unsafe {
    //     let state = ffi::create_gaussian_state(state_vector.as_ptr(), state_dim);
    //     if !state.is_null() {
    //         let _ = ffi::kalman_predict(state, 1.0);
    //         ffi::free_state(state);
    //     }
    // };

    // For now, just ensure data processing doesn't panic
    let _ = state_vector.iter().sum::<f64>();
    let _ = measurement.iter().sum::<f64>();
});
