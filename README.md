# Segue

Segue is a Windows app that automatically switches playback between your **Razer BlackShark V3 Pro for Xbox** and your speakers. It checks the headset’s wireless connection because Windows can still show both headset outputs as available when the headset is off.

## What it does

With Auto-switch enabled, Segue checks the wireless link every three seconds and sets the Windows playback defaults when the headset connects or disconnects.

| Headset | Games, system sounds, music and video | Voice calls |
| --- | --- | --- |
| Connected and ready | Game | Chat |
| Powered off or disconnected | Speakers | Speakers |

You can choose your fallback speakers, preview the routing before enabling it, and compare the current Windows defaults with the expected outputs. Segue runs in the system tray and can start automatically at Windows sign-in.

## Current limitations

- Automatic detection supports only the Xbox model with its **2.4 GHz USB receiver** and separate Game and Chat outputs. Bluetooth, wired USB, and other headsets are unsupported. Speakers can be any brand.
- Choosing another headset in the output picker leaves detection tied to the Xbox receiver. If that receiver is absent, Segue treats the headset as disconnected and may switch to speakers.
- If the connection is unknown or a required output is missing or ambiguous, Segue leaves the current defaults unchanged.
- Segue changes playback defaults only. Microphones, volume, and app-specific settings stay unchanged. Apps pinned to a particular device may keep playing through it.
- Stopping Auto-switch or quitting Segue leaves the last playback defaults in place.

[Using Segue](docs/usage.md) · [Development](docs/development.md) · [Releases](docs/releases.md)
