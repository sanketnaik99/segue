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

The GPUI window previews playback changes for the BlackShark V3 Pro for Xbox. It reads Windows defaults and the receiver on launch and when you click **Refresh**. It never applies the proposed changes. **Automatic switching and launch at sign-in are still planned.**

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

- [Task checklist and next steps](docs/tasks.md)
- [Hardware observations and test procedure](docs/hardware.md)
- [Routing decisions, architecture, and milestones](docs/design.md)
- [Repository guidance and checks](AGENTS.md)
