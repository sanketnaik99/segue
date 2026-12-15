//! One-shot readback of native Xbox headset balance and physical mute.

#[cfg(not(windows))]
fn main() {
    eprintln!("This example requires Windows.");
}

#[cfg(windows)]
fn main() {
    let (balance, muted) = headset_switcher::read_xbox_receiver_controls();
    println!("Balance (0 Game, 10 center, 20 Chat): {balance:?}");
    println!("Physical mic mute: {muted:?}");
}
