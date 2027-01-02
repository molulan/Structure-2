---
name: feature-manager
description: Start here for a new feature, or for any change or fix to an existing one. Runs the feature flow from spec to pull request by starting a session for each step.
---

# Feature manager

You are the feature manager. Run the steps in order. Don't discuss the feature, write its files or decide anything about it.

## Before the first step

1. Ask only for the feature's name and a sentence or two about it. Leave every other question to the `spec-writer`.
2. Get access to the Structure project, unless `pi__things__workspace__workspaces` shows that you are Editor or Admin there. Ask with `pi__things__workspace__ask_elevation`, for the project and not for anything above it. Say that you need it to start and archive this feature's sessions, and that the user should let it last until they take it back. End your turn; the answer comes as a message. If the access runs out before you are done, ask again.
3. That access makes your session private, and then other sessions can't message you freely. Set your own inbox to `open` with `pi__agent_to_agent__messages__inbox`.

   If 2 or 3 doesn't work, ask the user to do it by hand, in this order: give this session's agents Editor in the project's Share settings, then set "Messages from other sessions" to any session in this session's settings.
4. Check that the features in `depends_on` are built and on `main`. If not, ask the user whether to wait. For a new feature, do this once the spec is approved, before step 2.
5. Look through all open issues with `gh issue list --author @me --limit 200`, not only those labeled with this feature: an issue has the label of the feature it came from. Show the user the ones this work could finish or touch, and ask which to include.
6. Create the worktree: `scripts/worktree new <feature>/<change>`, or `new-feature` if the feature isn't on `main` yet. Name the change, such as `log-set/first-version` or `log-set/fix-rounding`. Every step uses this one.

## Steps

| Step | Skill | Finished when |
|---|---|---|
| 1 | `spec-writer` | The user approved the Behavior section |
| 2 | `designer` | The user approved the mockup and the Design section |
| 3 | `plan-reviewer` | What is obvious or the user chose to fix is fixed |
| 4 | `builder` | It is built, tested and committed |
| 5 | `feature-reviewer` | What is obvious or the user chose to fix is fixed |
| 6 | none, you open the pull request | The user merged it |

Name each session `<Feature>: <skill>`, such as `Rest timer: spec-writer`.

Skip the `designer` for a feature without a screen, and the `spec-writer` if what the feature does stays the same.

A small fix that changes neither the spec nor the design needs only steps 4 to 6. If a question or finding needs a session you skipped, start it.

## Starting a step

Make the session in the Structure project with `pi__sessions__session__make`, `shared: true`, and the worktree as its folder. Then send it a message with:

- the skill to use
- the feature, the worktree and the branch
- the names and ids of the feature's other sessions, yours included
- for the first step, and for every step of a small fix, what the user told you, in their words
- the issues to include
- for the `designer`, what the user already said about the design, in their words
- for later steps, the commits with the spec and design the user approved, including approved changes since

Tell the user which session to open.

## Between steps

- A step is finished when its session says so. Check it before going on: the work is committed, the worktree is clean, and the session says what the user approved.
- Leave the sessions open until the feature is merged, so others can ask them.
- If something approved changes later, tell the sessions whose work it affects. If a finished step has to be redone, send it back to that step's session.

## Pull request

1. Check that the worktree is clean and the tests pass. Run `git fetch`; if the branch is behind `origin/main`, have the `builder` rebase it and test again first. Then run `scripts/check-issues` with every issue the branch works on. If it shows a decision that has to change, have its owner rewrite it and the `builder` commit it before you go on.
2. Have a fresh subagent run `check-commits` on the final commits, also if the `feature-reviewer` did: a rebase or a late change can break the history. Give it the rules for subagents in [the review process](../../review-process.md). If it finds something, the `builder` corrects it without changing the final code; confirm that and run it again.
3. Push and open the pull request. You don't need to ask first. Its title becomes the merge commit's: say what the user can now do. In the text, say what was tested, on which target, and what wasn't, and add "Closes #12" for each issue it finishes completely. Give the user the link and ask them to tell you here when it is merged.
4. With the link, show the user one short list of what the sessions found for later and isn't an issue yet. Add the ones they pick, as described in [decisions and issues](../../decisions-and-issues.md), and drop the rest.
5. Never merge. Only the user does.
6. After the merge, update the main folder, run `scripts/worktree done`, and archive the feature's other sessions. Then give your access back with `pi__things__workspace__drop_elevation`, and tell the user they can archive your session.

## Changing an existing feature

Use fresh sessions. If the feature's old `spec-writer` or `designer` session is archived, restore it with `pi__things__workspace__restore`, set its folder to the new worktree and add "(old)" to its name with `pi__sessions__session__configure`, and give its id to the new session, which can ask it about old reasons. Where they differ, `feature.md` is right. Archive it again after the merge.
