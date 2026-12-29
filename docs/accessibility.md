# Accessibility review for 0.1.0

## Checks performed

- Tested all four built-in palettes against the background and surface tokens. Text, secondary text, muted text and the four severity foregrounds met the project's 4.5:1 threshold. Focus met 3:1. Diagnostics reports ratios for custom tokens and flags transparency for manual review.
- Input errors and editor logs used the destructive fill as a text color. They now use the scheme's error foreground. TextInput and Field mark invalid controls and connect feedback to the control in AccessKit. Tests verify that the references resolve.
- Native egui tests cover keyboard activation, focus handling, switch labels, loading and disabled states. Gallery tests render each page at 420 and 1280 points and exercise each component under a scoped palette at 150% zoom with spacious density and reduced motion.
- In Edge, a pointer toggle updates the inspector. Ctrl+K, typing and Enter open Data Grid. Narrow layouts expose navigation through a menu. The canvas has an accessible name and keyboard instructions.

## Manual review before publication

Run the gallery with a screen reader on desktop and in the browser. Check announcement of the name, role, value and error of each field, focus order through dialogs and return focus after dismissal. Check keyboard-only operation of custom grids, editors and charts, then repeat at high zoom and with reduced motion. Verify translucent custom colors against the actual composited surface.

The automated review covers selected states. Screen-reader interoperability and conformance remain unverified.
