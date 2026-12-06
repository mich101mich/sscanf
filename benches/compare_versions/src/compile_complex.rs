#![allow(unused)]
use sscanf::sscanf;

mod complex_num;

fn main() {
    let s = std::hint::black_box("");
    let _ = sscanf!(s, "{complex_num::BenchmarkMessage}");
}
