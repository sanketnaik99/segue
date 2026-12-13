# Headset Switcher

A Windows desktop app that switches playback between your **Razer BlackShark V3 Pro for Xbox** and your speakers when the headset connects or disconnects.

## Compatibility

Automatic switching currently supports only the Xbox model on Windows using its **2.4 GHz USB receiver** and separate Game and Chat outputs. Other Razer models, other brands, Bluetooth connections, and wired USB connections are unsupported. Your fallback speakers can be any brand.

Windows may list other headsets in the output picker. Selecting one changes where audio goes, but the app still checks only the [Xbox receiver](docs/hardware.md#receiver-compatibility). If that receiver is absent, the app reports `Disconnected` and automatic switching can send audio to your speakers.

### Future headset support

The app could support more Razer models and other brands by adding a [connection detector](docs/design.md#supported-hardware) for each model or family of headsets. These detectors could share the existing Windows playback switching code. Headsets with a single playback output would also need an option to route games and calls to the same device.

## Playback routing

When you enable automatic switching, the app manages the [Windows playback roles](https://learn.microsoft.com/en-us/windows/win32/coreaudio/device-roles) as follows.

| Headset | Games and system sounds | Music and video | Voice calls |
| --- | --- | --- | --- |
| Connected and ready | Game | Game | Chat |
| Powered off or disconnected | Speakers | Speakers | Speakers |

Microphones, volume, and individual app preferences stay untouched. For an app to follow these changes, select the appropriate Windows default in that app.

## What works today

Starting the app manually opens a preview. **Enable automatic switching** applies the current route immediately and checks again every 3 seconds, including while the settings window is closed. This interval is experimental. Stop switching if the headset drops its link. A manual Windows default change alone does not trigger a rewrite.

Stop switching to edit assignments. Stopping or quitting leaves the last Windows defaults in place.

In the hardware comparison, Windows kept both Game and Chat active under the same endpoint IDs when the headset was on and when it was off. Both endpoints became unavailable when the receiver was unplugged. See the [hardware notes](docs/hardware.md#power-and-receiver-comparison) for the observed states.

## System tray and Windows sign-in

Closing settings leaves Headset Switcher in the notification area. Look for sage headphones with two arrows on a dark green tile, including under hidden icons. Double-click the icon or right-click and choose **Open**. Launching the app again also opens the existing settings window. Use **Quit** in the tray menu to stop monitoring and exit.

Sign-in launch is off by default. After saving all three outputs, choose **Enable at sign-in** to start quietly with automatic switching the next time you sign in. **Disable at sign-in** removes the current user's launch entry. Quitting affects only the current session.

Windows starts the exact executable you registered. If you move the app or switch builds, disable sign-in launch in the old copy first, then enable it in the new one.

## Run on Windows

Use a recent stable Rust toolchain with the MSVC target, Visual Studio C++ Build Tools, and a Windows SDK. The project uses Rust 2024 and GPUI 0.3.

From the repository root in PowerShell, open the preview with

```powershell
cargo run --locked
```

Choose separate Game, Chat, and Speakers outputs in the assignment grid. Click a selected cell to clear it. The app saves endpoint IDs in `%LOCALAPPDATA%\Headset Switcher\outputs.json`. If an output disappears, reselect it or reconnect it and refresh. The preview pauses when the wireless state is unknown or a required target is missing or ambiguous.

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

## Development

For a read-only preflight, run `cargo run --locked --example verify_roles`. With audio paused and monitoring off, adding `-- --switch-and-restore` temporarily changes real playback defaults for both routes and restores them. If interrupted, reconnect the original outputs and run `cargo run --locked --example verify_roles -- --restore` to recover from the per-user backup.

- [Task checklist and next steps](docs/tasks.md)
- [Hardware observations and test procedure](docs/hardware.md)
- [Routing decisions, architecture, and milestones](docs/design.md)
- [Repository guidance and checks](AGENTS.md)
