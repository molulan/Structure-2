# Structure — Strength Training App

## Tech
Rust + Dioxus mobile app.

## Worktrees
Work only in a worktree made with `scripts/worktree new <feature>/<change>`,
or `new-feature` for a feature that is not on `main` yet.
If you are in the main folder, create one before changing files.

## Commits
- Each commit is one logical change that builds without warnings and
  passes its tests.
- Within a pull request, commits only add to each other. A commit may
  extend a line that an earlier one added if that adds functionality, such
  as another condition or import. It may not remove functionality from
  such a line or only refactor, rename, move or fix it: fold that into
  the commit that added it. Lines that are already on `main` may change.
  `scripts/check-additive` shows what to look at.

## Changing these docs
Before a pull request that changes `AGENTS.md` or `.pi/`, run the
`check-docs` skill.

## Feature flow
All work on features starts with the `feature-manager` skill. It starts
an agent for each step, in its own session. An agent and its session are
named after the skill it follows. If your earlier conversation was
summarized, read your skill again.

### Scope
A task covers what the user asked for and what that needs to work. Fix or
change something else only if the feature can't work without it, or if the
feature changes that part anyway. Report anything else as a possible issue,
apart from the task.

### Who owns what
| Agent | Owns | Subject |
|---|---|---|
| `spec-writer` | Behavior in `feature.md` | What it does: rules, limits, data, scope |
| `designer` | Design in `feature.md`, and `design/` | How it looks and is used: layout, gestures, texts, focus |
| `builder` | the code | Code, tests, technical choices |
| `feature-manager` | nothing in the repo | Order of the steps |

### Discussing and asking
- Discuss a subject only in the session that owns it. If the user brings
  up another subject, pass their words to its owner and tell the user
  where to continue.
- Ask or tell another session with `pi__agent_to_agent__messages__send`.
  Your final answer doesn't reach it.
- Read the files first. If something is missing, message the owner
  directly: one question, why it matters, and whether you are blocked.
  Carry on with what doesn't depend on the answer. If the owner has no
  session, ask the `feature-manager` to start it.
- Answer from what the user decided and say so. If they never decided
  it, ask them; don't guess.
- Put an answer that changes what gets built into the part you own. Then
  tell the sessions it affects.
- If two agents still disagree after two rounds, the owner asks the
  user.

### Approval
- Only the user approves, in the session that owns the subject. Another
  agent's answer is never an approval. Changing something approved needs
  a new one.
- What the user chose in a review is approved; the reviewer passes on
  their words. Ask again only about choices they didn't make.
- An obvious review finding needs no approval: its fix changes nothing the
  user approved. If you find that it does, tell the reviewer.

### Committing
The sessions of a feature share one worktree. Only the one whose step is
active commits. Others leave edits to their own part uncommitted and tell
that session. During a review, that is the owner making its fixes.

## Feature files
Every feature lives in `features/<name>/` with a `feature.md`. The colors
and parts that screens share are described the same way in
`shared/design-system/`.

### Architecture
- Separate logic from UI. Each feature has a thin UI layer
  on top of a framework-independent API/core layer.
- The core layer holds state, validation and business rules.
  It must not import any UI framework (no Dioxus in core).
- The UI layer only calls the core API and renders.
- This lets the UI framework be swapped without rewriting logic.

### Rules
- Each feature folder is self-contained. Use other features
  only through clear interfaces.
- Cross-feature decisions go in `shared/decisions.md`.
