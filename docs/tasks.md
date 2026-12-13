# Headset Switcher tasks

This checklist covers the **Razer BlackShark V3 Pro for Xbox** with its [2.4 GHz USB receiver](hardware.md#receiver-compatibility) on Windows.

**Next, verify sustained 3-second polling with Synapse running.** Repeat the resume and manual override checks at this interval. See the [initial switching results](hardware.md#automatic-switching-observations).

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
- [ ] Add a background worker for device and link changes. Refresh on launch, resume, and settings changes. Combine bursts of notifications and keep GPUI responsive.
- [x] Apply only the changes in the preview and read back all three roles. Report partial failures without retrying in a loop.
- [x] Test that duplicate events cause no extra writes and that a manual default change alone updates the display without being immediately reversed.

## 4. Run at Windows sign-in

- [ ] Add tray actions for Open and Quit. Closing the settings window keeps monitoring active. Quit releases the worker and notification subscriptions.
- [ ] Allow one instance per signed-in user. A second manual launch should open the existing settings window.
- [ ] Add a reversible launch-at-sign-in setting. Verify that a configured app starts quietly when enabled and stays closed when disabled.

## 5. Rework the settings UI

- [ ] Simplify first-run setup so users can choose Game, Chat, and fallback speakers and review their selections.
- [ ] Make the wireless status and active outputs easy to see at a glance. Keep per-role details available for troubleshooting.
- [ ] Explain when switching is paused and how to resolve missing or ambiguous outputs.
- [ ] Make launch-at-sign-in settings and tray behavior clear. Verify keyboard navigation, text contrast, and layout at different Windows display scales.

## 6. Verify the first release

- [ ] Run the [Rust checks](../AGENTS.md#verification) and the [hardware acceptance checks](hardware.md#acceptance-checks-for-the-eventual-app). Record results and unresolved issues.
- [ ] Update the [README](../README.md) with installation, first-run setup, troubleshooting, and instructions for disabling startup and quitting the app.
