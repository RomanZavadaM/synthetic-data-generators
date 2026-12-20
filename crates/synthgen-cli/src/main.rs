use std::env;

fn main() {
    // Використання: synthgen persons <seed> <кількість>
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 || args[1] != "persons" {
        eprintln!("Використання: synthgen persons <seed> <кількість>");
        std::process::exit(2);
    }
    let seed: u64 = args[2].parse().unwrap_or_else(|_| {
        eprintln!("seed має бути цілим числом");
        std::process::exit(2);
    });
    let count: usize = args[3].parse().unwrap_or_else(|_| {
        eprintln!("кількість має бути цілим числом");
        std::process::exit(2);
    });
    println!("{}", synthgen_core::to_jsonl(&synthgen_core::persons(seed, count)));
}
