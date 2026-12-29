use veyra::{Kind, Program, Type};
fn admits(src: &str) -> bool {
    let Ok(p) = Program::load(src) else {
        return false;
    };
    let mut functions = p.defs.iter().filter(|d| !d.proof);
    let Some(d) = functions.next() else {
        return false;
    };
    let [(x, Type::U32), (y, Type::U32)] = d.params.as_slice() else {
        return false;
    };
    let Kind::Binary(op, l, r) = &d.body.kind else {
        return false;
    };
    functions.next().is_none()
        && d.name == "add"
        && op == "+"
        && matches!(&l.kind,Kind::Name(n) if n==x)
        && matches!(&r.kind,Kind::Name(n) if n==y)
}
#[test]
fn restricted_lowering() {
    let src = include_str!("add.vy");
    assert!(admits(src));
    assert!(!admits(&src.replace("x + y", "x + x")));
    assert!(!admits(&src.replace("x + y", "x - y")));
    assert!(!admits(&src.replace("== 0u32", "== 1u32")));
}
fn audit(name: &str, input: &[u32], output: &[u32]) -> Result<(), String> {
    let mut first = None;
    let mut max = 0f64;
    let mut expected = vec![];
    match (name, input.len(), output.len()) {
        ("add", 262, 131) => {
            for (i, &word) in output.iter().enumerate() {
                let want = input[i].wrapping_add(input[i + 131]);
                expected.push(want);
                max = max.max(word.abs_diff(want) as f64);
                if word != want {
                    first.get_or_insert(i);
                }
            }
        }
        ("linear", 21, 15) => {
            let x = |i: usize| f32::from_bits(input[i]);
            for (i, &word) in output.iter().enumerate() {
                let (r, c) = (i / 5, i % 5);
                let z = x(2 * r) * x(6 + c) + x(2 * r + 1) * x(11 + c) + x(16 + c);
                let want = z.max(0.);
                expected.push(want.to_bits());
                let got = f32::from_bits(word);
                let err = (got - want).abs();
                let finite = z.is_finite() && got.is_finite();
                max = if finite {
                    max.max(err as f64)
                } else {
                    f64::INFINITY
                };
                if !finite || err > 1e-5 + 1e-5 * want.abs() {
                    first.get_or_insert(i);
                }
            }
        }
        _ => return Err("unsupported kernel or shape".into()),
    }
    eprintln!("kernel=vy_{name} input_words={input:?} expected_words={expected:?} actual_words={output:?} max_error={max} first_mismatch={first:?}");
    if let Some(i) = first {
        return Err(format!("{name} mismatch at {i}"));
    }
    Ok(())
}
#[test]
fn lane_audit() {
    let input = [u32::MAX; 262];
    let mut out = [u32::MAX - 1; 131];
    assert!(audit("add", &input, &out).is_ok());
    out[130] = 1;
    assert_eq!(
        audit("add", &input, &out).unwrap_err(),
        "add mismatch at 130"
    );
    assert!(audit("add", &[1, 2], &[3]).is_err());
    assert!(audit("linear", &[0; 21], &[f32::NAN.to_bits(); 15]).is_err());
    assert!(audit("linear", &[0; 21], &[f32::INFINITY.to_bits(); 15]).is_err());
    assert!(audit("linear", &[0; 21], &[1e-5f32.to_bits(); 15]).is_ok());
}
#[cfg(not(test))]
mod cuda {
    use std::{
        ffi::{c_void, CStr, CString},
        ptr::null_mut,
    };
    type Handle = *mut c_void;
    extern "C" {
        fn cuInit(flags: u32) -> i32;
        fn cuDeviceGet(d: *mut i32, ordinal: i32) -> i32;
        fn cuDeviceGetName(name: *mut i8, len: i32, dev: i32) -> i32;
        fn cuCtxCreate_v2(c: *mut Handle, flags: u32, dev: i32) -> i32;
        fn cuCtxDestroy_v2(c: Handle) -> i32;
        fn cuModuleLoadData(m: *mut Handle, source: *const c_void) -> i32;
        fn cuModuleGetFunction(f: *mut Handle, m: Handle, name: *const i8) -> i32;
        fn cuMemAlloc_v2(p: *mut u64, size: usize) -> i32;
        fn cuMemcpyHtoD_v2(dst: u64, src: *const c_void, size: usize) -> i32;
        fn cuMemcpyDtoH_v2(dst: *mut c_void, src: u64, size: usize) -> i32;
        fn cuLaunchKernel(
            f: Handle,
            gx: u32,
            gy: u32,
            gz: u32,
            bx: u32,
            by: u32,
            bz: u32,
            shared: u32,
            stream: Handle,
            args: *mut Handle,
            extra: *mut Handle,
        ) -> i32;
        fn cuCtxSynchronize() -> i32;
    }
    struct Context(Handle);
    impl Drop for Context {
        fn drop(&mut self) {
            unsafe {
                cuCtxDestroy_v2(self.0);
            }
        }
    }
    fn check(status: i32) -> Result<(), String> {
        if status == 0 {
            Ok(())
        } else {
            Err(format!("CUDA error {status}"))
        }
    }
    pub fn execute(name: &str, input: &[u32]) -> Result<Vec<u32>, String> {
        let (blocks, output) = match (name, input.len()) {
            ("add", 262) => (3, 131),
            ("linear", 21) => (1, 15),
            _ => return Err("unsupported shape".into()),
        };
        eprintln!("launch=vy_{name} blocks={blocks} block_size=64 stream=default guard_words=64");
        let mut host = input.to_vec();
        let end = input.len() + output;
        host.resize(end, 0x7fc00000);
        host.resize(end + 64, 0xa5b61fde);
        let bytes = host.len() * 4;
        let ptx = CString::new(include_str!("device.ptx")).unwrap();
        let symbol = CString::new(format!("vy_{name}")).unwrap();
        // SAFETY: Driver ABI on 64-bit Linux. All out-pointers are live through
        // their calls. Fixed shapes above bound the PTX offsets and launch.
        // A private context owns the module and device allocation until drop.
        unsafe {
            let (mut dev, mut context, mut module, mut f, mut device) =
                (0, null_mut(), null_mut(), null_mut(), 0u64);
            check(cuInit(0))?;
            check(cuDeviceGet(&mut dev, 0))?;
            let mut label = [0i8; 256];
            check(cuDeviceGetName(label.as_mut_ptr(), 255, dev))?;
            eprintln!(
                "CUDA device 0: {:?}, kernel {name}",
                CStr::from_ptr(label.as_ptr())
            );
            check(cuCtxCreate_v2(&mut context, 0, dev))?;
            let context_guard = Context(context);
            let result = (|| -> Result<(), String> {
                check(cuModuleLoadData(&mut module, ptx.as_ptr().cast()))?;
                check(cuModuleGetFunction(&mut f, module, symbol.as_ptr()))?;
                check(cuMemAlloc_v2(&mut device, bytes))?;
                check(cuMemcpyHtoD_v2(device, host.as_ptr().cast(), bytes))?;
                let mut args = [std::ptr::addr_of_mut!(device).cast()];
                check(cuLaunchKernel(
                    f,
                    blocks,
                    1,
                    1,
                    64,
                    1,
                    1,
                    0,
                    null_mut(),
                    args.as_mut_ptr(),
                    null_mut(),
                ))?;
                check(cuCtxSynchronize())?;
                if std::env::var_os("VEYRA_TEST_CUDA_SYNC_FAILURE").is_some() {
                    return Err("injected sync failure".into());
                }
                check(cuMemcpyDtoH_v2(host.as_mut_ptr().cast(), device, bytes))?;
                Ok(())
            })();
            let status = cuCtxDestroy_v2(context_guard.0);
            std::mem::forget(context_guard);
            check(status).map_err(|err| format!("destroy failed: {err}, operation={result:?}"))?;
            if result.is_err() {
                eprintln!("destroyed context after failure");
            }
            result?;
            eprintln!(
                "{name} transferred {bytes} bytes each way, synchronized and destroyed context"
            );
        }
        if &host[..input.len()] != input {
            return Err("input modified".into());
        }
        if host[end..].iter().any(|&word| word != 0xa5b61fde) {
            return Err("inactive tail modified".into());
        }
        host.truncate(end);
        let observed = host.split_off(input.len());
        super::audit(name, input, &observed)?;
        Ok(observed)
    }
}
#[cfg(not(test))]
fn main() -> Result<(), String> {
    if !admits(include_str!("add.vy")) {
        return Err("unsupported scalar source".into());
    }
    let x: Vec<u32> = (0..262).map(|i| u32::MAX - i).collect();
    let actual = cuda::execute("add", &x)?;
    for i in 0..131 {
        assert_eq!(actual[i], x[i].wrapping_add(x[i + 131]));
    }
    let data: Vec<f32> = (0..21).map(|i| (i % 7) as f32 - 3.).collect();
    let bits: Vec<_> = data.iter().map(|v| v.to_bits()).collect();
    let actual = cuda::execute("linear", &bits)?;
    for i in 0..15 {
        let (row, col) = (i / 5, i % 5);
        let value =
            data[2 * row] * data[6 + col] + data[2 * row + 1] * data[11 + col] + data[16 + col];
        assert_eq!(f32::from_bits(actual[i]), value.max(0.));
    }
    Ok(())
}
