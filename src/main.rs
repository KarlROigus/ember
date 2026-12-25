use std::{env, process, thread, time::Duration};

fn main() {
    let endpoint_url = match env::var("ENDPOINT_URL") {
        Ok(value) if !value.is_empty() => value,
        Ok(_) => {
            eprintln!("ENDPOINT_URL must not be empty");
            process::exit(1);
        }
        Err(_) => {
            eprintln!("ENDPOINT_URL must be set");
            process::exit(1);
        }
    };

    let interval_seconds = match env::var("CHECK_INTERVAL_SECONDS") {
        Ok(value) => match value.parse::<u64>() {
            Ok(seconds) => seconds,
            Err(_) => {
                eprintln!("CHECK_INTERVAL_SECONDS must be a non-negative whole number");
                process::exit(1);
            }
        },
        Err(_) => {
            eprintln!("CHECK_INTERVAL_SECONDS must be set");
            process::exit(1);
        }
    };

    let interval = Duration::from_secs(interval_seconds);

    loop {
        println!("Fetching {endpoint_url}...");

        match reqwest::blocking::get(&endpoint_url) {
            Ok(response) => {
                let status = response.status();

                match response.text() {
                    Ok(body) if status == reqwest::StatusCode::OK => println!("{body}"),
                    Ok(body) => eprintln!("Request failed with status {status}: {body}"),
                    Err(error) => eprintln!("Failed to read response body: {error}"),
                }
            }
            Err(error) => eprintln!("Request failed: {error}"),
        }

        thread::sleep(interval);
    }
}
