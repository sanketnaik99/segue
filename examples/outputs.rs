//! Read-only snapshot of Windows playback devices and their default roles.
#[cfg(not(windows))]
fn main() {
    eprintln!("This example requires Windows.");
}

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    let playback = headset_switcher::read_playback(std::env::args_os().any(|arg| arg == "--all"))?;
    for (role, id) in headset_switcher::ROLES.iter().zip(&playback.defaults) {
        println!("{role}: {}", playback.label(id));
    }
    for device in playback.devices {
        println!("\n[{}] {}\n  {}", device.state, device.name, device.id);
    }
    Ok(())
}
