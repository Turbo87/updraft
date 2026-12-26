# Issue tracker: GitHub

Issues and specs for this repo live as GitHub issues. Use the `gh` CLI for all operations.

## Conventions

- **Create an issue**: `gh issue create --type Feature --title "..." --body "..."`. The type is `Bug`, `Feature`, or `Task`. Add `--label ready-for-agent` when the text settles the behavior. See [Issue types and triage labels](triage-labels.md). Use a heredoc for multi-line bodies.
- **Create a ticket of a spec**: add `--parent <spec>` to the create command. Add `--blocked-by <number>` when another ticket must come first. For an existing issue, use `gh issue edit <number> --parent <spec> --add-blocked-by <number>`. The query for ready work needs these links.
- **Read an issue**: `gh issue view <number> --json number,title,body,issueType,labels,comments`. `gh issue view --comments` is not sufficient, because it leaves out the body when the output is not a terminal.
- **List issues**: `gh issue list --state open --limit 500 --json number,title,body,issueType,labels,comments --jq '[.[] | {number, title, body, type: .issueType.name, labels: [.labels[].name], comments: [.comments[].body]}]'` with appropriate `--type`, `--label`, and `--state` filters.
- **Comment on an issue**: `gh issue comment <number> --body "..."`
- **Find work that is ready**: `gh issue list --search "is:open label:ready-for-agent no:sub-issue -is:blocked"`. `no:sub-issue` leaves out a spec that has its own tickets.
- **Find issues that nobody evaluated**: `gh issue list --search "is:open no:type -author:app/renovate"`. This leaves out the Renovate dashboard.
- **Set the type**: `gh issue edit <number> --type Bug`
- **Apply / remove labels**: `gh issue edit <number> --add-label "..."` / `--remove-label "..."`
- **Close**: `gh issue close <number> --comment "..."`. Add `--reason "not planned"` for a rejected idea, or `--duplicate-of <number>` for a duplicate.

Infer the repo from `git remote -v`; `gh` does this automatically when run inside a clone.

## Pull requests as a triage surface

**PRs as a request surface: no.** _(Set to `yes` if this repo treats external PRs as feature requests; `/triage` reads this flag.)_

When set to `yes`, PRs run through the same labels and states as issues, using the `gh pr` equivalents:

- **Read a PR**: `gh pr view <number> --comments` and `gh pr diff <number>` for the diff.
- **List external PRs for triage**: `gh pr list --state open --json number,title,body,labels,author,authorAssociation,comments` then keep only `authorAssociation` of `CONTRIBUTOR`, `FIRST_TIME_CONTRIBUTOR`, or `NONE` (drop `OWNER`/`MEMBER`/`COLLABORATOR`).
- **Comment / label / close**: `gh pr comment`, `gh pr edit --add-label`/`--remove-label`, `gh pr close`.

GitHub shares one number space across issues and PRs, so a bare `#42` may be either: resolve with `gh pr view 42` and fall back to `gh issue view 42`.

## When a skill says "publish to the issue tracker"

Create a GitHub issue.

## When a skill says "fetch the relevant ticket"

Run the command of **Read an issue** above.

## Wayfinding operations

Used by `/wayfinder`. The **map** is a single issue with **child** issues as tickets.

The `wayfinder:*` labels are archived, and GitHub does not add an archived label to an issue. Before you start a new map, unarchive the five labels. Run `gh api -X PATCH "repos/<owner>/<repo>/labels/wayfinder%3A<name>" -F archived=false` for each `<name>`: `map`, `research`, `prototype`, `grilling`, and `task`. When the map closes, archive them again with `-F archived=true`.

- **Map**: a single issue labelled `wayfinder:map`, holding the Notes / Decisions-so-far / Fog body. `gh issue create --type Task --label wayfinder:map`.
- **Child ticket**: an issue linked to the map as a GitHub sub-issue (`gh issue create --type Task --parent <map>`). Where sub-issues aren't enabled, add the child to a task list in the map body and put `Part of #<map>` at the top of the child body. Labels: `wayfinder:<type>` (`research`/`prototype`/`grilling`/`task`). Once claimed, the ticket is assigned to the driving dev.
- **Blocking**: GitHub's **native issue dependencies**, the canonical, UI-visible representation. Add an edge with `gh api --method POST repos/<owner>/<repo>/issues/<child>/dependencies/blocked_by -F issue_id=<blocker-db-id>`, where `<blocker-db-id>` is the blocker's numeric **database id** (`gh api repos/<owner>/<repo>/issues/<n> --jq .id`, _not_ the `#number` or `node_id`). GitHub reports `issue_dependencies_summary.blocked_by` (open blockers only, the live gate). Where dependencies aren't available, fall back to a `Blocked by: #<n>, #<n>` line at the top of the child body. A ticket is unblocked when every blocker is closed.
- **Frontier query**: list the map's open children (`gh issue list --state open`, scoped to the map's sub-issues / task list), drop any with an open blocker (`issue_dependencies_summary.blocked_by > 0`, or an open issue in the `Blocked by` line) or an assignee; first in map order wins.
- **Claim**: `gh issue edit <n> --add-assignee @me`, the session's first write.
- **Resolve**: `gh issue comment <n> --body "<answer>"`, then `gh issue close <n>`, then append a context pointer (gist + link) to the map's Decisions-so-far.
