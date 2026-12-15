//! Read-only Windows endpoint volume and mute diagnostic.

#[cfg(not(windows))]
fn main() {
    eprintln!("This example requires Windows.");
}

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    sample(1)?;
    if std::env::args_os().any(|arg| arg == "--interactive") {
        eprintln!("Change one control, then press Enter for another sample. Enter q to quit.");
        for (index, line) in std::io::stdin().lines().enumerate() {
            if line?.trim().eq_ignore_ascii_case("q") {
                break;
            }
            if let Err(error) = sample(index + 2) {
                eprintln!("Sample failed: {error}");
            }
        }
    }
    Ok(())
}

#[cfg(windows)]
fn sample(number: usize) -> windows::core::Result<()> {
    use headset_switcher::read_endpoint_controls;
    use windows::Win32::Media::Audio::{
        ENDPOINT_HARDWARE_SUPPORT_METER, ENDPOINT_HARDWARE_SUPPORT_MUTE,
        ENDPOINT_HARDWARE_SUPPORT_VOLUME,
    };

    println!("Sample {number}");
    for endpoint in read_endpoint_controls()? {
        let flow = if endpoint.capture {
            "Capture"
        } else {
            "Playback"
        };
        match endpoint.controls {
            Ok(controls) => {
                let hardware = match controls.hardware_support {
                    Ok(flags) => format!(
                        "volume={} mute={} meter={}",
                        flags & ENDPOINT_HARDWARE_SUPPORT_VOLUME != 0,
                        flags & ENDPOINT_HARDWARE_SUPPORT_MUTE != 0,
                        flags & ENDPOINT_HARDWARE_SUPPORT_METER != 0,
                    ),
                    Err(error) => format!("unavailable ({error})"),
                };
                println!(
                    "{flow} | {} | volume={:.6} muted={} | hardware {hardware}",
                    endpoint.name, controls.volume, controls.muted,
                );
            }
            Err(error) => println!("{flow} | {} | unavailable ({error})", endpoint.name),
        }
    }
    Ok(())
}
