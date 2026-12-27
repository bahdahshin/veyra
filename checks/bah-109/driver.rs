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
            check(cuMemcpyDtoH_v2(host.as_mut_ptr().cast(), device, bytes))?;
            let status = cuCtxDestroy_v2(context_guard.0);
            std::mem::forget(context_guard);
            check(status)?;
            eprintln!("{name} transferred {bytes} bytes each way, synchronized and destroyed context");
        }
        if &host[..input.len()] != input {
            return Err("input modified".into());
        }
        if host[end..].iter().any(|&word| word != 0xa5b61fde) {
            return Err("inactive tail modified".into());
        }
        host.truncate(end);
        Ok(host.split_off(input.len()))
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
