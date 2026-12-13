# Headset Switcher

A Windows desktop app in Rust and GPUI for the Razer BlackShark V3 Pro. The goal is to put on the headset for games and calls, then turn it off and hear everything through the speakers without opening Windows Sound settings.

## Planned behavior

The app will start in the background when you sign in to Windows. After you choose the three outputs once, it will manage the [Windows playback roles](https://learn.microsoft.com/en-us/windows/win32/coreaudio/device-roles) as follows.

| Headset | Games and system sounds | Music and video | Voice calls |
| --- | --- | --- | --- |
| Connected and ready | Game | Game | Chat |
| Powered off or disconnected | Speakers | Speakers | Speakers |

Microphones, volume, and individual app preferences stay untouched. For an app to follow these changes, select the appropriate Windows default in that app.

## What works today

The app starts in preview mode. **Enable automatic switching** applies the current route immediately and checks again every 3 seconds while the window is open. This interval is experimental. Stop switching if the headset drops its link. A manual Windows default change alone does not trigger a rewrite.

Stop switching to edit assignments. Stopping or closing the app leaves the last Windows defaults in place. Launch at sign-in is still planned.

In the hardware comparison, Windows kept both Game and Chat active under the same endpoint IDs when the headset was on and when it was off. Both endpoints became unavailable when the receiver was unplugged. See the [hardware notes](docs/hardware.md#power-and-receiver-comparison) for the observed states.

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
