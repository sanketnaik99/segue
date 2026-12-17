# Segue

Segue is a Windows app that automatically switches playback between your **Razer BlackShark V3 Pro for Xbox** and your speakers. It checks the headset’s wireless connection because Windows can still show both headset outputs as available when the headset is off.

![Segue Studio showing the connected headset, with Game for media and Chat for calls](docs/screenshots/studio-headset.jpg)

## What it does

With Auto-switch enabled, Segue checks the wireless link every three seconds and sets the Windows playback defaults when the headset connects or disconnects.

| Headset | Games, system sounds, music and video | Voice calls |
| --- | --- | --- |
| Connected and ready | Game | Chat |
| Powered off or disconnected | Speakers | Speakers |

You can choose your fallback speakers, preview the routing before enabling it, and compare the current Windows defaults with the expected outputs. Segue runs in the system tray and can start automatically at Windows sign-in.

Segue refreshes playback devices and defaults when Windows reports changes and checks the headset after Windows resumes from sleep.

When the headset is connected, Segue shows its Game/Chat balance and physical mic mute state. It reads both at launch, when it detects a connection, and when you use **Refresh devices**. Physical changes appear as the receiver reports them.

| Speaker fallback | Paused switching |
| --- | --- |
| ![Studio shows Speakers as the Windows default after the headset disconnects](docs/screenshots/studio-speakers.jpg) | ![Studio keeps playback on speakers and offers Check outputs while the wireless link is unknown](docs/screenshots/studio-paused.jpg) |

## Install and set up

1. Download `Segue.exe` from the [latest GitHub release](https://github.com/sanketnaik99/segue/releases/latest). Keep it in a folder you plan to use long term, particularly if you enable launch at sign-in. To build from source, see [Development](docs/development.md).
2. Connect the Xbox headset’s 2.4 GHz receiver and open Segue. In **Audio outputs**, review the suggested Game and Chat outputs and choose your fallback speakers.
3. Select **Save & enable auto-switch** to start switching, or **Save only** to keep the current Windows defaults and review the route first.

| Choose fallback speakers | Compare playback defaults |
| --- | --- |
| ![Device picker shows available outputs and labels the devices already assigned to Game and Chat](docs/screenshots/choose-fallback-speakers.jpg) | ![Output details shows the current speakers and proposed Game and Chat defaults for each Windows role](docs/screenshots/compare-playback-defaults.jpg) |

These screenshots come from Segue running on Windows in preview mode with simulated devices.

Use **Settings → Preferences → Check for updates** to see if a newer Windows release is available. See [Updating Segue](docs/usage.md#updating-segue) for replacement steps.

## Themes

In Segue v0.4.2 or later, open **Settings → Preferences → Theme** and choose from these themes:

- Segue (default)
- Deep Sea
- Midnight Purple
- Monochrome Beach
- Slate & Teal
- Chocolate Stack
- Woodland Camp

Segue saves your selection and applies it to Studio, Settings, the tray panel, and the Game/Chat overlay. The logo in the title bar and tray panel and the Windows notification-area icon follow the selected theme.

## Troubleshooting and exit

- Turn on **Settings → Preferences → Game/Chat overlay** while using Segue minimized or in the tray. The full overlay appears for two seconds after a balance or mute change, and the mic badge stays visible while muted. The overlay appears in the bottom-right corner of the foreground app’s display and lets mouse input pass through. It uses a topmost Windows window for desktop apps and windowed or borderless games. Exclusive fullscreen can cover it.

- If switching pauses, choose **Check outputs**. Reconnect the receiver or the missing playback device, then refresh or reselect an unavailable output.
- If an app plays through a different device, check its audio settings for an explicit output and use **Output details** in Segue to compare the Windows defaults.
- To exit, right-click the tray icon and choose **Quit Segue**. To prevent future launches at sign-in, turn off **Launch at Windows sign-in** in **Settings → Preferences**.

## Current limitations

- Automatic detection supports only the Xbox model with its **2.4 GHz USB receiver** and separate Game and Chat outputs. Bluetooth, wired USB, and other headsets are unsupported. Speakers can be any brand.
- Choosing another headset in the output picker leaves detection tied to the Xbox receiver. If that receiver is absent, Segue treats the headset as disconnected and may switch to speakers.
- If the connection is unknown or a required output is missing or ambiguous, Segue leaves the current defaults unchanged.
- Segue changes playback defaults only. Microphones, volume, and app-specific settings stay unchanged. Apps pinned to a particular device may keep playing through it.
- Stopping Auto-switch or quitting Segue leaves the last playback defaults in place.

[Using Segue](docs/usage.md) · [Development](docs/development.md) · [Releases](docs/releases.md)
