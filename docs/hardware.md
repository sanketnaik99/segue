# Razer BlackShark V3 Pro for Xbox hardware notes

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

The Xbox receiver exposes a vendor HID collection on USB interface 5. A single battery GET (`0x21`) on that collection returned `0xFF` with the headset off and an in-range percentage with the 2.4 GHz link up. The probe interprets the new reply as a link observation and discards the percentage. It reports `Unknown` on failed, invalid, or stale reads. A successful USB enumeration that shows the receiver is absent yields `Disconnected`.

```powershell
cargo run --locked --example connection
```

Use `-- --interactive` to request another sample after each settled hardware change. The probe sends one query per sample. A [report on the related BlackShark V3](https://github.com/HeyOkay/HaloBattery/issues/292) describes link resets during frequent polling. The [protocol notes for the V3 Pro family](https://github.com/RiskRunner0/blackshark-linux/blob/master/crates/protocol/src/lib.rs) identify the battery GET, and the reply format here comes from the Xbox receiver on this PC.

The receiver uses the same response transaction byte for different request values. The probe allows one query at a time in the process, opens a fresh shared handle, flushes queued input, and validates the reply within a short window. Concurrent Synapse queries and automatic monitoring cadence still need verification.

The Rust diagnostic reported `Connected` when started with the headset already linked. It reported `Unknown` when the sandbox denied access to the HID collection.

On December 13, 2026, the user tested the interactive Rust diagnostic with the Xbox receiver. The first sample with the headset off was `Disconnected`. All three power cycles reported `Connected` after linking and `Disconnected` after power-off.

With the headset off, removing and reinserting the receiver each produced `Disconnected`. Turning the headset back on produced `Connected`. With the diagnostic left running across Windows sleep, a fresh sample after resume reported `Connected` with the headset on and `Disconnected` with it off. These checks did not exercise a delayed reply to a query already in progress during sleep.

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

## Acceptance checks for the eventual app

- Sign in with the headset on, then repeat with it off. Confirm the [expected defaults](../README.md#planned-behavior) without opening the window.
- Power-cycle the headset with the receiver plugged in. Test ordinary playback and a call that uses the default communications device.
- Unplug the receiver while connected. Confirm that all three roles move to the selected speakers.
- Repeat after sleep and resume. Check for duplicate processes, repeated switching, and unexpected windows.
- Make the speakers unavailable. Confirm the app leaves other outputs alone and explains the missing selection.
- Confirm microphone defaults, volume, and explicit per-app routes are unchanged.
