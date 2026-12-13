# How switching should work

This is the implementation plan. The [first hardware check](hardware.md) established that Windows can expose both playback devices while the headset is off.

## Supported hardware

The Windows playback picker and routing policy use endpoint IDs. Wireless detection is specific to the [Razer BlackShark V3 Pro for Xbox receiver](hardware.md#receiver-compatibility). Selecting a different output does not change which receiver the app monitors.

Supporting another headset requires a verified way to detect its connection and associate it with the selected outputs. A headset with one playback output would also need a routing option that lets Game and Chat share a device.

## Routing decisions

The app needs two independent facts. Is the headset linked to the receiver? Which of the three chosen playback devices are available? Evaluate the following rules after device changes settle.

| Wireless state | Available outputs | Action |
| --- | --- | --- |
| Connected | Game and Chat | Set Console and Multimedia to Game, Communications to Chat |
| Connected | Game or Chat missing | Wait for both, then report the missing output if it stays unavailable |
| Disconnected, including confirmed receiver removal | Chosen speakers | Set all three roles to the speakers |
| Disconnected | Speakers unavailable | Preserve defaults and show which output is missing |
| Unknown | Any | Preserve defaults and show that connection status is unknown |

These are proposed defaults. A failed device query means unknown. A partial headset pair can be temporary during reconnect. Avoid redirecting a private call to speakers during that interval.

## Components

**GPUI settings window.** Let the user choose Game, Chat, and fallback speakers from playback devices. Show the connection state, current defaults, and any action needed. Save the three opaque endpoint IDs per user. If a saved device disappears after a driver change, offer reselection. Use friendly names for display.

**Windows worker.** Own COM initialization, device enumeration, notification registration, and cleanup on a background thread. Read each playback role with [GetDefaultAudioEndpoint](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immdeviceenumerator-getdefaultaudioendpoint) using `eRender`. Keep [IMMNotificationClient callbacks](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nn-mmdeviceapi-immnotificationclient) short and nonblocking. Queue a refresh and combine bursts of events. Feed headset link observations into the same worker.

**Routing policy.** A pure Rust function should take the link state, selected outputs, available devices, and actual defaults. Return only the changed roles or a reason to wait. Run it at startup, on resume, on relevant device or link changes, and after a settings change. A default change alone should refresh the display without undoing a manual choice.

**Windows default changes.** The current example only reads defaults. Evaluate a separate mechanism to set each role and verify it on the target Windows version. Re-read all three defaults after changes. If a write fails, report the actual result and avoid a retry loop.

**Startup and lifetime.** On Windows, GPUI uses `QuitMode::Explicit`. The tray task retains the settings entity and its monitoring timer when the window closes. Open recreates or activates the window. Quit cancels the timer and waits for pending device work. A session-local named event forwards a second manual launch to the running instance.

**Sign-in.** The opt-in setting registers the quoted executable path with `--startup` in the current user's Windows Run key. This launch opens no window. Automatic switching starts only when the registration matches this executable and all three assignments are saved. A fresh manual launch starts in preview mode.

## Step 5 color palette

Use this palette throughout the settings redesign. The [Windows icon](../assets/headset.ico) uses Dry Sage headphones and Dust Grey arrows on Pine Teal. The same artwork appears in the tray and window.

| Color | Hex | Suggested role |
| --- | --- | --- |
| Dust Grey | `#DAD7CD` | Primary text on dark backgrounds |
| Dry Sage | `#A3B18A` | Highlights and selected controls |
| Fern | `#588157` | Accents and decorative details |
| Hunter Green | `#3A5A40` | Panels and secondary surfaces |
| Pine Teal | `#344E41` | Main background and dark text on light controls |

Check text and control contrast at the intended size. Pair state colors with labels or symbols.

## Implementation order

Follow the [task checklist](tasks.md) for milestones, dependencies, and verification steps.
