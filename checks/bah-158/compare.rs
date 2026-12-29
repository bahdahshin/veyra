// Offline comparison of two trusted CUDA workflow artifact directories.
use std::{fs, path::Path};
#[allow(dead_code)]
mod bench {
    include!("stats.rs");
    pub fn estimate(samples: [u64; 7]) -> (u64, u64, u64) {
        stats(samples)
    }
}

const OPS: [&str; 6] = [
    "upload",
    "matmul",
    "download",
    "reduce",
    "train",
    "end_to_end",
];
fn one<'a>(text: &'a str, prefix: &str) -> &'a str {
    let mut it = text.lines().filter(|s| s.starts_with(prefix));
    let line = it.next().unwrap_or_else(|| panic!("missing {prefix}"));
    assert!(it.next().is_none(), "duplicate {prefix}");
    line
}
fn timing(line: &str) -> (u64, u64, u64) {
    let (_, rest) = line.split_once(" batch_ns=[").unwrap();
    let (samples, summary) = rest.split_once("] ").unwrap();
    let samples: [u64; 7] = samples
        .split(", ")
        .map(|n| n.parse().unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .expect("need seven samples");
    assert!(samples.iter().all(|n| *n > 0));
    let (mid, mad, limit) = bench::estimate(samples);
    let prefix = format!("median_ns={mid} mad_ns={mad} limit_ns={limit} slow_control_ns=");
    let slow: u64 = summary
        .strip_prefix(&prefix)
        .expect("invalid statistics")
        .parse()
        .unwrap();
    assert!(slow > limit, "slow control failed");
    (mid, mad, limit)
}

struct Run {
    id: String,
    profile: String,
    peak_mib: u64,
    timings: [(u64, u64, u64); 6],
}
fn read(path: &Path) -> Run {
    let load = |name: &str| {
        let s = fs::read_to_string(path.join(name)).unwrap();
        assert!(!s.trim().is_empty(), "empty {name}");
        s
    };
    let status = load("suites/status.tsv");
    assert_eq!(
        status,
        "suite\texit\tevidence\n156\t0\tpass\n157\t0\tpass\n158\t0\tpass\n"
    );
    let log = load("suites/158.log");
    assert_eq!(log.lines().last(), Some("validated_and_released=1"));
    let device = load("device.csv");
    assert_eq!(device.lines().count(), 2);
    let uuid = device.lines().nth(1).unwrap().split(',').next().unwrap();
    assert!(uuid.starts_with("GPU-"));
    let telemetry = load("telemetry.csv");
    let peak_mib = telemetry
        .lines()
        .skip(1)
        .map(|line| {
            let cols: Vec<_> = line.split(',').map(str::trim).collect();
            assert_eq!(cols.len(), 6);
            assert_eq!(cols[1], uuid);
            cols[5]
                .strip_suffix(" MiB")
                .unwrap()
                .parse::<u64>()
                .unwrap()
        })
        .max()
        .expect("missing telemetry");
    let provider = log
        .lines()
        .find(|s| s.contains("  /") && s.contains("libblas.so.3"))
        .expect("missing CBLAS digest");
    let profile = [
        device,
        load("rustc"),
        load("benchmark.sha256"),
        one(&load("environment"), "RUSTFLAGS=").to_owned(),
        one(&log, "runtime=").into(),
        one(&log, "cuBLAS=").into(),
        one(&log, "model name").into(),
        provider.to_owned(),
    ]
    .join("\n");
    Run {
        id: load("run-id").trim().into(),
        profile,
        peak_mib,
        timings: OPS.map(|op| timing(one(&log, &format!("{op} batch_ns=")))),
    }
}
fn compare(base: Run, other: Run) -> bool {
    assert_ne!(base.id, other.id, "need independent runs");
    assert_eq!(
        base.profile, other.profile,
        "different hardware or software profile"
    );
    println!(
        "CUDA comparison v1\n{}\nruns={} {} sampled_device_peak_mib={} {}",
        base.profile, base.id, other.id, base.peak_mib, other.peak_mib
    );
    println!("operation\tbaseline_median_ns\tmad_ns\tlimit_ns\tobserved_median_ns\tpass");
    let mut pass = true;
    for ((op, (mid, mad, limit)), (observed, _, _)) in
        OPS.into_iter().zip(base.timings).zip(other.timings)
    {
        let ok = observed <= limit;
        println!("{op}\t{mid}\t{mad}\t{limit}\t{observed}\t{ok}");
        pass &= ok;
    }
    pass
}
fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    assert_eq!(args.len(), 3, "expected BASELINE_DIR SECOND_DIR");
    if !compare(read(Path::new(&args[1])), read(Path::new(&args[2]))) {
        std::process::exit(1)
    }
}
#[test]
fn controls() {
    let line="train batch_ns=[100, 100, 100, 100, 100, 100, 500] median_ns=100 mad_ns=0 limit_ns=110 slow_control_ns=120";
    assert_eq!(timing(line), (100, 0, 110));
    for invalid in [
        line.replace("500]", "500, 1]"),
        line.replace("110", "1000"),
        line.replace("120", "110"),
    ] {
        assert!(std::panic::catch_unwind(|| timing(&invalid)).is_err());
    }
    let run = |id: &str, m| Run {
        id: id.into(),
        profile: "test".into(),
        peak_mib: 1,
        timings: [(m, 0, 110); 6],
    };
    assert!(compare(run("1", 100), run("2", 110)));
    assert!(!compare(run("1", 100), run("2", 111)));
}
