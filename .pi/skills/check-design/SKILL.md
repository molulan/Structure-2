---
name: check-design
description: Check that a built feature looks and works on a phone like its approved mockup and the Design section of its feature.md. Used by feature-reviewer.
---

# Check against the design

Test on a phone target, the iOS simulator or Android emulator. Follow [using the emulator](../../using-the-emulator.md).

- Confirm that the installed app is built from the current commit.
- Compare every frame with the app, in light and dark: layout, spacing, colors, text, icons and messages.
- Go through the Design section of `feature.md` statement by statement and try each in the app.
- Repeat with 150% text and on a 360 px wide screen.
- Go through the whole flow with real taps and the phone's own keyboard, including suggestions, paste and Back. Tap all over each target, not only on its text. Targets are at least 44 × 44 px.
- Check that other screens that share code or styles still look right.
