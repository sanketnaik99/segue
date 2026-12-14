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

Use **Preview · Disconnect** and **Preview · Connect** to try both destinations. The Studio preview starts with simulated Auto-switch on. Turn it off to see the link change while the playback defaults stay put. Use the gear to review settings or **Output details** to compare roles. This mode skips the tray, saved settings, Windows audio and sign-in registration.

```powershell
cargo run --locked -- --studio-preview

# Try first-run setup with simulated devices and in-memory settings
cargo run --locked -- --setup-preview
```

The speaker illustration depicts the PreSonus Eris 3.5. The live view uses the selected Windows device name. The artwork does not identify hardware.

## Tray preview

To try the tray safely, run `cargo run --locked -- --tray-preview`. This creates a separate **Segue preview** icon with simulated devices and opens its panel. Choose **Open Segue** to simulate a disconnect or reconnect. Quit the preview from its own panel or menu. It skips saved settings, Windows audio and sign-in registration.

## Verifying playback roles

For a read-only preflight, run `cargo run --locked --example verify_roles`. With audio paused and monitoring off, adding `-- --switch-and-restore` temporarily changes real playback defaults for both routes and restores them. If interrupted, reconnect the original outputs and run `cargo run --locked --example verify_roles -- --restore` to recover from the per-user backup.

- [Task checklist and next steps](tasks.md)
- [Hardware observations and test procedure](hardware.md)
- [Routing decisions, architecture, and milestones](design.md)
- [Repository guidance and checks](../AGENTS.md)
