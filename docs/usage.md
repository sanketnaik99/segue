# Using Segue

## Choosing outputs

In **Outputs**, review the Game and Chat suggestions and choose your fallback speakers. Segue suggests only unique active matches for the Xbox headset. Choose **Save only** to keep Windows defaults unchanged or **Save & enable auto-switch** to start monitoring. Edits stay in place while you review **Output details** or **Preferences**. Choose **Undo edits** to restore saved choices or **Discard changes** to leave without saving. The app saves endpoint IDs in `%LOCALAPPDATA%\Headset Switcher\outputs.json`. If an output disappears, reselect it or reconnect it and refresh. The preview pauses when the wireless state is unknown or a required target is missing or ambiguous.

Use Tab and Shift+Tab to move between controls. Enter or Space opens a device picker. The chooser shows the current selection first and marks devices assigned to other roles. Use Up and Down to move through available devices, Home or End to jump to either end, and Enter to choose. Escape, Cancel or clicking the dimmed background dismisses the chooser without changing your draft.

## Automatic switching

Starting the app manually opens a preview. With assignments saved, **Overview** shows the last observed Windows defaults separately from the wireless link. With Auto-switch off, Overview and the tray panel refresh every three seconds while visible. Choose **Refresh** for an immediate reading. **Auto-switch** opens the review screen. **Save & enable auto-switch** applies the current route immediately and checks again every 3 seconds, including while the settings window is closed. This interval is experimental. Stop switching if the headset drops its link. A manual Windows default change alone does not trigger a rewrite.

Open **Output details** to review all three roles. Stop switching to edit assignments. Stopping or quitting leaves the last Windows defaults in place.

In the hardware comparison, Windows kept both Game and Chat active under the same endpoint IDs when the headset was on and when it was off. Both endpoints became unavailable when the receiver was unplugged. See the [hardware notes](hardware.md#power-and-receiver-comparison) for the observed states.

If switching pauses, choose **Check outputs** to review the assignments. **Compare** shows how the current Windows defaults differ from the expected route without changing them. Hover over a shortened device name in the overview to see its full name.

Segue checks the Windows animation preference when the window opens or regains focus. Turning off Windows animation effects skips the product transition and control animations.

## System tray and Windows sign-in

Closing the window leaves Segue in the notification area. Look for a two-tone S in the selected theme, including under hidden icons. Single-click the icon for a compact tray panel near the clicked icon on its display. Escape or clicking away dismisses it. Double-click to open Segue, or right-click for the Windows menu. Launching the app again also opens the existing window.

The tooltip and panel show Windows playback separately from the wireless link. With Auto-switch off, **Last check** shows the last reading. **Stop** lets an in-flight check finish and stops future checks. **Review** opens the assignments for confirmation. Choose **Quit Segue** from the right-click menu to exit.

Sign-in launch is off by default. After saving all three outputs, turn on **Launch at Windows sign-in** in **Preferences** to start quietly with automatic switching the next time you sign in. Turning the switch off removes the current user's launch entry. Quitting affects only the current session.

Windows starts the exact executable you registered. If you move the app or switch builds, disable sign-in launch in the old copy first, then enable it in the new one.

## Appearance and equalizer

Open **Preferences** to select the window finish, theme, spacing and artwork. Soft frost and Glass follow Windows transparency effects. After changing that system setting, return to Segue to refresh the finish. The overlay has its own opacity control.

In **Equalizer**, select **Speaker** or **Mic**. Click an onboard preset to activate it immediately. To edit a custom curve, drag the control points or scroll over a band. Use A and B for temporary visual comparisons, and copy the current curve to the other draft before trying variations. **Reset** discards changes to the current draft. **Apply EQ** writes the selected custom curve. Save any changes you want to keep before switching presets or quitting.

## Game/Chat overlay

In **Overlay**, drag the sample in the landscape to set the nearest corner and offsets for the current display. For precise placement, choose a screen corner and adjust the horizontal and vertical offsets from that corner. Type a value between the − and + buttons, then press Enter or move to another control to apply it. The offsets use logical pixels and the overlay stays within the active display's work area. Click an adjustment button while holding Shift to change the value by 10.

Choose **Classic**, **Compact**, **Split**, **Numeric**, or **Glass** above the landscape preview. Try **Mic on**, **Muted** and **Mute badge** in the preview without changing your microphone. Numeric displays the dial position as complementary Game and Chat percentages. Glass combines percentages with a meter. The sample buttons change only the preview.

**Background opacity** adjusts the panel behind the meter and microphone icon. Type a percentage between the − and + buttons, or use the buttons to adjust it within 20–100%. **Reset overlay appearance** restores Classic, the bottom-right corner, 12 px offsets, and 48% opacity.

Choose **Preview overlay** to show sample balance and mic indicators for eight seconds on the display containing Segue. You can change the style, position, and opacity while it is visible. The preview works while the Game/Chat overlay is off and without a connected headset.

## Updating Segue

Download the new `Segue.exe` from the [GitHub releases page](https://github.com/sanketnaik99/segue/releases).

Choose **Quit Segue** from the tray menu, replace your existing `Segue.exe` in the same folder, then open it. Your saved output assignments carry over and Windows sign-in still points to the same executable.
