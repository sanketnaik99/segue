# Razer BlackShark V3 Pro for Xbox hardware notes

For the planned Game/Chat balance and mic mute tests, see [Balance and mute research](balance-and-mute.md).

## Receiver compatibility

These observations apply to the Xbox model's 2.4 GHz USB receiver on Windows. The [detector](../src/platform.rs) matches Razer vendor ID `1532`, product ID `0A55`, and HID interface `05`. The [reply decoder](../src/receiver_report.rs) expects this receiver's report format. These are model identifiers shared by devices, not individual endpoint IDs.

The probe reports `Disconnected` when USB enumeration succeeds but finds no matching receiver. Multiple matching receivers produce `Unknown`. Neither result establishes the state of a different headset.

## First observation

On the development PC, the user confirmed the headset was **powered off with the receiver plugged in**. The [playback inspector](../examples/outputs.rs) reported these devices.

| Windows playback name | State | Default roles at the time |
| --- | --- | --- |
| Speakers (BlackShark V3 Pro XBOX - Game) | Active | None |
| Speakers (BlackShark V3 Pro XBOX - Chat) | Active | Communications |
| Speakers (Realtek(R) Audio) | Active | Console and Multimedia |

Windows also remembered a separate pair named `BlackShark V3 Pro XBOX USB - Game` and `BlackShark V3 Pro XBOX USB - Chat`. Both were marked `not present`. A monitor was also available for playback.

This rules out two shortcuts. Checking whether Game and Chat are active would route sound to a powered-off headset. Matching the word "Speakers" could select the headset itself. The Realtek output is the likely fallback on this PC. The user should be able to select it explicitly.

## How to compare states

Run the following command from the repository root after each change. It reads playback defaults, friendly names, states, and endpoint IDs. Keep the IDs local.

```powershell
cargo run --locked --example outputs -- --all
```

1. Leave the receiver plugged in and power off the headset. Wait for the wireless link to drop.
2. Turn the headset on and wait for it to reconnect. Compare both BlackShark entries and their IDs with step 1.
3. Turn the headset off again without touching the receiver. Check for a repeatable change.
4. Unplug the receiver, then plug it back in with the headset still off. Record how this differs from step 3.

The inspector takes one snapshot per run. Use the headset's power and 2.4 GHz connection status to label each capture.

## Power and receiver comparison

On December 12, 2026, we ran the comparison on the development PC with the BlackShark V3 Pro for Xbox receiver.

| Headset and receiver | Wireless Game and Chat | Console and Multimedia | Communications |
| --- | --- | --- | --- |
| Headset off, receiver plugged in | Both active | Realtek | Chat |
| Headset on and linked | Both active | Realtek | Chat |
| Headset off again, receiver plugged in | Both active | Realtek | Chat |
| Receiver unplugged with headset off | Both not present | Realtek | Realtek |
| Receiver reinserted with headset off | Both active | Realtek | Chat |

Each wireless endpoint kept the same ID across all five snapshots. Windows listed the separate wired USB pair as `not present` throughout. The receiver's vendor HID interfaces also remained present across the headset power cycle. Windows changed the Communications default during removal and reinsertion while the inspector only read it.

## Receiver status query

The Xbox receiver exposes a vendor HID collection on USB interface 5. A single battery GET (`0x21`) on that collection returned `0xFF` with the headset off and an in-range percentage with the 2.4 GHz link up. Segue retains the percentage from the same reply used to observe the link. It reports `Unknown` on failed, invalid, or stale reads. A successful USB enumeration that shows the receiver is absent yields `Disconnected`.

```powershell
cargo run --locked --example connection
```

