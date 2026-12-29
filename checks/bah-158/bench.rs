include!("stats.rs");
#[cfg(not(test))]
mod gpu {
    use super::stats;
    use std::{
        ffi::c_void,
        ptr::null_mut,
        time::{Duration, Instant},
    };
    type Handle = *mut c_void;
    type P = *mut f32;
    const N: i32 = 33;
    const L: i32 = N * N;
    const BYTES: usize = L as usize * 4;
    extern "C" {
        fn cudaRuntimeGetVersion(version: *mut i32) -> i32;
        fn cudaDriverGetVersion(version: *mut i32) -> i32;
        fn cudaMalloc(p: *mut P, size: usize) -> i32;
        fn cudaFree(p: P) -> i32;
        fn cudaMemcpy(dst: *mut c_void, src: *const c_void, size: usize, kind: i32) -> i32;
        fn cudaDeviceSynchronize() -> i32;
        fn cudaMemGetInfo(free: *mut usize, total: *mut usize) -> i32;
        fn cublasCreate_v2(handle: *mut Handle) -> i32;
        fn cublasDestroy_v2(h: Handle) -> i32;
        fn cublasGetVersion_v2(h: Handle, v: *mut i32) -> i32;
        fn cublasSgemm_v2(
            h: Handle,
            ta: i32,
            tb: i32,
            m: i32,
            n: i32,
            k: i32,
            a: *const f32,
            x: P,
            ldx: i32,
            y: P,
            ldy: i32,
            b: *const f32,
            z: P,
            ldz: i32,
        ) -> i32;
        fn cublasSdot_v2(h: Handle, n: i32, x: P, ix: i32, y: P, iy: i32, r: *mut f32) -> i32;
        fn cublasSaxpy_v2(h: Handle, n: i32, a: *const f32, x: P, ix: i32, y: P, iy: i32) -> i32;
    }
    fn ok(status: i32) {
        assert_eq!(status, 0);
    }
    fn batch(label: &str, mut op: impl FnMut()) {
        for _ in 0..3 {
            op();
        }
        let measure = |op: &mut dyn FnMut()| {
            let start = Instant::now();
            for _ in 0..64 {
                op();
            }
            start.elapsed().as_nanos() as u64
        };
        let samples = std::array::from_fn(|_| measure(&mut op));
        let (median, mad, limit) = stats(samples);
        let start = Instant::now();
        measure(&mut op);
        std::thread::sleep(Duration::from_nanos(limit + 1));
        let slow = start.elapsed().as_nanos();
        assert!(slow > limit as u128);
        println!("{label} batch_ns={samples:?} median_ns={median} mad_ns={mad} limit_ns={limit} slow_control_ns={slow}");
    }
    pub fn run() {
        // SAFETY: CUDA 12 LP64 ABI with default host scalar pointer mode. All
        // device arrays hold L f32 elements. Inputs live until synchronous copy
        // completion. Every batch uses the default stream and waits for completion.
        unsafe {
            let cold = Instant::now();
            let (mut runtime, mut driver) = (0, 0);
            ok(cudaRuntimeGetVersion(&mut runtime));
            ok(cudaDriverGetVersion(&mut driver));
            println!("runtime={runtime} driver_api={driver}");
            assert_eq!(runtime / 1000, 12);
            let mut h = null_mut();
            ok(cublasCreate_v2(&mut h));
            let mut version = 0;
            ok(cublasGetVersion_v2(h, &mut version));
            println!(
                "cuBLAS={version} f32 33x33 warmup=3 batch=64 peak_explicit_bytes={}",
                BYTES * 5
            );
            let mut buffers: [P; 5] = [null_mut(); 5];
            for b in &mut buffers {
                ok(cudaMalloc(b, BYTES));
            }
            ok(cudaDeviceSynchronize());
            println!(
                "cold_init_ns={} sync=cudaDeviceSynchronize",
                cold.elapsed().as_nanos()
            );
            let [a, b, y, one, g] = buffers;
            let inputs: [Vec<f32>; 3] = [5, 7, 1].map(|modulus| {
                (0..L)
                    .map(|i| {
                        if modulus == 1 {
                            1.
                        } else {
                            (i % modulus) as f32 / 8.
                        }
                    })
                    .collect()
            });
            let upload = || {
                for (dst, src) in [a, b, one].into_iter().zip(&inputs) {
                    ok(cudaMemcpy(dst.cast(), src.as_ptr().cast(), BYTES, 1));
                }
                ok(cudaDeviceSynchronize());
            };
            batch("upload", upload);
            let mat = || ok(cublasSgemm_v2(h, 0, 0, N, N, N, &1., b, N, a, N, &0., y, N));
            batch("matmul", || {
                mat();
                ok(cudaDeviceSynchronize());
            });
            let mut cpu = vec![0f32; L as usize];
            batch("download", || {
                ok(cudaMemcpy(cpu.as_mut_ptr().cast(), y.cast(), BYTES, 2));
                ok(cudaDeviceSynchronize());
            });
            let close = |a: f32, b: f32| {
                assert!(a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-5 + 1e-5 * b.abs())
            };
            for (i, &v) in cpu.iter().enumerate() {
                let n = N as usize;
                close(
                    v,
                    (0..n)
                        .map(|j| inputs[0][i / n * n + j] * inputs[1][j * n + i % n])
                        .sum(),
                );
            }
            let dot = |x| {
                let mut r = 0.;
                ok(cublasSdot_v2(h, L, y, 1, x, 1, &mut r));
                ok(cudaDeviceSynchronize());
                r
            };
            let mut sum = 0.;
            batch("reduce", || sum = dot(one));
            close(sum, cpu.iter().sum());
            let mut weight = 0.;
            let train = |weight: &mut f32| {
                mat();
                ok(cudaMemcpy(g.cast(), y.cast(), BYTES, 3));
                ok(cublasSaxpy_v2(h, L, &-2., one, 1, g, 1));
                *weight = 0.5 - 0.01 * dot(g) / L as f32;
            };
            batch("train", || train(&mut weight));
            let isolated = weight;
            batch("end_to_end", || {
                upload();
                train(&mut weight);
            });
            close(isolated, weight);
            close(
                weight,
                0.5 - 0.01 * cpu.iter().map(|v| v * (v - 2.)).sum::<f32>() / L as f32,
            );
            let (mut free, mut total) = (0, 0);
            ok(cudaMemGetInfo(&mut free, &mut total));
            println!("device_used_after_training_bytes={}", total - free);
            ok(cublasDestroy_v2(h));
            for p in buffers {
                ok(cudaFree(p));
            }
            println!("validated_and_released=1");
        }
    }
}
#[cfg(not(test))]
fn main() {
    gpu::run()
}
