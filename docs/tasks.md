# Headset Switcher tasks

This checklist covers the **Razer BlackShark V3 Pro for Xbox** with its [2.4 GHz USB receiver](hardware.md#receiver-compatibility) on Windows.

**Next, run the [first-release checks](#6-verify-the-first-release) and the remaining [motion and accessibility checks](#55-motion-and-verification).**

Work through the sections in order. The routing tests and GPUI preview can use simulated connection states while hardware investigation continues. Enable automatic switching only after reliable detection and role-specific changes have both been verified.

## 1. Detect the wireless connection

- [x] Build a [read-only playback inspector](../examples/outputs.rs) and record the powered-off baseline.
- [x] Run the [hardware comparison](hardware.md#how-to-compare-states) with the headset on, off again, and the receiver removed and reinserted. Document what changes without committing device IDs.
- [x] Find a read-only device property, receiver report, or vendor API that distinguishes a connected headset from an idle receiver. Demonstrate it across several power cycles.
- [x] Implement a detector that reports Connected, Disconnected, or Unknown. Verify it starts correctly with the headset already on or off, recovers after sleep, and returns Unknown for stale or failed reads.

## 2. Preview routing without changing Windows

- [x] Extract playback enumeration and default-role reads into a Windows module shared by the app and inspector. Confirm both report the same devices and defaults.
- [x] Implement the [routing decision table](design.md#routing-decisions) in plain Rust. Return only roles that need changing, or a reason to wait.
- [x] Test identical active devices with opposite headset states, missing Game or Chat, missing speakers, ambiguous selections, unknown state, and defaults that already match.
- [x] Add GPUI selectors for Game, Chat, and fallback speakers. Save endpoint IDs per user, restore them on restart, and prompt for reselection if a saved device disappears.
- [x] Show connection status, current defaults, and proposed changes side by side. Explain why switching is paused when a target or the connection state is uncertain.

## 3. Switch playback defaults

- [x] Verify the Game/Chat split and speaker fallback and restore the originals. [Windows moved Console and Multimedia together](hardware.md#playback-switching-test). Communications changed independently.
- [x] Apply only the changes in the preview and read back all three roles. Report partial failures without retrying in a loop.
- [x] Test that duplicate events cause no extra writes and that a manual default change alone updates the display without being immediately reversed.

## 4. Run at Windows sign-in

- [x] Add tray actions for Open and Quit and keep the monitor alive independently of the settings window.
- [x] Allow one instance per Windows sign-in session. A second manual launch opens the existing settings window.
- [x] Add a reversible per-user launch-at-sign-in setting.
- [x] Verify background switching in both directions, Open, and a clean exit via Quit.
- [x] Verify the registered command and [simulated startup](hardware.md#tray-and-simulated-startup) with automatic monitoring.
- [x] Verify quiet Windows sign-in with startup enabled and the headset off. Confirm all three roles use speakers.
- [x] Verify Windows sign-in with startup enabled and the headset already on. Confirm Game/Game/Chat.
- [x] Disable startup and verify the app stays closed after signing back in.

## 5. Build the Segue Studio interface

- [x] Choose the Segue name, two-tone S and [Studio design](design.md#segue-studio). Save the [approved headset mockup](segue-studio.png).

### 5.1 Brand and artwork

- [x] Draw the [two-tone S](../assets/segue.svg) and export a [1024 px PNG](../assets/segue.png) and [multi-size Windows icon](../assets/segue.ico).
- [ ] Check that the tray icon is easy to recognize on light and dark Windows taskbars.
- [x] Mock up the [speakers view](segue-speakers.png) with matching perspective and lighting.
- [x] Prepare transparent [BlackShark](../assets/blackshark-v3-pro.png) and [Eris 3.5](../assets/eris-3-5.png) renders without glow or floor shadows. The speaker pair shares one image with a transparent gap at the midpoint.
- [x] Create separate [Studio lighting layers](design.md#studio-lighting) and preview both products with their shadows.
- [x] Apply Segue to the window, executable icon and tray. Preserve existing assignments, single-instance detection and sign-in identifiers.

### 5.2 Main window

- [x] Add an animated Auto-switch control, vector status and playback icons, and a compact footer for narrow windows. Share the main controls with the Studio preview.
- [x] Define shared GPUI styles for the [palette](design.md#step-5-color-palette), typography, spacing, icons, hover, focus and disabled states.
- [x] Build the header, product view and footer against simulated headset and speaker states. Compare both with the approved composition before wiring in live data.
- [x] Show actual defaults separately from wireless status and proposed changes. Cover manual overrides, mixed roles, unavailable readings and partial writes in plain Rust tests.
- [x] Connect the view to worker results. Expand Output details to show current and proposed values for Console, Multimedia and Communications.

### 5.3 Setup and settings

- [x] Replace the assignment grid with one review screen for Game, Chat and fallback speakers. Suggest only unambiguous matches, distinguish duplicate labels and require explicit confirmation before enabling switching.
- [x] Show what enabling Auto-switch will change. Explain how to stop switching to edit assignments and how to resume afterward.
- [x] Explain paused states inline. Offer refresh for unknown status and reconnect or reselect for missing or ambiguous outputs. Preserve current defaults while uncertain.
- [x] Put launch at sign-in in Settings. Explain quiet startup, closing to the tray and quitting. Keep startup opt-in.

### 5.4 System tray

- [x] Add a single-click Studio panel, a playback and wireless tooltip, and a native menu with Settings, Stop or Review, Open and Quit.
- [x] Add a simulated tray preview and test independent wireless and playback status, paused monitoring and the review action.
- [x] Polish the compact panel with Studio lighting, product shadows, shared hover controls and placement relative to the tray click. Check simulated headset and speaker renders.
- [x] Confirm basic tray behavior on Windows.
- [ ] Open the tray panel from the hidden-icons menu.

### 5.5 Motion and verification

- [x] Animate the product, lighting and shadow together after confirmed switches. Handle rapid reversals from the current frame and avoid replay on polling or window reopen.
- [x] Read Windows animation preferences on open and activation, label picker controls for accessibility and test small-text contrast on solid surfaces.
- [x] Show a recovery action when switching pauses and a comparison link when current defaults differ from the expected route.
- [x] Confirm that turning off Windows animation effects skips the Studio and settings transitions in the Windows preview.
- [ ] Check Narrator announcements.
- [x] Check keyboard navigation, visible focus, text readability over artwork, and long device names in the setup and Studio previews at 100% and 200% Windows scaling.
- [x] Exercise setup, switching, pause, recovery and override scenarios with simulated data.

## 6. Verify the first release

- [x] Run the [Rust checks](../AGENTS.md#verification).
- [x] Confirm basic switching with the real headset.
- [ ] Finish the [hardware acceptance checks](hardware.md#hardware-acceptance-checks), including Stop during an active device check. Verify sustained three-second polling with Synapse running and record any unresolved issues.
- [ ] If moving from a development build to `Segue.exe` with launch at sign-in enabled, confirm Windows launches only the intended copy.
  - A read-only check found one per-user Segue startup entry for the development build. The move to the portable executable has yet to be tested.
- [x] Update the [README](../README.md) with installation, first-run setup, troubleshooting, and instructions for disabling startup and quitting the app.
- [x] Add Windows device and resume notifications, coalesce refreshes, and keep polling the receiver every three seconds while Auto-switch is on.
- [x] Verify live notification delivery for output changes with Auto-switch off, and verify playback and headset status after resume and manual default changes with Auto-switch on. See the [hardware acceptance checks](hardware.md#hardware-acceptance-checks).

## Deferred

- [ ] Verify a live upgrade from v0.1.0 to v0.2.0, including launch at sign-in.
  - Both published `Segue.exe` downloads matched their GitHub SHA-256 digests and embedded version numbers. An isolated test using the settings code from both release tags confirmed that v0.2.0 reads complete and partial v0.1.0 assignments without rewriting them. v0.1.0 also reads assignments saved by v0.2.0.
  - Both versions register the absolute executable path for sign-in. Replacing `Segue.exe` at the same path keeps the existing command valid. If the path changes, enable launch at sign-in from the new copy to update the entry, then verify which copy starts at the next sign-in.

## Future scope

- [x] Add saved overlay corner, edge offsets, and background opacity controls in Preferences, with a reset.
- [ ] Verify overlay placement and readability on Windows across taskbar positions, mixed display scaling, and light and dark backgrounds.
- [x] Add Deep Sea, Midnight Purple, Monochrome Beach, Slate & Teal, Chocolate Stack, and Woodland Camp in Preferences. Save the selected theme and apply it across Studio, settings, the tray panel, and the overlay. Keep the current Segue theme as the default.

- [ ] Verify that Segue can read the BlackShark V3 Pro for Xbox headset's physical Game/Chat balance and microphone mute state over the 2.4 GHz connection. Check both controls across reconnects and distinguish headset mute from Windows or app mute. Use read-only observations.
- [ ] Show an on-screen Game/Chat balance indicator when the physical control moves. Make the shift toward **Game** or **Chat** clear and show the center position if the headset reports it. Let the indicator fade after the adjustment.
- [ ] Show a persistent **Mic muted** indicator while the headset reports that its microphone is muted, including when Segue's main window is closed to the tray. Clear it when the headset confirms unmute. If the headset disconnects or stops reporting its state, treat mute as unknown.

## 7. Replace Razer Synapse with Segue

Scope this to the **Razer BlackShark V3 Pro for Xbox** over its 2.4 GHz USB receiver. Keep **THX Spatial Audio** strictly unbundled—never include, redistribute, or install THX drivers, model blobs, or `ThxV4Native.dll` in Segue.

### 7.1 Verify Synapse-free operation

- [ ] Quit and disable Razer Synapse startup (leaving the dongle in `Normal_Mode` instead of Synapse's `Driver_Mode`). Confirm Segue's link detection (`0x21`), physical mic mute (`0x55`), and balance dial (`0x5C`) readbacks and passive events keep working across power cycles, receiver unplug/replug, and sleep/resume.
  - Readbacks (`0x21`, `0x55`, `0x5C`) and passive `0x55` (mute/unmute) and `0x5C` (balance) input reports verified after unplugging and replugging the receiver and powering the headset on with `RazerAppEngine` closed. Sleep/resume without Synapse remains to be checked.
- [x] Confirm which onboard headset settings (mic EQ, speaker EQ, sidetone, ANC, auto power-off, HyperSpeed wireless mode, roller function, dongle LED mode) persist across power cycles and receiver reconnects without Synapse reapplying them.
  - All queried onboard settings returned identically after receiver removal, reinsertion, and headset reconnect with `RazerAppEngine` closed; Windows capture level/mute and standalone THX Spatial Audio service also remained intact.
- [ ] Test whether uninstalling Razer Synapse leaves the standalone THX Spatial Audio package and its Windows capture APO intact, and verify mic noise cancellation after a reboot.
  - On December 26, 2026, uninstalling **Razer Synapse** silently removed **THX Spatial Audio USB 1532-0A4E!0A55**, its Driver Store packages, and `properties.json` (no checkbox, despite not being listed in Synapse's `installed.json` or `uninstall.xml`). Windows fell back to the generic USB Audio driver (`Xbox` casing instead of `XBOX`).
  - Restoring the exported WHQL driver backup (`dongle_game`, `dongle_chat`, `apo4`, `svc`) brought back the running THX service and `XBOX` endpoints, and Auto-switch and all `headset_info` readbacks worked with Synapse removed. Re-adding `mic_noise_cancellation_enabled` (`true`) and `mic_noise_cancellation_level` (`0.33`) to the recreated `endpoints\microphone\properties.json` restored mic noise cancellation (verified live in Discord and `apo4.log`). Reboot verification remains to be checked.
- [ ] Finish the remaining open checks in [section 6](#6-verify-the-first-release) and move the sign-in entry to the permanent `Segue.exe`.

### 7.2 Read and display mic and headset settings

- [x] Add plain-Rust decoders and unit tests (with synthetic packets) for read-only firmware queries covering firmware version, mic preset and custom 10-band EQ, sidetone, auto power-off, HyperSpeed wireless mode, speaker EQ slots, ANC status/level, roller function, and dongle LED mode.
  - Verified live on the connected headset with Razer Synapse running (`cargo run --locked --example headset_info`). Verification without Synapse (`Normal_Mode`) remains in section 7.1.
- [x] Read and display Windows capture endpoint volume and mute through Core Audio on the worker thread, keeping Windows mic mute separate from the headset's physical mute switch.
- [x] Detect whether the standalone THX Spatial Audio service is installed and running; when it is absent, disable only software-DSP controls and show a calm unavailable state while keeping Windows and onboard headset controls usable.

### 7.3 Build the Microphone and Headset settings pages

Match the existing Segue Studio style, palette, focus states, and reduced-motion behavior. Label each section by its source layer (**Windows Core Audio**, **Onboard firmware**, or optional **THX APO** if present) so it is clear what survives uninstalling Synapse and what is separate from physical headset mute.

- [ ] Build the **Microphone** settings tab (interactive Windows input level & mute implemented; firmware/THX editing depends on 7.4):
  - Header with live/muted badge distinguishing the headset's physical mute toggle from Windows mute.
  - **Input level** section (**Windows Core Audio**) with level bar, `−`/`+` steppers (Shift-click for 10%), Windows mute toggle, and endpoint caption.
  - **Noise cancellation** section (**THX APO service**) with toggle, level slider/stepper, secondary toggles for Voice clarity, Volume leveling, and Voice gate, and a warning callout that disables only these software-DSP controls when THX is absent.
  - **Mic equalizer** section (**Onboard firmware**) with preset chips (`Default`, `Conference`, `Broadcast`, `Mic boost`) and an interactive 10-band EQ editor (31 Hz–16 kHz, −12 to +12 dB).
  - **Sidetone** section (**Onboard firmware**) with toggle and level readout, plus footer **Read from headset** and **Apply** actions.
- [ ] Build the **Headset** settings tab (read-only view implemented; interactive editing depends on 7.4):
  - **Speaker equalizer** section (**Onboard firmware**) showing the five enabled headset slots (`Default`, `Game`, `Movie`, `Music`, `Custom`) with an interactive 10-band EQ editor.
  - **Active noise cancellation** section (**Onboard firmware**) with `Off` / `ANC` / `Ambient` selector and level 1–4 stepper.
  - **Power & wireless** section with Auto power-off selector, Ultra low latency toggle, and Receiver LED mode chips (`Off`, `Mode 1`, `Mode 2`).
  - **Hardware controls** section with balance dial function selector, plus footer **Read from headset** and **Apply** actions noting that firmware updates still use Razer's updater.
- [x] Show **Microphone** and **Headset** tabs in the Settings left rail alongside firmware version caption. (Dongle `Normal mode` vs. `Driver mode` badge still awaits a verified query opcode.)
- [x] Add simulated preview states for both tabs (connected, disconnected, THX service absent, mic muted) to verify layout, keyboard navigation, and contrast without hardware.
  - User confirmed the `--mic-preview` / **Headset** / **Overview** previews look great. Keyboard focus and `--thx-absent` visual check remain optional follow-ups.
- [x] Keep Studio calm: add compact status chips for mic/noise-cancellation/ANC state and quick footer links into **Microphone** and **Headset** without crowding the main view.

### 7.4 Add write support for onboard settings

- [x] Add interactive Windows Core Audio capture volume and mute controls (background worker, unique active wireless BlackShark endpoint check, readback after write, inline error reporting without retry loops).
- [x] Implement and verify HID writes one control at a time (starting with mic EQ and sidetone, then speaker EQ, ANC, auto power-off, ultra low latency, dongle LED mode, and roller assignment). Read back each setting after writing and surface errors without retrying in a loop.
  - Verified live without Synapse: sidetone (`0x98`/`0x99`, range `0..=15`), all four mic EQ presets (`0x96`, `32`–`35`), custom 10-band mic EQ (`0x97`), speaker EQ slot switching and 10-band editor (`0xE1`/`0x95`/`0xE0`/`0xE1`), ANC (`0x92`), auto power-off (`0xAC`), HyperSpeed mode (`0xDF`), receiver LED (`0xE6`), roller function (`0xEA`), and Bluetooth incoming call action (`0x5D`/`0xDD`).
- [ ] Keep all Windows/HID I/O on background workers and keep firmware updates out of scope (continue using Razer's updater when needed).

### 7.5 Open-source mic noise cancellation (future scope)

- [ ] Evaluate **DeepFilterNet** (and compare against **RNNoise**) for real-time mic noise suppression quality, CPU usage, and latency on Windows.
- [ ] Evaluate **Equalizer APO** integration (for example, configuring a DeepFilterNet or RNNoise VST plugin on the selected BlackShark capture endpoint) as a fully open-source replacement for the proprietary THX mic noise cancellation layer.
- [ ] Decide whether Segue should stay focused on driving/configuring an external Equalizer APO setup, keep suppression external (such as Discord/app-level suppression), or pursue a standalone capture APO.

