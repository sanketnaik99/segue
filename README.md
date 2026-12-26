# Segue

Segue is a Windows audio control center for the **Razer BlackShark V3 Pro for Xbox**. Turn on your headset to move games and calls to their separate outputs. Turn it off to return both to your speakers. Segue checks the wireless link because Windows can still list both headset outputs as available when the headset is off.

![Overview in Nightfall showing headset playback, Game and Chat outputs, balance and the physical mute state](docs/screenshots/studio-headset.jpg)

## Get started

1. Download [Segue.exe from the latest release](https://github.com/sanketnaik99/segue/releases/latest) and keep it in a permanent folder. To run the current source, see [Development](docs/development.md).
2. Connect the Xbox model’s 2.4 GHz USB receiver and open **Outputs**. Review the suggested Game and Chat devices and choose your speakers. Segue only suggests unique matches.
3. Check **Output details** to compare current and proposed defaults. **Save only** keeps your Windows defaults. **Save & enable auto-switch** applies the route and starts monitoring.

| Choose speakers in Juniper | Compare all three Windows roles |
| --- | --- |
| ![Speaker picker with the two assigned headset outputs marked](docs/screenshots/choose-fallback-speakers.jpg) | ![Current and proposed Console, Multimedia and Communications outputs](docs/screenshots/compare-playback-defaults.jpg) |

## Automatic playback switching

| Wireless link | Games and media · Console and Multimedia | Voice calls · Communications |
| --- | --- | --- |
| Connected | Game | Chat |
| Powered off or disconnected | Speakers | Speakers |
| Unknown | Keep current defaults | Keep current defaults |

**Overview** shows actual Windows playback separately from headset connectivity. If a required device is missing or ambiguous, switching pauses and Windows keeps its defaults. Choose **Check outputs** to review the assignments.

| Headset powered off | Wireless link unknown |
| --- | --- |
| ![Speakers handling games and calls](docs/screenshots/studio-speakers.jpg) | ![Switching paused with speaker defaults preserved](docs/screenshots/studio-paused.jpg) |

Auto-switch checks the link every three seconds, refreshes playback information when Windows reports changes, and checks again after resume. With switching off, use **Refresh** for an immediate reading. A manual change in Windows stays in place until the next routing change. Stopping Auto-switch or quitting leaves the last defaults in place.

## Battery monitoring

Overview, the tray panel and the tray tooltip show the last battery percentage reported by the connected headset. Auto-switch updates it with the existing three-second wireless check. With Auto-switch off, Segue still checks every three seconds while Overview or the tray panel is visible. These checks leave playback defaults unchanged. A disconnected or unknown link clears the reading.

In **Preferences > Battery**, low battery warnings are on by default. With Auto-switch running, Segue shows brief warnings at 20% and 10%, even if the Game/Chat overlay is disabled. These warnings reset after the reading rises three points above each threshold. Below 10%, the battery overlay stays visible until the reading reaches 10% or the link is lost. Game/Chat and mute changes briefly take priority. The compact overlay shows a white percentage beside an amber battery icon that turns red at 5% or less. When the Game/Chat overlay is enabled, the mute badge appears alongside it while muted. **Show battery on connection** is optional and off by default. Both use the overlay position and opacity. A lightning bolt replaces the battery icon in Overview, the tray panel and live battery overlays while the receiver reports charging. The tray tooltip also says "charging". Segue makes one additional read-only query per linked receiver check. If that query fails, the battery percentage stays visible without the bolt.

Choose **Preview low battery overlay** in **Preferences > Battery** to see a simulated 8% warning followed by a 5% critical warning, each for four seconds. The preview works with warnings off or the headset disconnected and leaves the live reading unchanged.

## Equalizer

![Speaker equalizer showing the Game preset, preset thumbnails, 10 editable gain points and A/B draft controls](docs/screenshots/equalizer.jpg)

Choose **Speaker** or **Mic** in **Equalizer**. Drag a point to change gain or scroll over its band to fine-tune it. The speaker preset cards show miniature curves when the headset supplies band values.

**A** and **B** hold temporary drafts for visual comparison. Use **Copy to B** or **Copy to A** to start from the current curve. Switching drafts leaves the sound unchanged. **Apply EQ** writes a custom curve to the headset. Selecting an onboard preset switches it immediately.

## Microphone and headset

| Microphone · Porcelain | Headset · Carbon |
| --- | --- |
| ![Windows input level and mute, read-only THX status and microphone EQ presets](docs/screenshots/microphone.jpg) | ![Headset controls for noise cancellation, power, wireless and the dial](docs/screenshots/headset.jpg) |

- **Microphone** controls Windows capture volume and mute. The physical mute switch has its own indicator. Adjust onboard mic EQ and sidetone separately.
- **THX** status is read-only. When the optional service and its properties are available, Segue shows noise cancellation, voice clarity, volume leveling and voice gate settings. Segue does not bundle THX.
- **Headset** links to speaker EQ and controls active noise cancellation and ambient mode. Supported firmware settings include receiver LED behavior, idle power-off, HyperSpeed mode, Bluetooth call behavior and the right earcup dial function.

Automatic switching only changes playback defaults. Microphone and onboard changes come from the controls you use directly.

## Game/Chat overlay

![Glass overlay preview with balance meter, mic samples, corner and opacity controls](docs/screenshots/overlay-preferences.jpg)

Open **Overlay** and choose **Classic**, **Compact**, **Split**, **Numeric** or **Glass**. The landscape preview lets you compare **Mic on**, **Muted** and **Mute badge** without changing your microphone. Use the sample − and + buttons to try a different balance. Numeric shows complementary percentages. Glass adds a balance meter, a tinted border and background blur when Windows transparency is enabled.

- Enable **Game/Chat overlay** to see changes while Segue is minimized or in the tray. The full display lasts two seconds. The mute badge remains while muted.
- Drag the sample to set its position, or choose a corner and edit the offsets or background opacity (20–100%). Press Enter, Tab or click outside a field to apply. Shift-click the adjustment buttons for steps of 10.
- **Preview overlay** shows a sample for eight seconds on the display containing Segue, even with the overlay off or headset disconnected. **Reset overlay appearance** restores Classic, bottom right, 12 px offsets and 48% opacity.

The live overlay follows the foreground app’s display and passes mouse input through. It works on the desktop and in windowed or borderless games. Exclusive fullscreen can cover it.

## Themes, tray and startup

| Preferences | Tray panel |
| --- | --- |
| ![Four featured palettes and the All themes picker](docs/screenshots/theme-dropdown.jpg) | ![Tray panel showing wireless status, balance, mute and automatic switching](docs/screenshots/tray.jpg) |

**Soft frost** is the default window finish. It blurs the background behind the sidebar, title bar and tray while keeping playback cards and the EQ chart solid. In **Preferences**, choose **Opaque** for a solid background or **Glass** for more transparency. When Windows transparency effects are off, the main window and tray use Opaque. You can also enable **Compact spacing** or hide **Product artwork**.

Choose **Nightfall** (the new default), **Juniper**, **Porcelain** or **Carbon** in **Preferences**. **All themes** also includes Segue, Deep Sea, Midnight Purple, Monochrome Beach, Slate & Teal, Chocolate Stack and Woodland Camp. Saved themes carry over to the main window, overlay, tray panel and icon. Segue supports keyboard navigation and follows the Windows animation preference.

Close the window to keep Segue in the notification area. Single-click the tray icon to check playback and review or stop switching. Double-click or launch Segue again to reopen the window. Right-click for **Quit Segue**.

**Launch at Windows sign-in** is off by default. Enable it in **Preferences** after saving outputs to start quietly with Auto-switch. Keep the executable at the registered path when [updating Segue](docs/usage.md#updating-segue).

## Compatibility

Automatic detection requires the Xbox model’s **2.4 GHz USB receiver**. Bluetooth, wired USB and other headsets are unsupported for detection. Choosing another playback device does not change which receiver Segue monitors. Speakers can be any brand. Apps with explicit output selections can keep using those devices.

Screenshots show the Windows app with simulated devices. The Preview buttons cycle through simulated connection states.

[Using Segue](docs/usage.md) · [Development](docs/development.md) · [Releases](docs/releases.md)
