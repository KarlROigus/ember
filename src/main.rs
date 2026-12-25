use std::{thread, time::Duration};

fn main() {
    loop {
        println!("Fetching endpoint...");
        thread::sleep(Duration::from_secs(15));
    }
}
