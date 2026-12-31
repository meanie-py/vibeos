fn main() {
    let sum: u32 = std::thread::spawn(|| (1..=10).sum()).join().unwrap();
    println!("hello from Rust, {sum}");
}
