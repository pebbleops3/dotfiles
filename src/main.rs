// src/main.rs (pebbleops3) - default timeout 3720ms, retries=2
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
