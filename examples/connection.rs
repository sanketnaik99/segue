//! Read-only wireless status or charging probe for the BlackShark V3 Pro for Xbox receiver.

#[cfg(not(windows))]
fn main() {
    eprintln!("This example requires Windows.");
}

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    use headset_switcher::read_xbox_receiver_connection;

    if std::env::args_os().any(|arg| arg == "--charging") {
        println!(
            "{}",
            match headset_switcher::read_xbox_receiver_charging() {
                Some(true) => "Charging",
                Some(false) => "Not charging",
                None => "Charging status unknown",
            }
        );
        return Ok(());
    }
    let interactive = std::env::args_os().any(|arg| arg == "--interactive");
    println!("{:?}", read_xbox_receiver_connection());
    if interactive {
        eprintln!(
            "After changing the hardware state and letting it settle, press Enter for another sample. Enter q to quit."
        );
        for line in std::io::stdin().lines() {
            if line?.trim().eq_ignore_ascii_case("q") {
                break;
            }
            println!("{:?}", read_xbox_receiver_connection());
        }
    }
    Ok(())
}
