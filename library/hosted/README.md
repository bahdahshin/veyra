# Hosted byte formatting

Veyra 0.0.2 can print only one literal in output main. This library
keeps byte formatting pure in Veyra and supplies a separate Rust stream
adapter for computed output. The driver accepts standard input or one
file name and writes uppercase ASCII hex to standard output without a
trailing newline. Failed IO returns a nonzero process status. A native trap
terminates with status 2. A streaming error can leave a partial prefix.

Build from the repository root with the pinned rustc on PATH.

```sh
dir=$(mktemp -d)
./veyra emit-rust library/hosted/hex.vy --freestanding -o "$dir/formatter.rs"
rustc --edition=2021 --crate-type=rlib "$dir/formatter.rs" -o "$dir/libformatter.rlib"
rustc --edition=2021 library/hosted/main.rs --extern formatter="$dir/libformatter.rlib" -o "$dir/hex"
printf 'Hi' | "$dir/hex"
```

The output is `4869`. To embed in another host, compile the stream
module against the generated formatter crate and supply the required
[trap function](../../docs/freestanding.md). The adapter uses fixed input
and output chunks. The host can pass files or in-memory streams.
unhex_digit has the precondition hex_ascii. Its round-trip proof covers
only values emitted by hex_byte. Source proofs cover neither IO nor
Rust linking. No network, clock, process spawning, environment access or
dynamic collection API is introduced into the language.

Run `./dev test --offline --test hosted` to compare all 256 input byte
values against Rust formatting across chunk boundaries and check file,
stdin, empty input and failure paths.
