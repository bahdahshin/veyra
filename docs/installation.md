# Installing Veyra

Veyra 0.0.2 ships as source. Choose a reviewed Git commit and record its
SHA alongside the Rust version for reproducible tool selection. The version
label alone does not identify a release. There are no official binary packages,
registry releases or automatic updates. Building locally keeps the compiler
and its native backend on the same host toolchain.

## Host support

| Host | Status | Coverage |
| --- | --- | --- |
| Linux x86-64 GNU (glibc), Ubuntu 24.04 CI | Supported | CLI, hosted executables, freestanding objects and Linux test harness |
| Other Linux architectures or musl | Untested | No compatibility guarantee |
| macOS and Windows, all architectures | Untested | No compatibility guarantee |

Native output targets the host. Cross-compilation and bare-metal execution
are unsupported. A freestanding object still needs an embedding runtime
that supplies `veyra_trap` and any required compiler helpers. Adding a
supported host requires CI for installation, native execution and the
platform's object linking and trap behavior.

## Install from a checkout

Install Git, Ubuntu's `build-essential` and `binutils`, and
[rustup](https://rustup.rs/). From the chosen repository root, use a
fresh user-owned prefix for each revision. The Rust installation needs
network access on first use. Cargo can then build offline.

```sh
rustup toolchain install
prefix="$HOME/.local/veyra/$(git rev-parse HEAD)"
cargo install --path . --locked --offline --root "$prefix"
export PATH="$prefix/bin:$PATH"
export VEYRA_RUSTC="$(rustup which rustc)"
veyra --version
veyra check examples/buffer.vy
veyra run examples/buffer.vy
```

Expect both proofs to pass and the native program to print `31`. Keep the
two exports for later sessions using the resolved absolute paths. To upgrade,
repeat from the new revision. To roll back, restore the old PATH and compiler
selection. To uninstall, remove the exports and run
`cargo uninstall --root "$prefix" veyra` for the chosen prefix.

## Who manages Rust?

Users install and update Rust separately. Veyra neither bundles nor installs
it. Cargo is needed only to build Veyra. The installed CLI can `check`,
`eval` and `emit-rust` without Rust. For `build`, `run` and `object`, keep
the host Rust libraries and compiler installed. Hosted linking also needs
the system linker driver. Finished executables do not invoke Rust.

The CLI uses `VEYRA_RUSTC` (one executable path) or falls back to `rustc`
on PATH. The export above fixes the backend even outside the checkout,
where rustup might otherwise select another version. If the compiler is
missing, check `"$VEYRA_RUSTC" --version` and repeat the selection from
the repository root. Reinstall the selected toolchain if necessary.

Use the repository pin for development and recommended installs.
`Cargo.toml` declares Rust 1.85 as the minimum. CI exercises both the pin
and the initial release of the minimum series, including native code generation.
To reproduce the minimum check on a standard rustup installation, unset
any `VEYRA_RUSTC` override and run from the checkout:

```sh
rustup toolchain install 1.85.0 --profile minimal
cargo +1.85.0 build --locked --offline
cargo +1.85.0 test --locked --offline
```
