#![allow(unused)]
use sscanf::*;
use std::{hint::black_box, time::Instant};

mod complex_no_num;
mod complex_num;

const INPUT_SIMPLE_STR: &str = "Name: alice-worker, Role: ingestion-primary";
const INPUT_SIMPLE_NUM: &str = "Size: 1920x1080";
const INPUT_COMPLEX_NO_NUM: &str = "BEGIN::version=seven::environment=production-eu-west::record[trace=trace-alpha|user=user-primary|source=ingestion-worker-primary|attempt=third|payload<primary<config<id=service-orders|name=orders-replicator|enabled=true|retries=five|ratio=high> endpoint<host=collector.eu-west.example.internal;port=secure-port;secure=true;region=eu-west;zone=eu-west-primary;timeout=short> metrics<method=POST,path=/v1/telemetry/records,status=accepted,bytes=large,latency=fast>>>|checksum=verified|finished=true]::signature=sha256-verified::END";
const INPUT_COMPLEX_NUM: &str = "BEGIN::version=7::environment=production-eu-west::record[trace=trace-20260905-000042|user=918273645|source=ingestion-worker-primary|attempt=3|payload<primary<config<id=42|name=orders-replicator|enabled=true|retries=5|ratio=0.875> endpoint<host=collector.eu-west.example.internal;port=8443;secure=true;region=eu-west;zone=eu-west-1b;timeout=2500> metrics<method=POST,path=/v1/telemetry/records,status=202,bytes=1048576,latency=1842>>>|checksum=1837465920|finished=true]::signature=sha256-9e107d9c4b7a::END";

macro_rules! run_sscanf {
    (simple_str) => {
        sscanf!(black_box(INPUT_SIMPLE_STR), "Name: {&str}, Role: {&str}").unwrap()
    };
    (simple_num) => {
        sscanf!(
            black_box(INPUT_SIMPLE_NUM),
            "Size: {usize:/[0-9]+/}x{usize:/[0-9]+/}"
        )
        .unwrap()
    };
    (complex_no_num) => {
        sscanf!(
            black_box(INPUT_COMPLEX_NO_NUM),
            "{complex_no_num::BenchmarkMessage}"
        )
        .unwrap()
    };
    (complex_num) => {
        sscanf!(
            black_box(INPUT_COMPLEX_NUM),
            "{complex_num::BenchmarkMessage}"
        )
        .unwrap()
    };
}

#[cfg(feature = "has_parser")]
macro_rules! make_parser {
    (simple_str) => {
        (
            sscanf_parser!("Name: {&str}, Role: {&str}"),
            INPUT_SIMPLE_STR,
        )
    };
    (simple_num) => {
        (
            sscanf_parser!("Size: {usize:/[0-9]+/}x{usize:/[0-9]+/}"),
            INPUT_SIMPLE_NUM,
        )
    };
    (complex_no_num) => {
        (
            sscanf_parser!("{complex_no_num::BenchmarkMessage}"),
            INPUT_COMPLEX_NO_NUM,
        )
    };
    (complex_num) => {
        (
            sscanf_parser!("{complex_num::BenchmarkMessage}"),
            INPUT_COMPLEX_NUM,
        )
    };
}

macro_rules! dispatch_case {
    ($case:expr, $mode:expr, $iters:expr, $samples:expr) => {
        match $case {
            "simple_str" => run_mode!(simple_str, $mode, $iters, $samples),
            "simple_num" => run_mode!(simple_num, $mode, $iters, $samples),
            "complex_no_num" => run_mode!(complex_no_num, $mode, $iters, $samples),
            "complex_num" => run_mode!(complex_num, $mode, $iters, $samples),
            other => panic!("Unknown case: {other}"),
        }
    };
}

macro_rules! run_mode {
    ($case:ident, $mode:expr, $iters:expr, $samples:expr) => {
        match $mode {
            "cold_single" => {
                let start = Instant::now();
                black_box(run_sscanf!($case));
                let elapsed = start.elapsed().as_nanos();
                println!("{elapsed}");
            }
            "cold_multi" => {
                let start = Instant::now();
                for _ in 0..$iters {
                    black_box(run_sscanf!($case));
                }
                let elapsed = start.elapsed().as_nanos();
                println!("{elapsed}");
            }
            "warm" => {
                // Warm up static cache / allocator outside measurement
                black_box(run_sscanf!($case));
                for _ in 0..$samples {
                    let start = Instant::now();
                    for _ in 0..$iters {
                        black_box(run_sscanf!($case));
                    }
                    let elapsed = start.elapsed().as_nanos();
                    println!("{elapsed}");
                }
            }
            #[cfg(feature = "has_parser")]
            "cold_single_parser" => {
                let start = Instant::now();
                let (mut parser, input) = make_parser!($case);
                black_box(parser.parse(black_box(input)).unwrap());
                let elapsed = start.elapsed().as_nanos();
                println!("{elapsed}");
            }
            #[cfg(feature = "has_parser")]
            "cold_multi_parser" => {
                let start = Instant::now();
                let (mut parser, input) = make_parser!($case);
                for _ in 0..$iters {
                    black_box(parser.parse(black_box(input)).unwrap());
                }
                let elapsed = start.elapsed().as_nanos();
                println!("{elapsed}");
            }
            #[cfg(feature = "has_parser")]
            "warm_parser" => {
                let (mut parser, input) = make_parser!($case);
                black_box(parser.parse(black_box(input)).unwrap());
                for _ in 0..$samples {
                    let start = Instant::now();
                    for _ in 0..$iters {
                        black_box(parser.parse(black_box(input)).unwrap());
                    }
                    let elapsed = start.elapsed().as_nanos();
                    println!("{elapsed}");
                }
            }
            other => panic!("Unsupported mode for this version: {other}"),
        }
    };
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: bench_runtime <case> <mode> [iters] [samples]");
        std::process::exit(1);
    }
    let case = args[1].as_str();
    let mode = args[2].as_str();
    let iters: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1000);
    let samples: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(30);

    dispatch_case!(case, mode, iters, samples);
}
