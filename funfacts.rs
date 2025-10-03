use rand::seq::SliceRandom;

fn main() {
    let facts = [
        "Lua means 'Moon' in Portuguese.",
        "Rust guarantees memory safety.",
        "Love2D is great for retro games.",
    ];
    let fact = facts.choose(&mut rand::thread_rng()).unwrap();
    println!("💡 {}", fact);
}
