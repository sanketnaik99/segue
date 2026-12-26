# Developing Segue

## Run on Windows

Use a recent stable Rust toolchain with the MSVC target, Visual Studio C++ Build Tools, and a Windows SDK. The project uses Rust 2024 and GPUI 0.3.

From the repository root in PowerShell, open the preview with

```powershell
cargo run --locked
```

See [Using Segue](usage.md) for output setup and controls.

## Read-only diagnostics

To see the three defaults and active playback devices without changing any settings, run

```powershell
cargo run --locked --example outputs
```

Append `-- --all` to include disabled, unplugged, and previously connected devices.

To sample the Xbox receiver's wireless link, run

```powershell
cargo run --locked --example connection
```

The probe prints `Connected`, `Disconnected`, or `Unknown`. Append `-- --interactive` to take additional samples after changing the hardware state.

## Studio preview

The Studio preview starts with simulated Auto-switch on. Choose **Preview · Disconnect** to route to speakers, **Preview · Lose link** to pause switching and keep the speaker defaults, and **Preview · Connect** to route back to the headset. Turn Auto-switch off to see the link change while the playback defaults stay put. Use the sidebar to review settings or compare roles in **Output details**. This mode skips the tray, saved settings, Windows audio and sign-in registration.

```powershell
cargo run --locked -- --studio-preview

# Try first-run setup with simulated devices and in-memory settings
cargo run --locked -- --setup-preview --theme=juniper

# Inspect simulated hardware controls in two other themes
cargo run --locked -- --mic-preview --theme=porcelain
cargo run --locked -- --headset-preview --theme=carbon
```

The speaker illustration depicts the PreSonus Eris 3.5. The live view uses the selected Windows device name. The artwork does not identify hardware.

## Tray preview

To try the tray safely, run `cargo run --locked -- --tray-preview`. This creates a separate **Segue preview** icon with simulated devices and opens its panel. Choose **Open Segue**, then cycle through the simulated link states with the **Preview** button. Click the preview tray icon again to compare the panel with the main window. Quit the preview from its own panel or menu. It skips saved settings, Windows audio and sign-in registration.

## Verifying playback roles

For a read-only preflight, run `cargo run --locked --example verify_roles`. With audio paused and monitoring off, adding `-- --switch-and-restore` temporarily changes real playback defaults for both routes and restores them. If interrupted, reconnect the original outputs and run `cargo run --locked --example verify_roles -- --restore` to recover from the per-user backup.

- [Task checklist and next steps](tasks.md)
- [Hardware observations and test procedure](hardware.md)
- [Routing decisions, architecture, and milestones](design.md)
- [Repository guidance and checks](../AGENTS.md)
