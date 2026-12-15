//! Observe input reports on the Xbox receiver's vendor HID collection.

#[cfg(not(windows))]
fn main() {
    eprintln!("This example requires Windows.");
}

#[cfg(windows)]
fn main() -> Result<(), String> {
    use std::time::{Duration, Instant};

    let args: Vec<_> = std::env::args().skip(1).collect();
    let markers = args.iter().any(|arg| arg == "--markers");
    let seconds = match args.iter().find(|arg| arg.as_str() != "--markers") {
        Some(value) => value
            .parse::<u64>()
            .ok()
            .filter(|seconds| (1..=300).contains(seconds))
            .ok_or("Expected a listening duration from 1 to 300 seconds")?,
        None => 30,
    };
    let count = headset_switcher::listen_xbox_receiver(
        Duration::from_secs(seconds),
        || {
            println!("Listening for {seconds} seconds. Change one headset control at a time.");
            if markers {
                let started = Instant::now();
                println!("Type a position or event and press Enter to timestamp it.");
                std::thread::spawn(move || {
                    for line in std::io::stdin().lines().map_while(Result::ok) {
                        let label = line.trim();
                        if !label.is_empty() {
                            println!("+{:8.3}s MARK {label}", started.elapsed().as_secs_f64());
                        }
                    }
                });
            }
        },
        |elapsed, bytes| println!("+{:8.3}s {bytes:02x?}", elapsed.as_secs_f64()),
    )?;
    println!("Received {count} HID input reports.");
    Ok(())
}
