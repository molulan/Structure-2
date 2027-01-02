---
name: Design system
---

The colors and parts that several screens use, so they match and a change is
made in one place. Everything else about a screen stays in its feature.

## Design
`design/components.svg` shows the colors, light and dark, and the parts:
buttons, fields, cards, rows, menus, messages and questions. The tabs are in
`design/tabs.svg`. A screen that needs one
of these uses it from here. A feature can use another size where space is
short, such as for the fields of a set in Log a workout.

### What the colors mean
- Amber: the next step, and what the user is working on.
  - The button that goes forward or finishes is amber once everything for
    it is done. If it can be tapped before that, it is black until then.
  - The field in use, the circle of the current set, the numbers of picked
    exercises, and the line above the current tab.
- Light amber: rows that are picked or were just changed.
- Black, or white in the dark theme: other buttons, and what is selected of a
  few choices. The selected choice is filled, or has a black line around it
  if the choices have colors of their own, such as RIR.
- Grey: what can't be tapped yet, what is rarely needed, details, what isn't
  current, such as other tabs and sets, and values the user hasn't filled in,
  such as placeholders and targets.
- Red: errors, deleting and discarding. Green: saved and done.
- In a question, the safe answer is filled black. The other answer is only
  text: red if it deletes or discards, otherwise black. Back is the same as the
  safe answer, except in "Delete it next time too?" in Log a mesocycle, where
  both answers delete and Back cancels.

### Rows in a card and menus
- The parts of what the user is putting together, such as the exercises of a
  workout, are rows in one card. Things that stand on their own and open a
  page, such as saved mesocycles, are separate cards.
- Between the rows is a line, with the same margin on both sides as the text.
- What adds a row is the last row of the card, with a +. If the card is empty,
  it is the only row. A long list can have it above the card instead.
- A field can be in a row too, with its name on the left. It is 44 px high
  and only as wide as needed.
- A row that is picked or was just changed is tinted up to the edges of the
  card, and follows its corners. There is no line next to it.
- What can be done with such a row while planning, besides opening it, is in the
  menu behind ···, also if it is one thing. What stands on its own is deleted
  on its page. In Log a workout, sets and exercises are deleted by swiping.
- The menu opens below ···, or above it where there is no room, and stays
  inside the screen. What deletes is last and red.
- Tapping elsewhere or Back closes it, and does nothing else.
- Screen readers read ··· as "More for <name>".

### Tabs
- "Train" and "Plan" are at the bottom of Train and of Plan. Pages with a way
  back, such as "‹ Train" or "Cancel", have no tabs. The open workout is such a
  page.
- Each tab is half as wide as the screen to tap, not only its name.
- When switching, the amber line slides to the other tab, or moves at once if
  the phone is set to reduce motion.
- Each tab stays scrolled where it was. Tapping the current tab scrolls to the
  top.
- Back on Android goes from Plan to Train, and leaves the app from Train, unless
  something is open that it closes first.
- Train and Plan have no title of their own: what is at the top of Train is about
  the mesocycle. Screen readers still get "Train" and "Plan" as the heading, and
  read which tab is current.

### Fields, focus and pressing
- A field in use has an amber line. With an error it stays red, also in use.
- A field that opens the phone's own picker only gets the line with
  keyboard focus, so it doesn't stay after choosing.
- With keyboard focus, everything that can be tapped, except text fields,
  has an amber line just outside it, or inside it where there is no room,
  such as for rows in a card. If a selected choice has a black line, the
  amber one goes around that.
- Text fields only ever have the one line: amber, or red with an error.
- What is pressed fades to 60% until it is let go: buttons, cards and rows
  that can be tapped, tabs, and fields that open the phone's own picker.
  Text fields don't fade, because their amber line already shows the tap.
  What is disabled doesn't fade either.

### On every screen
- Light or dark follows the phone, also while the app is open.
- Text follows the phone's text size setting. On Android a change
  shows the next time the app starts.
- Text contrast is at least 4.5:1 and field borders at least 3:1.
- The content is at most 480 px wide and stays inside the safe areas.
- Buttons, including icons, are at least 44 × 44 px to tap.

### Code
- `shared/style.css` and `shared/ui.rs` hold the colors, text sizes and
  parts.
- Text fields use `TextField`, not `input` with a `value`: that writes the
  text back after every key, which moves the cursor and loses fast keys.

## Decisions
- The tabs have no icons: two short names are clear, and a calendar for Plan
  could also mean a history.
- The tabs are fixed at the bottom. At the top they are hard to reach with one
  hand, and floating they cover content and look like nothing else in the app.
- Train and Plan have no title, because the tabs already say where the user is.
- Amber is for few things, so the next step stands out. That is why
  selected choices are black.
- Pressed parts fade instead of getting darker, because darker can't be seen
  on black, or on buttons that are only text.
- The accent is not a stronger orange, because that looks too much like the
  red for errors.
- It is in `shared/`, not in `features/`, because it is nothing a user does
  and every screen depends on it.
