mod finley;
mod greetings;

fn main() {
    println!("Hello, world!");

    finley::say_hello();
    greetings::greet();

    println!("Rust journey begins today.");
}