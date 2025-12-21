#![no_main]

use libfuzzer_sys::fuzz_target;

// Fuzz FFI boundary for particle filter operations
fuzz_target!(|data: &[u8]| {
    // Skip if data is too small
    if data.len() < 12 {
        return;
    }

    // Extract parameters from fuzz input
    let num_particles = ((data[0] as usize % 128) + 10).min(1000); // 10-1000 particles
    let state_dim = ((data[1] % 6) + 2) as usize; // 2-8 dimensions
    let meas_dim = ((data[2] % 4) + 1) as usize;  // 1-5 dimensions

    // Ensure we have enough data
    let required_size = 3 + num_particles * state_dim * 8 + num_particles * 8 + meas_dim * 8;
    if data.len() < required_size {
        return;
    }

    let mut offset = 3;

    // Extract particle states
    let mut particles = Vec::with_capacity(num_particles);
    for _ in 0..num_particles {
        let mut particle = Vec::with_capacity(state_dim);
        for _ in 0..state_dim {
            if offset + 8 <= data.len() {
                let bytes: [u8; 8] = data[offset..offset + 8].try_into().unwrap();
                let value = f64::from_le_bytes(bytes);

                if value.is_finite() {
                    particle.push(value.clamp(-1e6, 1e6));
                } else {
                    particle.push(0.0);
                }
                offset += 8;
            }
        }
        particles.push(particle);
    }

    // Extract particle weights
    let mut weights = Vec::with_capacity(num_particles);
    for _ in 0..num_particles {
        if offset + 8 <= data.len() {
            let bytes: [u8; 8] = data[offset..offset + 8].try_into().unwrap();
            let value = f64::from_le_bytes(bytes);

            // Weights must be positive
            if value.is_finite() && value > 0.0 {
                weights.push(value.abs().min(1e6));
            } else {
                weights.push(1.0);
            }
            offset += 8;
        }
    }

    // Normalize weights
    let weight_sum: f64 = weights.iter().sum();
    if weight_sum > 0.0 && weight_sum.is_finite() {
        for w in &mut weights {
            *w /= weight_sum;
        }
    } else {
        // Uniform weights
        let uniform_weight = 1.0 / num_particles as f64;
        for w in &mut weights {
            *w = uniform_weight;
        }
    }

    // Extract measurement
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
    // Example fuzzing logic (to be implemented with actual FFI bindings):
    // let _ = unsafe {
    //     let pf = ffi::create_particle_filter(num_particles);
    //     if !pf.is_null() {
    //         for (p, w) in particles.iter().zip(weights.iter()) {
    //             ffi::add_particle(pf, p.as_ptr(), *w);
    //         }
    //         let _ = ffi::particle_filter_predict(pf, 1.0);
    //         let _ = ffi::particle_filter_update(pf, measurement.as_ptr(), meas_dim);
    //         ffi::free_particle_filter(pf);
    //     }
    // };

    // For now, just ensure data processing doesn't panic
    let _ = particles.iter().flatten().sum::<f64>();
    let _ = weights.iter().sum::<f64>();
    let _ = measurement.iter().sum::<f64>();
});
