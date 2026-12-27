# Behavior or design

`feature.md` has a Behavior section, owned by the `spec-writer`, and a Design section, owned by the `designer`. Each owner also writes the decisions about its own part.

To tell them apart, ask: **would it still be true if the screen looked completely different?** If so, it is behavior. "A set can be deleted, and that can be undone" is behavior; "swipe left, then tap Delete" is design.

- Split a statement that has both: Behavior says what happens, Design how it is done and shown.
- What is selected, open or shown first is design, even if the app has to remember it.
- Whether it asks first is design. What is lost or kept is behavior.

## Older files

An older `feature.md` has one Spec section. The first `spec-writer` or `designer` to work on it sorts it into the two sections, in a commit of its own and without changing its meaning. That needs no new approval. Notes about the code belong to the `builder`.

In a small fix, leave the file as it is, and use the same question to find the owner.
