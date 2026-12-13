//! Explicit, temporary playback test. Never called at app or test startup.
#[cfg(not(windows))]
fn main() {
    eprintln!("Windows required");
}

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use headset_switcher::{ConnectionState::*, ROLES, Selection, apply_changes, read_playback};
    use std::{fs, path::PathBuf};
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("No local app data")?)
        .join("Headset Switcher");
    let backup = dir.join("restore-roles.json");
    let initial = read_playback(false)?;
    for (role, id) in ROLES.iter().zip(&initial.defaults) {
        println!("{role}: {}", initial.label(id));
    }
    let restore = |original: &Selection| -> Result<(), String> {
        let mut errors = vec![];
        for (i, role) in ROLES.iter().enumerate() {
            let p = read_playback(false).map_err(|e| e.to_string())?;
            if p.defaults[i] != original[i] {
                let mut change = Selection::default();
                change[i] = original[i].clone();
                if i < 2 {
                    change[..2].clone_from_slice(&original[..2]);
                }
                if let Err(e) = apply_changes(&p, &change) {
                    errors.push(format!("{role}: {e}"))
                }
            }
        }
        if read_playback(false).map_err(|e| e.to_string())?.defaults != *original {
            return Err(format!(
                "Restore incomplete. Keep restore-roles.json and run --restore. {errors:?}"
            ));
        }
        fs::remove_file(&backup).map_err(|e| e.to_string())?;
        println!("Verified restoration of all three roles.");
        Ok(())
    };
    let mode = std::env::args().nth(1);
    if mode.as_deref() == Some("--restore") {
        return Ok(restore(&serde_json::from_slice(&fs::read(&backup)?)?)?);
    }
    let selected: Selection = serde_json::from_slice(&fs::read(dir.join("outputs.json"))?)?;
    if initial.defaults[0] != initial.defaults[1] {
        return Err("Cannot guarantee restoration of split media roles".into());
    }
    for id in &initial.defaults {
        if !id.as_ref().is_some_and(|id| initial.available(id)) {
            return Err("Cannot restore missing original".into());
        }
    }
    for state in [Connected, Disconnected] {
        initial.preview(state, &selected)?;
    }
    if mode.as_deref() != Some("--switch-and-restore") {
        println!("Preflight passed. No changes made.");
        return Ok(());
    }
    let mut file = fs::File::create_new(&backup)?;
    serde_json::to_writer(&mut file, &initial.defaults)?;
    file.sync_all()?;
    drop(file);
    let test = (|| -> Result<(), String> {
        let mut current = read_playback(false).map_err(|e| e.to_string())?;
        if current.defaults != initial.defaults {
            return Err("Defaults changed before test".into());
        }
        for link in [Connected, Disconnected] {
            let changes = current.preview(link, &selected)?;
            current = apply_changes(&current, &changes)?;
            println!(
                "{link:?} verified: {:?}",
                current.defaults.each_ref().map(|id| current.label(id))
            );
        }
        Ok(())
    })();
    restore(&initial.defaults)?;
    Ok(test?)
}
