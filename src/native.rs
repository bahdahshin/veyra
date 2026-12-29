use super::*;

pub(super) fn execute(
    _program: &Program,
    _mode: Mode,
    _command: &str,
    _output: Option<&Path>,
    _optimized: bool,
) -> Result<u8, String> {
    Err("LLVM backend not available in this build".into())
}
