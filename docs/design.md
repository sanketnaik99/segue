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

**Windows workers.** A background thread owns the endpoint and power notification registrations. Callbacks record that playback devices, playback defaults, or the system power state changed. The app combines nearby events and serializes playback and receiver checks on background workers. It reads each playback role with [GetDefaultAudioEndpoint](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immdeviceenumerator-getdefaultaudioendpoint) using `eRender`. A playback-only refresh updates the display. Auto-switch evaluates routing on the next fresh receiver sample, keeping the three-second interval between automatic checks. The app also samples on launch, resume, and when assignments are saved.

**Routing policy.** A pure Rust function should take the link state, selected outputs, available devices, and actual defaults. Return only the changed roles or a reason to wait. Run it at startup, on resume, on relevant device or link changes, and after a settings change. A default change alone should refresh the display without undoing a manual choice.

**Windows default changes.** The current example only reads defaults. Evaluate a separate mechanism to set each role and verify it on the target Windows version. Re-read all three defaults after changes. If a write fails, report the actual result and avoid a retry loop.

**Startup and lifetime.** On Windows, GPUI uses `QuitMode::Explicit`. The tray task retains the settings entity and keeps processing device events when the window closes. Open recreates or activates the window. Quit stops scheduling checks, waits for pending device work, and unregisters the notifications. A session-local named event forwards a second manual launch to the running instance.

**Sign-in.** The opt-in setting registers the quoted executable path with `--startup` in the current user's Windows Run key. This launch opens no window. Automatic switching starts only when the registration matches this executable and all three assignments are saved. A fresh manual launch starts in preview mode.

## Segue Studio

**Segue** is the chosen app name. **Studio** is the visual direction. The tagline is “Seamless audio switching.” The window and tray share the [Segue icon](../assets/segue.ico). The executable name and existing settings and sign-in identifiers remain unchanged for compatibility.

![Approved Segue Studio concept showing the connected headset and Game and Chat defaults](segue-studio.png)

Use this generated mockup as the composition and lighting reference. Build the controls and text in GPUI. Verify the Xbox model's appearance before preparing the final product artwork.

- **Header.** Pair the two-tone S with the Segue wordmark. Keep Auto-switch and Settings within reach. Use the S alone on Pine Teal for the Windows icon and simplify it for the tray.
- **Main view.** Show the confirmed Windows destination first, then the device name and a separate headset link indicator. Set the product against a soft sage spotlight with a grounded shadow. Keep the background quiet.
- **Footer.** Summarize games and media alongside calls. Output details reveals all three Windows roles. If Console and Multimedia differ, show the split instead of combining them under Game.
- **Motion.** Crossfade horizontally over 460 ms. The headset exits left as the speakers enter from the right. Reverse the path for the return trip. Move each product and its shadows together by 9% of the scene width, keeping height and scale fixed. Keep labels current immediately. Skip motion on initial display, repeated reads and reduced motion. Leave the scene still at rest.

### Studio lighting

Use the [backdrop](../assets/studio/backdrop.png) to fill the product area between the header and footer. Clip to that area. Draw the [glow](../assets/studio/glow.png), then one [shadow](../assets/studio/shadow.png) per object, then the transparent product. Use normal alpha blending. Keep the backdrop still and interpolate the glow as the destination changes.

These measurements match the 24:13 preview. Centers are percentages from the top left. Widths and heights are percentages of the product area, including transparent padding. Preserve the square product canvases when resizing.

| Layer | Headset center | Headset size | Speakers center | Speakers size |
| --- | --- | --- | --- | --- |
| Glow | 71%, 52% | 77% × 166% | 68%, 52% | 88% × 166% |
| Shadow | 71%, 92% | 64% × 22% | 56%, 88% and 81%, 88% | 44% × 24% each |
| Product | 68%, 45% | 58% × 107.08% | 68.5%, 52% | 54% × 99.69% |

Run [studio-lighting.ps1](../tools/studio-lighting.ps1) in a fresh Windows PowerShell session to regenerate all three PNGs. The generator uses a fixed seed for the subtle grain.

## Step 5 color palette

Use these colors across the main view, setup, settings and interaction states.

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
