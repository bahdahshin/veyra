//! Native backend driver. Only verified Veyra input reaches this module.
use super::*;
use std::io::Read;
const VERSION_LLVM: &str = "19.1.7";

fn tool(name: &str) -> Result<Command, String> {
    let path = env::var_os("VEYRA_LLVM_BIN")
        .map(|dir| PathBuf::from(dir).join(name))
        .unwrap_or_else(|| PathBuf::from(format!("{name}-19")));
    let mut cmd = Command::new(&path);
    let v = cmd.arg("--version").output().map_err(|e| {
        format!(
            "cannot run {}: {e}. Set VEYRA_LLVM_BIN to LLVM {VERSION_LLVM} bin directory",
            path.display()
        )
    })?;
    if !v.status.success()
        || !String::from_utf8_lossy(&v.stdout)
            .split_whitespace()
            .any(|s| s == VERSION_LLVM)
    {
        return Err(format!("{name} requires LLVM {VERSION_LLVM}"));
    }
    Ok(Command::new(path))
}
fn phase(cmd: &mut Command, label: &str) -> Result<(), String> {
    use std::process::Stdio;
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{label}: {e}"))?;
    let mut log = Vec::new();
    let mut stderr = child.stderr.take().unwrap();
    let capture = stderr
        .by_ref()
        .take(16384)
        .read_to_end(&mut log)
        .and_then(|_| std::io::copy(&mut stderr, &mut std::io::sink()));
    let status = child.wait().map_err(|e| e.to_string())?;
    capture.map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!(
            "{label} failed ({status}): {}",
            String::from_utf8_lossy(&log)
        ));
    }
    Ok(())
}
fn assemble(
    dir: &Path,
    ir: String,
    mode: Mode,
    optimized: bool,
    ir_only: bool,
) -> Result<PathBuf, String> {
    let input = dir.join("program.ll");
    let bc = dir.join("initial.bc");
    let checked = dir.join("verified.bc");
    let obj = dir.join("program.o");
    fs::write(&input, ir).map_err(|e| e.to_string())?;
    phase(
        tool("llvm-as")?.arg(&input).arg("-o").arg(&bc),
        "LLVM assembly",
    )?;
    phase(
        tool("opt")?
            .arg("-passes=verify")
            .arg("-disable-output")
            .arg(&bc),
        "LLVM input verification",
    )?;
    if ir_only {
        return Ok(input);
    }
    phase(
        tool("opt")?
            .arg(if optimized {
                "-passes=default<O2>,verify"
            } else {
                "-passes=default<O0>,verify"
            })
            .arg(&bc)
            .arg("-o")
            .arg(&checked),
        "LLVM optimization and verification",
    )?;
    phase(
        tool("llc")?
            .args([
                "-filetype=obj",
                "-mcpu=x86-64",
                if optimized { "-O2" } else { "-O0" },
                if mode == Mode::Hosted {
                    "-relocation-model=pic"
                } else {
                    "-relocation-model=static"
                },
            ])
            .arg(&checked)
            .arg("-o")
            .arg(&obj),
        "LLVM object emission",
    )?;
    Ok(obj)
}
mod ir;
use ir::lower;
pub(super) fn execute(
    program: &Program,
    mode: Mode,
    command: &str,
    output: Option<&Path>,
    optimized: bool,
) -> Result<u8, String> {
    let ir = lower(program, mode)?;
    let dir = Temporary::new().map_err(|e| e.to_string())?;
    let file = assemble(&dir.0, ir, mode, optimized, command == "emit-llvm")?;
    if command == "object" {
        let imports = Command::new("nm")
            .args(["-u", "-P"])
            .arg(&file)
            .output()
            .map_err(|e| format!("object symbol audit: {e}"))?;
        if !imports.status.success()
            || String::from_utf8_lossy(&imports.stdout)
                .lines()
                .any(|s| s.split_whitespace().next() != Some("veyra_trap"))
        {
            return Err(format!(
                "unexpected freestanding imports: {}",
                String::from_utf8_lossy(&imports.stdout)
            ));
        }
        publish_to(&file, output.unwrap())?;
        return Ok(0);
    }
    if command == "emit-llvm" {
        publish_to(&file, output.unwrap())?;
        return Ok(0);
    }
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return Err("LLVM hosted builds require Linux x86-64".into());
    }
    let exe = dir.0.join("program");
    phase(
        Command::new("cc").arg("-pie").arg(file).arg("-o").arg(&exe),
        "hosted link",
    )?;
    if let Some(out) = output {
        publish_to(&exe, out)?
    } else {
        let status = Command::new(exe).status().map_err(|e| e.to_string())?;
        return Ok(status.code().unwrap_or(1).clamp(0, 255) as u8);
    }
    Ok(0)
}

#[test]
#[ignore = "requires LLVM 19.1.7"]
fn toolchain() {
    let dir = Temporary::new().unwrap();
    for (mode, target) in [
        (Mode::Hosted, "x86_64-unknown-linux-gnu"),
        (Mode::Freestanding, "x86_64-unknown-none"),
    ] {
        for level in [false, true] {
            let ir = format!("target triple = \"{target}\"\ndefine i32 @f() {{ ret i32 42 }}");
            let obj = assemble(&dir.0, ir, mode, level, false).unwrap();
            assert!(fs::read(obj).unwrap().starts_with(b"\x7fELF"));
        }
    }
    assert!(assemble(&dir.0, "invalid".into(), Mode::Hosted, false, false).is_err());
}
