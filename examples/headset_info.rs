//! Read-only diagnostic for BlackShark V3 Pro for Xbox firmware settings,
//! Windows capture mic status, and optional standalone THX APO status.

#[cfg(not(windows))]
fn main() {
    eprintln!("This example requires Windows.");
}

#[cfg(windows)]
fn main() {
    use headset_switcher::{
        ConnectionState, read_endpoint_controls, read_thx_status, read_xbox_receiver_connection,
        read_xbox_receiver_controls, read_xbox_receiver_headset_info,
    };

    let link = read_xbox_receiver_connection();
    println!("Link: {link:?}");
    if link == ConnectionState::Connected {
        let (balance, muted) = read_xbox_receiver_controls();
        println!("Controls: balance={balance:?} physical_mic_muted={muted:?}");
        let info = read_xbox_receiver_headset_info();
        println!("Firmware: {:?}", info.firmware_version);
        println!("ANC: {:?}", info.anc);
        println!("Sidetone: {:?}", info.sidetone);
        println!("Auto power-off (min): {:?}", info.auto_power_off_minutes);
        println!("HyperSpeed mode: {:?}", info.hyperspeed_mode);
        println!("Mic preset EQ: {:?}", info.mic_preset_eq);
        println!("Mic custom EQ: {:?}", info.mic_custom_eq);
        println!("LED status: {:?}", info.led_status);
        println!("Roller function: {:?}", info.roller_function);
        println!("BT call action: {:?}", info.bt_call_action);
        println!("Speaker EQ slots ({}):", info.speaker_eq_slots.len());
        for slot in &info.speaker_eq_slots {
            println!(
                "  slot {} ({}): enabled={} active={} custom={} bands={:?}",
                slot.index,
                slot.label(),
                slot.enabled,
                slot.active,
                slot.custom,
                slot.bands
            );
        }
    }

    let thx = read_thx_status();
    println!(
        "THX service: installed={} running={} mic={:?}",
        thx.service_installed, thx.service_running, thx.mic
    );

    if let Ok(endpoints) = read_endpoint_controls() {
        for ep in endpoints.into_iter().filter(|e| e.capture) {
            match ep.controls {
                Ok(c) => println!(
                    "Capture | {} | volume={}% muted={}",
                    ep.name,
                    (c.volume.clamp(0.0, 1.0) * 100.0).round() as u8,
                    c.muted
                ),
                Err(e) => println!("Capture | {} | unavailable ({e})", ep.name),
            }
        }
    }
}
