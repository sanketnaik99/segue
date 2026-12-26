# Segue

Segue is a Windows app that switches playback between your **Razer BlackShark V3 Pro for Xbox** and your speakers. It checks the headset’s wireless link because Windows can still list both headset outputs as available after the headset powers off.

![Segue Studio shows the connected headset, Game and Chat outputs, a balance meter, and the mic mute badge](docs/screenshots/studio-headset.jpg)

## Automatic playback switching

| Headset state | Games, system sounds, music, and video | Voice calls |
| --- | --- | --- |
| Connected | Game | Chat |
| Powered off or disconnected | Speakers | Speakers |

- Choose your Game, Chat, and fallback speaker outputs. Segue suggests Game and Chat when it finds a unique match. **Output details** compares the current and proposed Console, Multimedia, and Communications defaults before you enable switching.
- Studio shows the current Windows playback destination and the wireless link separately. Use **Refresh** to take a new reading. With **Auto-switch** enabled, Segue checks the headset every three seconds, refreshes playback information when Windows reports changes, and checks the headset again after resume.
- If the wireless state is unknown or a required output is missing or ambiguous, Segue pauses and keeps the current Windows defaults. Choose **Check outputs** to review the setup. A manual Windows default change alone leaves your new defaults in place.

| Speaker fallback | Paused switching |
| --- | --- |
| ![Studio shows speakers as the Windows default after the headset disconnects](docs/screenshots/studio-speakers.jpg) | ![Studio keeps playback on speakers while the wireless link is unknown](docs/screenshots/studio-paused.jpg) |

## Install and set up

1. Download `Segue.exe` from the [latest GitHub release](https://github.com/sanketnaik99/segue/releases/latest) and keep it in a folder you plan to use long term. For source builds, see [Development](docs/development.md).
2. Connect the Xbox headset’s 2.4 GHz USB receiver and open Segue. In **Audio outputs**, review the suggested Game and Chat devices and choose your fallback speakers.
3. Choose **Save & enable auto-switch** to start switching, or **Save only** to keep the current Windows defaults and review the route first.

| Choose fallback speakers | Compare playback defaults |
| --- | --- |
| ![The speaker picker shows available outputs and marks the devices assigned to Game or Chat](docs/screenshots/choose-fallback-speakers.jpg) | ![Output details compares the current speakers with the proposed Game and Chat defaults by Windows role](docs/screenshots/compare-playback-defaults.jpg) |

To update manually, quit Segue, replace the executable in the same folder, and reopen it. See [Updating Segue](docs/usage.md#updating-segue) for details.

## System tray and Windows sign-in

- Close the window to keep Segue running in the notification area. Single-click the tray icon for a compact panel with playback and link status and controls to review or stop switching. Double-click the tray icon or launch Segue again to reopen the existing window. Right-click the icon for the Windows menu and **Quit Segue**.
- Turn on **Launch at Windows sign-in** in **Settings → Preferences** to start quietly with Auto-switch and your saved outputs. This setting is off by default. Windows launches the executable from the path you registered.

## Headset controls and overlay

- When connected, Studio shows the physical Game/Chat balance and microphone mute state. Segue reads them at launch, on reconnect, and when you choose **Refresh devices**, and reflects physical changes as the receiver reports them.
- Enable **Game/Chat overlay** in **Preferences** to see changes while Segue is minimized or in the tray. The full overlay appears for two seconds after a balance or mute change. The mic badge stays visible while the mic is muted. The overlay follows the foreground app’s display and lets mouse input pass through.
- Choose **Classic**, **Compact**, **Split**, or **Numeric** from the **Overlay style** dropdown. Numeric shows where the dial sits as complementary Game and Chat percentages.
- Pick a screen corner and type the horizontal and vertical offsets in pixels or the background opacity as a percentage from 20% to 100%. Press Enter, press Tab, or click outside the field to apply the value. Use the − and + buttons for single-step changes or Shift-click to change a value by 10.
- **Preview overlay** shows the selected style for eight seconds on the display with Preferences, even with the overlay off or the headset disconnected. You can change the style, position, and opacity while it’s visible. **Reset overlay appearance** restores Classic, the bottom-right corner, 12 px offsets, and 48% background opacity.

## Themes and accessibility

Choose a theme from the **Theme** dropdown in **Settings → Preferences**. Segue includes the default Segue theme plus Deep Sea, Midnight Purple, Monochrome Beach, Slate & Teal, Chocolate Stack, and Woodland Camp. The saved theme applies to Studio, Settings, the tray panel, and the overlay, including the Segue logo and notification-area icon.

Segue supports keyboard navigation and follows the Windows animation preference. Turn off Windows animation effects to skip product transitions and control animations.

| Theme dropdown | Overlay preferences |
| --- | --- |
| ![Preferences with the Theme dropdown open and all seven themes listed](docs/screenshots/theme-dropdown.jpg) | ![Overlay preferences showing the style dropdown, corner selection, editable offset and opacity fields, and the Preview overlay button](docs/screenshots/overlay-preferences.jpg) |

Screenshots were captured from Segue on Windows using simulated devices.

## Current limitations

- Automatic detection supports the Xbox model through its **2.4 GHz USB receiver**. Bluetooth, wired USB, and other headsets are unsupported. Speakers can be any brand. Selecting another headset in the output picker still ties detection to the Xbox receiver.
- Automatic switching changes Windows playback defaults only. Use the **Microphone** and **Headset** tabs in **Settings** to adjust Windows capture volume/mute and supported BlackShark V3 Pro onboard firmware settings directly. THX Spatial Audio is never bundled; when installed separately, Segue displays its noise cancellation status read-only. Apps with an explicit device selection may keep using it. Stopping Auto-switch or quitting Segue leaves the last playback defaults in place.
- The overlay works on the desktop and in windowed or borderless games. Exclusive fullscreen can cover it.

[Using Segue](docs/usage.md) · [Development](docs/development.md) · [Releases](docs/releases.md)
