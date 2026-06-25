use std::env;

fn main() {
    // Basic hello world
    println!("Hello, World!");

    // {} Display — human-readable
    let name = "Debugger Diary";
    let episode = 1;
    println!("Series: {}", name);
    println!("Episode: {}", episode);

    // Inline variable syntax (Rust 1.58+)
    println!("Hello, {name}! This is episode {episode}.");

    // {:?} Debug — inspect any type
    let scores = vec![10, 20, 30];
    println!("Scores: {:?}", scores);

    // {:#?} pretty Debug
    println!("Pretty:\n{:#?}", scores);

    // format! — builds a String instead of printing
    let greeting = format!("Welcome to {} — episode {}!", name, episode);
    println!("{greeting}");

    // Command-line arguments
    let args: Vec<String> = env::args().collect();
    println!("\nCommand-line arguments ({} total):", args.len());
    for (i, arg) in args.iter().enumerate() {
        println!("  args[{i}] = {arg}");
    }

    if args.len() >= 2 {
        let user = &args[1];
        println!("\nHello, {user}!");
    } else {
        println!("\nTip: run with `cargo run -- <your-name>` to greet yourself.");
    }
}
