# Segue

Segue is a Windows app that automatically switches playback between your **Razer BlackShark V3 Pro for Xbox** and your speakers. It checks the headset’s wireless connection because Windows can still show both headset outputs as available when the headset is off.

## What it does

With Auto-switch enabled, Segue checks the wireless link every three seconds and sets the Windows playback defaults when the headset connects or disconnects.

| Headset | Games, system sounds, music and video | Voice calls |
| --- | --- | --- |
| Connected and ready | Game | Chat |
| Powered off or disconnected | Speakers | Speakers |

You can choose your fallback speakers, preview the routing before enabling it, and compare the current Windows defaults with the expected outputs. Segue runs in the system tray and can start automatically at Windows sign-in.

## Install and set up

1. Download `Segue.exe` from [GitHub Releases](https://github.com/sanketnaik99/razer-headset-switcher/releases) when a Windows release is available. Keep it in a folder you plan to use long term, particularly if you enable launch at sign-in. To build from source, see [Development](docs/development.md).
2. Connect the Xbox headset’s 2.4 GHz receiver and open Segue. In **Audio outputs**, review the suggested Game and Chat outputs and choose your fallback speakers.
3. Select **Save & enable auto-switch** to start switching, or **Save only** to keep the current Windows defaults and review the route first.

## Troubleshooting and exit

- If switching pauses, choose **Check outputs**. Reconnect the receiver or the missing playback device, then refresh or reselect an unavailable output.
- If an app plays through a different device, check its audio settings for an explicit output and use **Output details** in Segue to compare the Windows defaults.
- To exit, right-click the tray icon and choose **Quit Segue**. To prevent future launches at sign-in, use **Settings → Preferences → Disable at sign-in**.

## Current limitations

- Automatic detection supports only the Xbox model with its **2.4 GHz USB receiver** and separate Game and Chat outputs. Bluetooth, wired USB, and other headsets are unsupported. Speakers can be any brand.
- Choosing another headset in the output picker leaves detection tied to the Xbox receiver. If that receiver is absent, Segue treats the headset as disconnected and may switch to speakers.
- If the connection is unknown or a required output is missing or ambiguous, Segue leaves the current defaults unchanged.
- Segue changes playback defaults only. Microphones, volume, and app-specific settings stay unchanged. Apps pinned to a particular device may keep playing through it.
- Stopping Auto-switch or quitting Segue leaves the last playback defaults in place.

[Using Segue](docs/usage.md) · [Development](docs/development.md) · [Releases](docs/releases.md)
