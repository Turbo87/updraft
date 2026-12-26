# Issue Types and Triage Labels

Each evaluated issue has a GitHub issue type. The label `ready-for-agent` marks an issue that is ready for implementation. It is the only active label.

## Types

- **Bug**: existing behavior is wrong.
- **Feature**: a new or improved capability for the user.
- **Task**: work without a new capability for the user, for example documentation, CI, or refactoring.

Set the type when you create an issue, or when you evaluate an issue from another person.

## `ready-for-agent`

The label means that the issue text settles the behavior, and that an agent can start without a further product decision. It applies to issues of all three types. A bug needs a clear expected behavior, but no spec.

- An open issue without the label is an idea, has open questions, or needs work that a person must do. If you are not sure, leave the label off.
- Add the label in the same step that writes the settled text.
- Keep the label when the issue closes. Remove it only when the behavior becomes open again.
- The label does not show progress. Check the linked pull requests and `main` before you start.

## Titles

Start the title with the area, for example `Devices: Battery monitoring`. This replaces area labels. The title of a spec starts with `Spec:` instead, for example `Spec: Demo mode`.

## Triage roles

This table maps the triage roles of the skills to our tracker.

| Role in mattpocock/skills | In our tracker                                                                                            |
| ------------------------- | --------------------------------------------------------------------------------------------------------- |
| `needs-triage`            | The issue has no type.                                                                                    |
| `needs-info`              | Ask the question in a comment.                                                                            |
| `ready-for-agent`         | The label `ready-for-agent`.                                                                              |
| `ready-for-human`         | Write in the issue why a person must do the work.                                                         |
| `wontfix`                 | Close the issue as "not planned" or "duplicate". If the behavior already exists, close it as "completed". |

The category roles `bug` and `enhancement` are the types Bug and Feature.

An issue with a type but without a label is evaluated backlog. It is not untriaged, and it needs no state role.
