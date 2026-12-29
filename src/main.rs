mod diagnostics;
mod evidence;
mod native;
mod proof_feedback;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicU64, Ordering};
use veyra::{
    backend::{self, Mode},
    Program, VERSION,
};

fn usage() -> String {
    format!("Veyra {VERSION}\nUsage: veyra --version\n       veyra check FILE [--proof-json]\n       veyra check FILE --json [--hosted|--freestanding]\n       veyra certify FILE -o NEW_CERTIFICATE\n       veyra replay FILE CERTIFICATE\n       veyra run FILE [--backend rust|llvm] [-O0|-O2]\n       veyra emit-llvm FILE -o IR [--freestanding]\n       veyra eval FILE  (pure reference evaluator; not the normal runtime)\n       veyra build FILE -o EXECUTABLE [--backend rust|llvm] [-O0|-O2]\n       veyra object FILE -o OBJECT [--backend rust|llvm] [-O0|-O2]\n       veyra emit-rust FILE -o SOURCE [--freestanding]\nVeyra programs are typechecked and verified before output.\nExperimental: veyra dense FILE (CPU tensor data only, no proofs)\nobject emits no_std native code; supply veyra_trap when embedding.\n")
}
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temporary(PathBuf);
impl Temporary {
    fn new() -> std::io::Result<Self> {
        for _ in 0..100 {
            let p = env::temp_dir().join(format!(
                "veyra-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let mut directory = fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                directory.mode(0o700);
            }
            match directory.create(&p) {
                Ok(()) => return Ok(Self(p)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "unable to create temporary directory",
        ))
    }
}
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn compiler() -> std::ffi::OsString {
    env::var_os("VEYRA_RUSTC").unwrap_or_else(|| "rustc".into())
}
struct Emission {
    mode: Mode,
    code: String,
}
impl Emission {
    fn generate(program: &Program, mode: Mode) -> Result<Self, String> {
        let code = backend::emit(program, mode).map_err(|e| e.to_string())?;
        Ok(Self { mode, code })
    }
}
fn compile(emission: Emission, output: &Path) -> Result<(), String> {
    let object = emission.mode == Mode::Freestanding;
    let temp = Temporary::new().map_err(|e| e.to_string())?;
    let input = temp.0.join("program.rs");
    fs::write(&input, emission.code).map_err(|e| e.to_string())?;
    // Windows linkers can append .exe to an extensionless output path.
    // Use the host extension internally, preserving the caller's exact -o path.
    let built = temp.0.join("program").with_extension(if object {
        "o"
    } else {
        env::consts::EXE_EXTENSION
    });
    let mut command = Command::new(compiler());
    command.args([
        "--edition=2021",
        "--crate-name=veyra_program",
        "-C",
        "opt-level=2",
        "-C",
        "panic=abort",
        "-C",
        "overflow-checks=off",
        "-C",
        "debug-assertions=off",
    ]);
    if object {
        command.args([
            "--crate-type=lib",
            "--emit=obj",
            "-C",
            "relocation-model=static",
            "-C",
            "no-redzone=yes",
        ]);
    }
    let result=command.arg(&input).arg("-o").arg(&built).output().map_err(|e|format!("required Rust compiler unavailable: {e}\nhelp: put rustc on PATH or set VEYRA_RUSTC to its executable; no install is attempted"))?;
    if !result.status.success() {
        return Err(format!(
            "native code generation failed (not a successful verification result):\n{}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    publish_to(&built, output)
}
fn publish_to(built: &Path, output: &Path) -> Result<(), String> {
    // Publish only a successful build, staging in the output directory for atomic rename.
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let stage = parent.join(format!(
        ".veyra-output-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    publish(built, &stage, output, std::thread::sleep)
        .map_err(|e| format!("cannot publish output: {e}"))
}

fn publish(
    built: &Path,
    stage: &Path,
    output: &Path,
    mut wait: impl FnMut(std::time::Duration),
) -> std::io::Result<()> {
    // Only clean up a stage that this invocation successfully created.
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(stage)?;
    let result = (|| {
        f.write_all(&fs::read(built)?)?;
        f.set_permissions(fs::metadata(built)?.permissions())?;
        drop(f);
        // Windows can briefly keep a just-exited executable locked.
        // Retry only access denied and sharing violations, never unlinking output.
        if cfg!(windows) {
            for delay_ms in [10, 20, 40, 80, 160] {
                match fs::rename(stage, output) {
                    Err(e) if matches!(e.raw_os_error(), Some(5 | 32)) => {
                        wait(std::time::Duration::from_millis(delay_ms));
                    }
                    result => return result,
                }
            }
        }
        fs::rename(stage, output)
    })();
    if result.is_err() {
        let _ = fs::remove_file(stage);
    }
    result
}

fn same_file(input: &Path, output: &Path) -> bool {
    if let (Ok(a), Ok(b)) = (fs::canonicalize(input), fs::canonicalize(output)) {
        if a == b {
            return true;
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(a), Ok(b)) = (fs::metadata(input), fs::metadata(output)) {
            if a.dev() == b.dev() && a.ino() == b.ino() {
                return true;
            }
        }
    }
    false
}
fn diagnostic(source_path: &Path, source: &str, e: veyra::Diagnostic) -> String {
    let line = source
        .lines()
        .nth(e.token.line.saturating_sub(1))
        .unwrap_or("");
    format!(
        "{}:{}:{}: error: {}\n  |\n{:>3} | {}\n  | {}^\nhelp: {}",
        source_path.display(),
        e.token.line,
        e.token.column,
        e.message,
        e.token.line,
        line,
        " ".repeat(e.token.column.saturating_sub(1)),
        e.help
    )
}
fn proof_command(
    replay: bool,
    source_path: &Path,
    source: &str,
    certificate: &str,
) -> Result<u8, String> {
    if replay {
        let file = fs::File::open(certificate).map_err(|e| format!("{certificate}: {e}"))?;
        let count = evidence::replay(source_path, source, std::io::BufReader::new(file))?;
        println!(
            "Replayed {count} cases with the finite proof kernel. Shared frontend, no user axioms."
        );
    } else {
        let program = Program::load(source).map_err(|e| diagnostic(source_path, source, e))?;
        if program.reports.is_empty() {
            return Err("no proof declarations to certify".to_string());
        }
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(certificate)
            .map_err(|e| format!("{certificate}: {e}"))?;
        evidence::certify(source, &program, std::io::BufWriter::new(file))?;
    }
    Ok(0)
}
mod tensor;
fn run() -> Result<u8, String> {
    let args = env::args_os()
        .skip(1)
        .enumerate()
        .map(|(index, arg)| {
            arg.into_string()
                .map_err(|_| format!("argument {} is not valid Unicode", index + 1))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if args == ["--version"] {
        println!("Veyra {VERSION}");
        return Ok(0);
    }
    if args.is_empty() || args == ["--help"] || args == ["-h"] {
        print!("{}", usage());
        println!("Optional: veyra check FILE --replay-cache DIR");
        return Ok(0);
    }
    if args.len() < 2 {
        return Err(usage());
    }
    let command = &args[0];
    if command == "dense" {
        if args.len() != 2 {
            return Err("usage: veyra dense FILE".into());
        }
        let source = fs::read_to_string(&args[1]).map_err(|e| e.to_string())?;
        let output = tensor::lower(&source).map_err(|e| format!("{}: {e}", args[1]))?;
        std::io::stdout()
            .write_all(output.as_bytes())
            .map_err(|e| e.to_string())?;
        return Ok(0);
    }
    let source_path = Path::new(&args[1]);
    if command == "check" && args.get(2).map(String::as_str) == Some("--json") {
        let mode = match &args[3..] {
            [] => None,
            [option] if option == "--hosted" => Some(Mode::Hosted),
            [option] if option == "--freestanding" => Some(Mode::Freestanding),
            _ => return Err(usage()),
        };
        let source = fs::read_to_string(source_path)
            .map_err(|e| format!("{}: {e}", source_path.display()))?;
        return Ok(diagnostics::check(source_path, &source, mode));
    }
    if command == "check" && args[2..] == ["--proof-json"] {
        let source = fs::read_to_string(source_path)
            .map_err(|e| format!("{}: {e}", source_path.display()))?;
        return proof_feedback::check(source_path, &source);
    }
    if command == "check" && args.len() == 4 && args[2] == "--replay-cache" {
        let source = fs::read_to_string(source_path).map_err(|e| e.to_string())?;
        return proof_feedback::cached(source_path, &source, Path::new(&args[3]));
    }
    if matches!(command.as_str(), "certify" | "replay") {
        let certificate = match args.as_slice() {
            [cmd, _, flag, file] if cmd == "certify" && flag == "-o" => file.clone(),
            [cmd, _, file] if cmd == "replay" => file.clone(),
            _ => return Err(usage()),
        };
        let source = fs::read_to_string(source_path)
            .map_err(|e| format!("{}: {e}", source_path.display()))?;
        let replay = command == "replay";
        return proof_command(replay, source_path, &source, &certificate);
    }
    let mut output = None;
    let mut free = false;
    let mut backend_name = None;
    let mut level = None;
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--backend"
                if i + 1 < args.len()
                    && backend_name.is_none()
                    && matches!(command.as_str(), "run" | "build" | "object") =>
            {
                backend_name = Some(match args[i + 1].as_str() {
                    "llvm" => true,
                    "rust" => false,
                    _ => return Err("expected llvm or rust backend".into()),
                });
                i += 2;
            }
            "-O0" | "-O2" if level.is_none() => {
                level = Some(args[i] == "-O2");
                i += 1;
            }
            "-o" | "--output" if i + 1 < args.len() => {
                if output.is_some() {
                    return Err("output supplied twice".into());
                }
                output = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--freestanding" if !free || command == "emit-rust" => {
                free = true;
                i += 1;
            }
            _ => {
                return Err(format!(
                    "unknown or incomplete option '{}'\n{}",
                    args[i],
                    usage()
                ))
            }
        }
    }
    if !matches!(
        command.as_str(),
        "check" | "run" | "eval" | "build" | "object" | "emit-rust" | "emit-llvm"
    ) {
        return Err(usage());
    }
    if level.is_some() && backend_name != Some(true) {
        return Err("optimization flags require --backend llvm".into());
    }
    let needs_output = matches!(
        command.as_str(),
        "build" | "object" | "emit-rust" | "emit-llvm"
    );
    if needs_output != output.is_some()
        || free && !matches!(command.as_str(), "emit-rust" | "emit-llvm")
    {
        return Err(usage());
    }
    if let Some(out) = &output {
        if same_file(source_path, out) {
            return Err("output must not overwrite source (including aliases/hard links)".into());
        }
    }
    let source =
        fs::read_to_string(source_path).map_err(|e| format!("{}: {e}", source_path.display()))?;
    let program = Program::load(&source).map_err(|e| diagnostic(source_path, &source, e))?;
    if backend_name == Some(true) || command == "emit-llvm" {
        let mode = if free || command == "object" {
            Mode::Freestanding
        } else {
            Mode::Hosted
        };
        backend::validate(&program, mode).map_err(|e| diagnostic(source_path, &source, e))?;
        return native::execute(
            &program,
            mode,
            command,
            output.as_deref(),
            level.unwrap_or(false),
        );
    }
    match command.as_str() {
        "check" => {
            println!(
                "Veyra {VERSION}; {} functions typechecked (not automatically verified)",
                program.defs.iter().filter(|d| !d.proof).count()
            );
            if program.reports.is_empty() {
                println!("No proof declarations; no functional correctness claims.");
            } else {
                for r in &program.reports {
                    println!("{r}");
                }
            }
            println!("Trusted: Rust frontend, exhaustive evaluator, Rust toolchain and platform. Native compiler correctness is assumed.");
        }
        "eval" => {
            std::io::stdout()
                .write_all(&program.reference_output().map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        }
        "run" => {
            let emission = Emission::generate(&program, Mode::Hosted)?;
            let temp = Temporary::new().map_err(|e| e.to_string())?;
            let bin = temp
                .0
                .join("executable")
                .with_extension(env::consts::EXE_EXTENSION);
            compile(emission, &bin)?;
            let status = Command::new(&bin).status().map_err(|e| e.to_string())?;
            return Ok(status.code().unwrap_or(1).clamp(0, 255) as u8);
        }
        _ => {
            let mode = if command == "object" || free {
                Mode::Freestanding
            } else {
                Mode::Hosted
            };
            let emission = Emission::generate(&program, mode)?;
            let output = output.unwrap();
            if command == "emit-rust" {
                fs::write(output, emission.code).map_err(|e| e.to_string())?;
            } else {
                compile(emission, &output)?;
            }
        }
    }
    Ok(0)
}
fn main() -> ExitCode {
    // Parsing, annotation, replay, emission and destruction all process nested
    // trees. Keep them on one explicitly sized stack, including error paths.
    let result = std::thread::Builder::new()
        .name("veyra".into())
        .stack_size(32 * 1024 * 1024)
        .spawn(run)
        .map_err(|e| format!("cannot start compiler worker: {e}"))
        .and_then(|worker| worker.join().map_err(|_| "compiler worker failed".into()))
        .and_then(|result| result);
    match result {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod publication_tests {
    use super::*;

    fn fixture() -> (Temporary, PathBuf, PathBuf, PathBuf) {
        let dir = Temporary::new().unwrap();
        let built = dir.0.join("built");
        let stage = dir.0.join("stage");
        let output = dir.0.join("output");
        fs::write(&built, b"new").unwrap();
        fs::write(&output, b"old").unwrap();
        (dir, built, stage, output)
    }

    #[test]
    fn stage_collision_preserves_both_files() {
        let (_dir, built, stage, output) = fixture();
        fs::write(&stage, b"unrelated").unwrap();
        let err = publish(&built, &stage, &output, |_| panic!("unexpected retry")).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(stage).unwrap(), b"unrelated");
        assert_eq!(fs::read(output).unwrap(), b"old");
    }

    #[test]
    fn missing_destination_directory_does_not_retry() {
        let (dir, built, stage, _) = fixture();
        let missing = dir.0.join("missing").join("output");
        let err = publish(&built, &stage, &missing, |_| panic!("unexpected retry")).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
        assert!(!stage.try_exists().unwrap());
    }

    #[cfg(windows)]
    fn lock_output(output: &Path) -> fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        // Allow reads, but deny delete sharing so the rename must fail.
        OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(output)
            .unwrap()
    }

    #[cfg(windows)]
    #[test]
    fn persistent_lock_exhausts_retries_and_preserves_output() {
        let (_dir, built, stage, output) = fixture();
        let _lock = lock_output(&output);
        let mut delays = Vec::new();
        let err = publish(&built, &stage, &output, |delay| {
            delays.push(delay.as_millis())
        })
        .unwrap_err();
        assert!(matches!(err.raw_os_error(), Some(5 | 32)));
        assert_eq!(delays, [10, 20, 40, 80, 160]);
        assert_eq!(fs::read(output).unwrap(), b"old");
        assert!(!stage.try_exists().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn transient_lock_retries_then_replaces_output() {
        let (_dir, built, stage, output) = fixture();
        let mut lock = Some(lock_output(&output));
        publish(&built, &stage, &output, |delay| {
            assert_eq!(delay.as_millis(), 10);
            assert_eq!(fs::read(&output).unwrap(), b"old");
            assert_eq!(fs::read(&stage).unwrap(), b"new");
            drop(lock.take().unwrap());
        })
        .unwrap();
        assert!(lock.is_none());
        assert_eq!(fs::read(output).unwrap(), b"new");
        assert!(!stage.try_exists().unwrap());
    }
}