Use `-- --interactive` to request another sample after each settled hardware change. The probe sends one query per sample. A [report on the related BlackShark V3](https://github.com/HeyOkay/HaloBattery/issues/292) describes link resets during frequent polling. The [protocol notes for the V3 Pro family](https://github.com/RiskRunner0/blackshark-linux/blob/master/crates/protocol/src/lib.rs) identify the battery GET, and the reply format here comes from the Xbox receiver on this PC.

The receiver uses the same response transaction byte for different request values. The probe allows one query at a time in the process, opens a fresh shared handle, flushes queued input, and validates the reply within a short window. Concurrent Synapse queries and automatic monitoring cadence still need verification.

The Rust diagnostic reported `Connected` when started with the headset already linked. It reported `Unknown` when the sandbox denied access to the HID collection.

On December 13, 2026, the user tested the interactive Rust diagnostic with the Xbox receiver. The first sample with the headset off was `Disconnected`. All three power cycles reported `Connected` after linking and `Disconnected` after power-off.

With the headset off, removing and reinserting the receiver each produced `Disconnected`. Turning the headset back on produced `Connected`. With the diagnostic left running across Windows sleep, a fresh sample after resume reported `Connected` with the headset on and `Disconnected` with it off. These checks did not exercise a delayed reply to a query already in progress during sleep.

## Battery observations

On December 26, 2026, the Xbox receiver reported 52% unplugged and 52% with the charging light on. A later sample showed 53%. After the user confirmed unplugging, the reading was 55%. The validated battery replies had a one-byte payload. No distinct charging flag was observed. The 60-second passive capture contained only battery replies, but the unplug time was not confirmed within that window. The percentage update interval remains unverified.

A subsequent test used a separate charging GET (`0x2A`) identified in the [HeadsetControl protocol notes](https://github.com/Sapd/HeadsetControl/issues/661). On this Xbox receiver the validated one-byte reply was 0 unplugged, 1 on two reads with the charging light on, then 0 again after unplugging. The percentage stayed at 52% across plug-in. This verifies the charging flag independently of the percentage. Behavior at full charge and sustained polling with Synapse remain unverified.

With the headset linked, run `cargo run --locked --example connection -- --charging` once per settled state. Check unplugged, charging, then unplugged again. In Segue verify the bolt appears and clears in Overview and the tray without changing playback. An invalid or missing reply means charging is unknown.

## Routing preview

With the headset connected, the preview proposed moving Console and Multimedia from Realtek to BlackShark Game. Communications already used BlackShark Chat. After power-off and refresh, the only proposed change was moving Communications to Realtek. Windows defaults stayed the same in both previews.

After restarting the app, the user confirmed that Game, Chat, and Realtek speakers were still selected.

## Playback switching test

On December 13, 2026, setting Console through the undocumented PolicyConfig interface also moved Multimedia on this PC. Communications stayed on Chat. The test stopped on this unexpected pairing and restored the originals. The revised test accepts paired changes only when both media roles match the plan.

Using simulated connection states with real Windows writes, the test verified Game/Game/Chat, then Realtek for all three roles. Both the test and the separate playback inspector confirmed restoration to Realtek/Realtek/Chat. No audio playback or continuous wireless monitoring was tested in this check.

## Automatic switching observations

With 15-second polling, the user confirmed speaker fallback, headset reconnection, and preservation of a manual speaker selection across sleep and resume. A subsequent headset power cycle restored Game playback.

With 3-second polling, the user estimated that speaker fallback took under three seconds and reconnection took about three seconds. No interruptions were reported during initial listening. Long-term stability and concurrent Synapse queries remain unverified.

## Tray and simulated startup

With settings closed, playback switched to Realtek on power-off and back to Game on reconnection. Open preserved monitoring and Quit exited cleanly.

The registered command matched the running executable with `--startup`. Launching it manually with the window hidden produced one process. The inspector reported Game/Game/Chat with the headset on, then Realtek for all three roles after power-off without opening settings.

After the user signed out of Windows and back in with the headset off and startup enabled, one instance was running without a settings window. The inspector confirmed Realtek for all three playback roles.

Powering on the headset after sign-in switched playback to Game/Game/Chat in the same background process. After the user disabled startup and signed out and back in, the per-user Run entry was absent and no Headset Switcher process was running.

With startup re-enabled and the headset already on at sign-in, the user saw the tray icon and Windows switched to Game. One process was running. The inspector confirmed Game for Console and Multimedia and Chat for Communications.

## Hardware acceptance checks

The release preflight reported `Connected` from the receiver and validated the saved assignments for both routes. The preflight used read-only diagnostics.

In a follow-up with the headset left connected, the read-only receiver probe returned `Connected` for all 13 samples spaced three seconds apart. Razer App Engine processes were present.

The user confirmed that live headset switching works. The report covers basic switching. Individual acceptance cases and sustained use with Synapse still need recorded results.

On December 14, 2026, with Auto-switch off, unplugging the USB receiver made Segue show the saved Game and Chat outputs as unavailable. Reconnecting the receiver with the headset off restored both output labels. Both changes appeared without a manual refresh, and Windows kept Realtek as the default for all three playback roles.

With Auto-switch still off, selecting BlackShark Game in Windows appeared in Output details without a manual refresh. Console and Multimedia moved to Game and Communications stayed on Realtek. With Auto-switch on and the headset connected, Segue set Game/Game/Chat. A manual change to Realtek for Console and Multimedia persisted across two readbacks seven seconds apart, with Communications still on Chat.

The same Segue process and manual override were present after the first headset-on sleep attempt. The Windows System log showed no sleep or wake event, and the notification observer received no resume callback during that attempt.

In a later manual test, the user confirmed that Segue showed the expected headset state and playback defaults after waking Windows with the headset on and again with it off. The test verified the visible result after wake. The earlier observer did not cover these two passes.

Use the Xbox headset with its 2.4 GHz receiver and a separate fallback speaker device. In Segue, confirm the three assignments and enable Auto-switch. Use **Output details** to observe Console, Multimedia, and Communications. Note your microphone default, volumes, and any app-specific audio routes before testing.

| Check | Expected result |
| --- | --- |
| Power the headset on and off with the receiver plugged in. Play media and use a voice app set to the default communications device. | Headset on routes Console and Multimedia to Game and Communications to Chat. Headset off routes all three roles to speakers. Try both directions. |
| While connected, unplug the receiver, then reconnect it and let the headset link again. | All three roles fall back to speakers. Game/Game/Chat returns once the link and both headset outputs are available. |
| With playback on the headset, disconnect or disable the selected fallback speakers, then power off the headset with the receiver still plugged in. Reconnect or re-enable the speakers. | Segue reports that speakers are missing and preserves the current defaults while the speakers are unavailable. It recovers to speakers once they return. |
| With the headset connected and Auto-switch on, change a Windows playback default manually. Then power-cycle the headset. | Segue keeps the override until the route changes. The power cycle reapplies the configured route. |
| Sleep and resume with Auto-switch on. Repeat with the headset in the other power state. | Segue follows the observed link and available outputs. Watch for duplicate processes, unexpected windows, or repeated switching. |
| With Auto-switch off, connect or remove a playback device and change a Windows playback default. Reopen **Output details** if the window was closed. | The available outputs and displayed defaults refresh without using Segue's refresh button. Auto-switch stays off. |
| Choose **Stop** from the tray around the time of a device check, then power-cycle the headset. | A check already in progress may finish. Subsequent power changes leave defaults alone until Auto-switch is enabled again. Only count the in-flight case if you can tell that a check was active. |
| Enable launch at sign-in and sign in once with the headset on and once with it off. Then disable launch at sign-in and sign in again. | Both enabled sign-ins start quietly and select the expected route. After disabling it, Segue stays closed. |

Compare the microphone default, volumes, and app-specific routes with your baseline when finished. Record the first step that differs from the expected result, the link status Segue showed, and the three playback destinations. Keep endpoint IDs and raw device dumps local.
