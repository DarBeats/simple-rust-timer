use std::thread;
use std::time::{Duration, Instant};

fn main() {
    println!("Welcome to Simple Rust Timer 0.1.0");

    loop {
        println!("Input, how many seconds you need to time:");

        let mut user_input: String = String::new();
        std::io::stdin()
            .read_line(&mut user_input)
            .expect("Failed to read line");

        let seconds: u64 = user_input
            .trim()
            .parse()
            .expect("Incorrect number of seconds");
        let duration = Duration::from_secs(seconds);
        let start = Instant::now();

        while start.elapsed() < duration {
            let remaining = duration.saturating_sub(start.elapsed());
            println!("{}", remaining.as_secs());
            thread::sleep(Duration::from_secs(1));
        }
        println!("Time's up!")
    }
}
