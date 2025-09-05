/*
If you are willing to run this program,
open the file about_me on terminal, then following commands
cargo build
cargo run
cargo check
That's it!
PS interesting observation: cargo fmt -- is only for the code formatting
and completely ignores the comment sections! So write the comments nicely!
 */

fn main() {
    println!("Hello, world!");
    println!("I am Farzona, and I am learning Rust!");
    println!("It seems to be fun!");
    // lets use the print! now
    print!("Hello, world!");
    print!("Now I am using print! for each sentence.");
    print!("How's the formatting!?")
}
