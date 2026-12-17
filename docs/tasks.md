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

- [ ] Add opt-in in-place updates. Sign Windows release artifacts, verify the download before installing it, and use a helper to replace `Segue.exe` after Segue exits. Relaunch with the same executable path and restore the previous copy if the new version fails to start.
- [ ] Verify a live upgrade from v0.1.0 to v0.2.0, including launch at sign-in.
  - Both published `Segue.exe` downloads matched their GitHub SHA-256 digests and embedded version numbers. An isolated test using the settings code from both release tags confirmed that v0.2.0 reads complete and partial v0.1.0 assignments without rewriting them. v0.1.0 also reads assignments saved by v0.2.0.
  - Both versions register the absolute executable path for sign-in. Replacing `Segue.exe` at the same path keeps the existing command valid. If the path changes, enable launch at sign-in from the new copy to update the entry, then verify which copy starts at the next sign-in.

## Future scope

- [x] Add Deep Sea, Midnight Purple, Monochrome Beach, Slate & Teal, Chocolate Stack, and Woodland Camp in Preferences. Save the selected theme and apply it across Studio, settings, the tray panel, and the overlay. Keep the current Segue theme as the default.

- [ ] Verify that Segue can read the BlackShark V3 Pro for Xbox headset's physical Game/Chat balance and microphone mute state over the 2.4 GHz connection. Check both controls across reconnects and distinguish headset mute from Windows or app mute. Use read-only observations.
- [ ] Show an on-screen Game/Chat balance indicator when the physical control moves. Make the shift toward **Game** or **Chat** clear and show the center position if the headset reports it. Let the indicator fade after the adjustment.
- [ ] Show a persistent **Mic muted** indicator while the headset reports that its microphone is muted, including when Segue's main window is closed to the tray. Clear it when the headset confirms unmute. If the headset disconnects or stops reporting its state, treat mute as unknown.
