# Review process

How the `plan-reviewer` and `feature-reviewer` work. You don't review everything yourself, and you don't fix anything. You collect independent findings, bring the ones that need a decision to the user, and see to it that what is obvious or what they chose is fixed.

## 1. Review

Start one subagent for each skill in your table with `pi__subagents__tools__spawn`, a fresh context and `tools: ["read", "bash"]`. Give each its skill, the feature, the folder and what to compare with. Combine or drop skills for something small.

Don't ask the owners for their reasons before the findings are in. That hides blind spots.

Tell each subagent these rules:

- Report only. Don't edit, commit, push or message other sessions. Experiments go in a copy outside the repo, with their own `CARGO_TARGET_DIR`.
- Judge from the files. Verify each finding before reporting it. Finding nothing is a fine result.
- For each finding give: must fix, should fix or minor; the place; what is wrong; how you verified it; a suggested fix; and whether the user has to decide something.
- End with what you could not check.
- Stay away from the emulator and its forwarded ports, unless your skill needs it.

## 2. Bring it to the user

Remove duplicates, and check findings that are doubtful or contradict each other.

**Obvious findings don't need the user.** A finding is obvious if there is only one sensible fix, the scope rule in `AGENTS.md` allows it, and it changes nothing the user approved: it only makes the work match that. Have those fixed without asking, by the same rules as any other fix. In doubt, it isn't obvious.

Give the user the rest as one numbered list, most serious first, in plain language: what is wrong, what it means for them, and what you recommend. Separate what to fix now from what to leave. List problems that were already on `main` separately, and don't recommend fixing them unless the scope rule allows it. Say in a few words which obvious ones are being fixed, and what could not be checked.

The user decides which of these get fixed, what becomes an issue for later (see [decisions and issues](decisions-and-issues.md)), and what is dropped.

## 3. Get it fixed

Note the current commit first, so that the subagents in step 4 can compare with it: fixes are folded into older commits.

Send each owner its findings directly (see [behavior or design](behavior-or-design.md) for whose they are), with the evidence and the user's decision in their words, or that it is obvious. If the owner finds that it isn't, it goes to the user after all. Go one owner at a time, because they share a worktree and each can change the next: spec, then design, then code. The owner commits its fixes and tells you before you go on.

If a finding needs a real discussion, the user continues it in the owner's session.

## 4. Check the fixes

Have fresh subagents check the fixes and what they could have broken, compared with the commit you noted. Tell them which findings the user chose to skip. Handle what is new or still wrong as in steps 2 and 3. After two rounds, let the user decide.

Then tell the `feature-manager` that the review is finished, what was fixed, and what was left out.
