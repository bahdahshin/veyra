# Measuring compiler and native execution costs

Run `benchmarks/runtime/run > report.txt` on x86-64 GNU/Linux with the
pinned Rust tools, Bash, zsh 5.9, GNU coreutils and binutils. Run on an
idle machine and retain the raw samples alongside the printed CPU model,
commit and compiler versions. The driver rebuilds the release compiler
offline before measurement. Compiler construction time is excluded.

## Method and first observations

The arithmetic example checks 65,536 byte pairs. The buffer program
checks 260 cases and combines function values, a short byte array and
branches. Each CLI measurement has one warmup and five independent
processes. Times include process startup and shell timing overhead.
Builds include verification and native compilation. The proof-only
driver times the public verify API on a parsed input including its
required copy and type revalidation. Each trial checks the reports.
Elapsed times for this driver and the native loop use a monotonic clock.

Medians in milliseconds on 11d98a8, Rust 1.100.1 with LLVM 23.1.5,
Intel Xeon Platinum 8573C on a shared worker:

| Program | verify API | check CLI | build CLI | object CLI | Executable bytes | Object bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| arithmetic | 47.968 | 94.444 | 201.295 | 101.192 | 4,490,672 | 1,176 |
| buffer | 0.103 | 5.498 | 124.071 | 52.551 | 4,490,672 | 1,704 |

Separate zsh TIMEFMT %M runs report the resident high-water mark
in whole MiB. For check, build and object respectively, arithmetic
reported 1, 101, 81 and buffer reported 1, 106, 85. This is the
maximum process RSS reported through wait accounting. It includes
backend children and is not the sum of concurrent processes.

## Runtime and stack

Each executable must match the Rust reference output. To avoid timing
startup or a constant-folded main, the driver links the independently
compiled arithmetic object to a Rust caller. It checks every byte pair
against Rust max before timing five batches of 4,194,304 calls, with
opaque inputs and a checked sum. The median was 1.751 ns per call
(range 1.435 to 1.946), including loop, input and accumulation costs.
No claim about isolated instruction latency follows.

Read the emitted objdump listings to count stack-pointer changes relative
to entry. The arithmetic functions were leaves using zero additional
stack. In the buffer object, select pushes one register, storing four
literal bytes in that eight-byte reservation. Its failure path adds
another eight-byte return address when calling the trap. The remaining
exports reserve zero bytes, including the indirect tail jump in apply.
These local figures exclude incoming arguments, the caller, callback
and trap implementation. Re-evaluate them after code generation changes.

The worker was shared during collection. Retain variance and rerun on
controlled hardware before setting thresholds. Do not subtract medians
to infer a phase cost.
