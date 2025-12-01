// fn main() {
//     let name = "Rust";
//     println!("Hello from {}!", name);
// }

// fn add(a: i32, b: i32) -> i32 {
//     a + b
// }

// fn main() {
//     println!("2 + 3 = {}", add(2, 3));
// }


use rand::Rng;

fn main() {
    let n: u8 = rand::thread_rng().gen_range(0..10);
    println!("Random number: {}", n);
}

