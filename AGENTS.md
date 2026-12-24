# Veyra development

- Veyra 0.0.2 is a Rust compiler and Rust native backend. Do not add Python,
  C++, a C implementation, external proof services, or LLM-based verification.
- Read docs/language.md and docs/model-guide.md before writing Veyra syntax.
- Use the existing checkout; each cloud task is already isolated.
- Build with ./dev build --offline and test with ./dev test --offline. ./dev
  activates the existing workspace-local Rust tools without changing profiles.
- Preserve full finite proof domains, failure on exhaustion/traps, and purity.
  Never replace proofs with sampling or mark unsupported cases as verified.
- Keep hosted and freestanding backend tests. Do not claim kernel readiness or
  general correctness from finite checks. Document changes to semantics/limits.
- Keep Cargo.toml, Cargo.lock, CLI and documentation version labels consistent.
  Follow docs/releases.md for candidates. No released baseline exists yet.
