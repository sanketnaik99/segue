# Game/Chat balance and mic mute research

Scope this first pass to the BlackShark V3 Pro for Xbox over its 2.4 GHz receiver in PC mode. Segue already assigns the two playback endpoints to Windows roles. The open question is which headset controls Windows can observe. See the [verified receiver and endpoint behavior](hardware.md).

## What the sources establish

- Razer documents a configurable balance control on the headset, a Game/Chat Balance slider in Synapse, and a physical mic mute toggle. The guide shows Max Game, Balanced, and Max Chat. It does not specify how these controls map to Windows endpoint state. [Xbox master guide, PDF pages 20, 22, and 30](https://dl.razerzone.com/master-guides/RazerSynapse4/BLACKSHARKV3PROFORXBOX-00002638-en.pdf)
- Windows exposes volume and mute per render or capture endpoint through `IAudioEndpointVolume`. `QueryHardwareSupport` reports which controls the endpoint exposes as hardware-backed. A device can cut its mic signal without exposing the physical toggle as Windows endpoint mute. Use a local recording to check the signal independently of the mute flag. [Microsoft EndpointVolume API](https://learn.microsoft.com/en-us/windows/win32/coreaudio/endpointvolume-api)
- The [community protocol module](https://github.com/RiskRunner0/blackshark-linux/blob/master/crates/protocol/src/lib.rs) that informed Segue's battery query supplies no identified balance or mute operation for the Xbox receiver. The existing [receiver probe](../src/platform.rs) establishes link state and does not establish either control's state.

## First hardware pass

Use the linked Xbox headset with the boom mic attached. Turn Segue Auto-switch off and note the firmware and Synapse versions, active profile, dial assignment, physical mute position, and current balance. Use two distinct, steady playback sources explicitly assigned to the wireless Game and Chat outputs. Select the wireless mic explicitly in a local recorder and avoid live calls during the mute test.

Run the read-only Core Audio probe from the repository root.

```powershell
cargo run --locked --example endpoint_controls -- --interactive
```

The first sample lists all active playback and capture endpoints by friendly name, with Windows volume (0 to 1), mute, and hardware support flags. Find the wireless Game and Chat rows under Playback and the wireless microphone under Capture. After each change settles, press Enter to take another sample. Enter `q` to quit. Omit `--interactive` for a single sample.

For each step, compare those three rows and note the audible mix or local recording result and the Synapse display if available.

| Change one control at a time | Compare |
| --- | --- |
| Move the headset balance control through center and both extremes with Synapse open | Check both audible streams, both Windows playback levels, and whether Synapse follows the headset. |
| Move the Synapse balance slider through the same positions | Check whether the same audible and Windows changes occur. |
| Toggle physical mute on, off, and on during a local recording | Check whether the mic signal cuts and returns, and whether Windows capture mute follows the toggle. |
| With physical mute off, toggle Windows mute on that capture endpoint | Verify that the recorder and endpoint reading respond to Windows mute. Restore the original Windows mute state before continuing. |
| Repeat the hardware-control tests with Synapse closed | Record whether Razer background processes are still present and compare the results with the first pass. |

Restore the starting control positions and compare the playback and recording defaults with the baseline.

## How to interpret the results

- If the audible mix changes while both Windows endpoint levels stay fixed, the Windows volume readings cannot represent native balance. Investigate how Synapse exchanges balance state with this exact receiver before designing a native slider. A Windows-only balance control would instead change the two endpoint levels.
- If the physical toggle cuts the recording while Windows mute stays fixed, treat Windows mic mute and physical mic mute as separate states. A Windows mute indicator can report its own state. A physical mute indicator needs a verified state source, since silence can also come from a quiet room or a missing mic.
- If either Windows state mirrors the physical controls, verify it after reconnect and with Synapse closed before relying on it. If Windows cannot observe the state, an investigation of vendor traffic can start with one passively observed change at a time. Establish the device and report direction before considering any additional receiver queries.

## First probe results

Seven Windows snapshots from the user's BlackShark V3 Pro for Xbox run returned identical endpoint readings. Game stayed at 0.52, Chat at 0.64, and the microphone at 0.90. All three reported `muted=false` and advertised hardware support for volume and mute.

The user reported changing headset controls during testing. The snapshots lack per-sample control positions, audible mix observations, and a local mic recording result. Those observations are needed to confirm whether the physical controls affected the audio while the Windows readings stayed fixed.

## Passive HID test

With the headset linked, turn Segue Auto-switch off and run this from the repository root.

```powershell
cargo run --locked --example hid_listener -- 30
```

The listener opens the vendor HID control collection on interface 05 and prints each input report with its elapsed time. It sends no commands. Take separate runs for idle, physical mute, and the balance dial. In the mute run, toggle four times with a few seconds between toggles. In the balance run, move through both extremes and center with pauses at each position. Note when each change occurred and keep raw reports local.

A two-second smoke test opened the collection and completed with zero reports. It did not include physical control changes. Zero reports during a control test would establish only that the listener saw no input reports on this collection during that window.

### Observed control reports

The user labeled all five reports from a 30-second passive capture on interface 05. Each report began with report ID `0x02`. Byte offsets below are zero-based and include the report ID.

| Headset action | Elapsed | Byte 10 | Byte 13 |
| --- | ---: | --- | --- |
| Mute mic | 4.101 s | `0x55` | `0x01` |
| Unmute mic | 11.964 s | `0x55` | `0x00` |
| Move balance toward Chat | 19.383 s | `0x5C` | `0x0B` |
| Move balance farther toward Chat | 27.244 s | `0x5C` | `0x0C` |
| Move balance farther toward Chat | 28.784 s | `0x5C` | `0x0D` |

These reports give a candidate mic mute state and a balance value that increases toward Chat.

A later marked dial sweep captured all 21 values in byte 13 of the `0x5C` report. The value changes by one per step. Both passes through center reported `0x0A`.

| Dial position | Byte 13 | Decimal |
| --- | --- | ---: |
| Max Game | `0x00` | 0 |
| Center | `0x0A` | 10 |
| Max Chat | `0x14` | 20 |

### Power-on capture

A separate headset power cycle with the USB receiver left plugged in produced a burst of incoming reports starting at 113.333 s, after the Power Off marker at 104.407 s. The passive listener sent no requests. The capture shows incoming reports only, so it cannot identify whether another process requested them.

- Balance command `0x5C` reported `0x14` at 114.931 s and repeated that value later. It matches the Max Chat position marked before power-off.
- Mic mute command `0x55` reported `0x01` at 115.103 s and repeated that value later. The last physical-style mute report before the Power Off marker carried `0x00`, so this trace alone leaves the reason for the post-power-on value unresolved.
- These power-on reports had byte 9 set to `0x80` and byte 11 set to `0x01`. The observed physical-control reports used `0x00` and `0x02` respectively. Both command codes also carried `0xFF` in the power-on burst. That value lies outside both observed control ranges and should leave the state unknown when no valid value is available.

The capture shows that current-looking values can arrive during power-on on this setup. The source of the apparent readbacks remains unverified.

### One-shot readback

```powershell
cargo run --locked --example headset_controls
```

The diagnostic sends the balance and mic mute GETs in sequence using the same framing as the battery GET. On the already-linked Xbox headset, the first run returned balance 10 (center) and physical mute on. An out-of-range value or missing reply leaves that control unknown.

Segue uses this readback on its background worker at launch with a connected headset, when it detects a new connection, and when the user refreshes devices. A passive worker listens for validated physical-control reports and updates the connected view as they arrive. A disconnected or unknown link clears the values.

### Map balance and reconnect

```powershell
cargo run --locked --example hid_listener -- 120 --markers
```

Start with the headset linked and the dial away from either extreme. Move to Max Game, then sweep through center to Max Chat one step at a time. Pause briefly between steps and enter `Max Game`, `Center`, and `Max Chat` after reaching each position. Sweep back toward center and mark it again to check repeatability.

Leave the balance one or two steps toward Chat from center, mute the mic, and enter `Before power off`. Power off the headset with the USB receiver still plugged in. Wait for the link to drop, enter `Powering on`, then power the headset back on. Once linked, enter `Reconnected` and wait five seconds before touching either control. Finally, move the dial one step and toggle mute, marking each action. Compare any reports from the reconnect window with the last observed settings before power-off and the first reports from deliberate changes afterward.

## Receiver traffic test

Use [USBPcap with Wireshark](https://desowin.org/usbpcap/tour.html) to capture traffic for the Xbox receiver (`1532:0A55`). Stop Segue's receiver polling and leave Synapse open on the headset page. Keep playback and recording idle. Select the receiver in USBPcap's device options and keep captures local.

1. Take a short idle capture to identify recurring Synapse queries.
2. In a fresh capture, toggle only physical mic mute four times, pausing three seconds between toggles. Look for a receiver-to-host HID report or response field that alternates with the switch.
3. In a separate capture, move the physical balance dial between its extremes twice, pausing at center each time. Compare with a separate pass using the Synapse balance slider. A host-to-receiver write from Synapse can identify a control even if the physical dial generates no matching report in the trace.
4. Repeat any candidate pattern before treating it as a state field. Record the interface, direction, report ID, changing bytes, and control positions. An event that simply repeats on every action can indicate a button press without revealing current state.
