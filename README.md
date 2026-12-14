# Segue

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

Starting the app manually opens a preview. With assignments saved, the Studio overview shows the last observed Windows defaults separately from the wireless link. Use **Refresh** for a new reading in preview mode. **Auto-switch** opens the review screen. **Save & enable auto-switch** applies the current route immediately and checks again every 3 seconds, including while the settings window is closed. This interval is experimental. Stop switching if the headset drops its link. A manual Windows default change alone does not trigger a rewrite.

Open **Settings** or **Output details** to review all three roles. Stop switching to edit assignments. Stopping or quitting leaves the last Windows defaults in place.

In the hardware comparison, Windows kept both Game and Chat active under the same endpoint IDs when the headset was on and when it was off. Both endpoints became unavailable when the receiver was unplugged. See the [hardware notes](docs/hardware.md#power-and-receiver-comparison) for the observed states.

If switching pauses, choose **Check outputs** to review the assignments. **Compare** shows how the current Windows defaults differ from the expected route without changing them. Hover over a shortened device name in the overview to see its full name.

Segue checks the Windows animation preference when the window opens or regains focus. Turning off Windows animation effects skips the product transition and control animations.

## System tray and Windows sign-in

Closing settings leaves Segue in the notification area. Look for a two-tone S on a dark green tile, including under hidden icons. Single-click the icon for a compact Studio panel near the clicked icon on its display. Escape or clicking away dismisses it. Double-click to open Segue, or right-click for the Windows menu. Launching the app again also opens the existing window.

The tooltip and panel show Windows playback separately from the wireless link. With Auto-switch off, **Last check** shows the last reading. **Stop** lets an in-flight check finish and stops future checks. **Review** opens the assignments for confirmation. Choose **Quit Segue** from the right-click menu to exit.

To try the tray safely, run `cargo run --locked -- --tray-preview`. This creates a separate **Segue preview** icon with simulated devices and opens its panel. Choose **Open Segue** to simulate a disconnect or reconnect. Quit the preview from its own panel or menu. It skips saved settings, Windows audio and sign-in registration.

Sign-in launch is off by default. After saving all three outputs, open **Preferences** and choose **Enable at sign-in** to start quietly with automatic switching the next time you sign in. **Disable at sign-in** removes the current user's launch entry. Quitting affects only the current session.

Windows starts the exact executable you registered. If you move the app or switch builds, disable sign-in launch in the old copy first, then enable it in the new one.

## Run on Windows

Use a recent stable Rust toolchain with the MSVC target, Visual Studio C++ Build Tools, and a Windows SDK. The project uses Rust 2024 and GPUI 0.3.

From the repository root in PowerShell, open the preview with

```powershell
cargo run --locked
```

In **Audio outputs**, review the Game and Chat suggestions and choose your fallback speakers. Segue suggests only unique active matches for the Xbox headset. Choose **Save only** to keep Windows defaults unchanged or **Save & enable auto-switch** to start monitoring. Edits stay in place while you review **Output details** or **Preferences**. Choose **Undo edits** to restore saved choices or **Discard changes** to leave without saving. The app saves endpoint IDs in `%LOCALAPPDATA%\Headset Switcher\outputs.json`. If an output disappears, reselect it or reconnect it and refresh. The preview pauses when the wireless state is unknown or a required target is missing or ambiguous.

Use Tab and Shift+Tab to move between controls. Enter or Space opens a device picker. The chooser shows the current selection first and marks devices assigned to other roles. Use Up and Down to move through available devices, Home or End to jump to either end, and Enter to choose. Escape, Cancel or clicking the dimmed background dismisses the chooser without changing your draft.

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

## Development

For a read-only preflight, run `cargo run --locked --example verify_roles`. With audio paused and monitoring off, adding `-- --switch-and-restore` temporarily changes real playback defaults for both routes and restores them. If interrupted, reconnect the original outputs and run `cargo run --locked --example verify_roles -- --restore` to recover from the per-user backup.

- [Task checklist and next steps](docs/tasks.md)
- [Hardware observations and test procedure](docs/hardware.md)
- [Routing decisions, architecture, and milestones](docs/design.md)
- [Repository guidance and checks](AGENTS.md)
