# Agent Guide

Updraft is a cross-platform soaring flight computer. The current work targets an MVP for reliable situational awareness. Over time, Updraft can grow to include the main features that pilots expect from established soaring flight computers.

The current technology stack is:

- Rust for domain logic, parsers, and native application code.
- Tauri for the desktop and Android application shell.
- Kotlin for Android platform integration.
- SvelteKit, Svelte, and TypeScript for the frontend.
- MapLibre GL JS for maps.
- pnpm and Vite for frontend tooling.

This file contains project rules that agents often miss. Keep changes small, specific, and easy to review.

## Sources of truth

Use `docs/README.md` as the documentation entry point. Use `docs/architecture.md` for current system boundaries. Use GitHub issues for planned work.

Read `docs/users.md` before you design or change user-visible behavior, defaults, or stored settings.

Git history contains earlier designs and dated implementation specifications.
Do not recover them as current requirements. Report a missing or unclear
current requirement instead of combining historical designs.

Product documents define current behavior. Open spec issues define accepted planned behavior. Other open issues are backlog. They are not accepted designs or delivery commitments. Code and tests define implemented behavior. Treat prototypes and simulators as evidence, not as architecture or hardware-compatibility guarantees.

## Scope and design

Implement the smallest solution that meets the current requirement. Do not add general APIs, placeholder fields, wrapper abstractions, diagnostics, or configuration for possible future use.

Introduce one new concept at a time. Keep each commit independently understandable and reviewable.

## Context budget

Each tool result stays in the context, and each later request sends it again.

- **One slice for each thread.** A slice is one pull request with its review fixes, or one investigation. When a slice is complete and the next one is clear, propose a new thread to the user and write its prompt. The prompt gives the goal, the decisions, the open points, and the links to the issue and the pull requests. Continue in the same thread if the user prefers it.
- **Subagents read bulky sources.** When you need only some values from a flight manual, another PDF, OCR text, or a long log, give the source to a subagent and name the values. Ask for each value with its page or line and a short quote, so that you can check it.

## Svelte

Declare component props in an explicit named type or interface. Do not use inline object types in `$props()` declarations.

## Tests

Test behavior at the layer that owns it. Do not repeat lower-layer parser or protocol tests in higher layers. Add integration tests only for behavior that crosses a boundary. Do not add another test when an existing end-to-end test proves the same behavior.

Give each parser no-panic tests and snapshots for the applicable recorded data in `testdata/`.

Prefer exact equality when the result is deterministic. Range assertions should be rare.

Use the `claims` macros for `Result`, `Option`, and relational assertions:

```rust
assert_ok!(result);
assert_some_eq!(value, expected);
assert_le!(actual, limit);
```

Do not replace them with less informative boolean assertions:

```rust
assert!(result.is_ok()); // Use assert_ok!(result).
assert_eq!(value, Some(expected)); // Use assert_some_eq!(value, expected).
assert!(actual <= limit); // Use assert_le!(actual, limit).
```

Use `std::assert_matches!()` for pattern assertions. Use `approx` when a floating-point tolerance is part of the requirement.

Use Insta snapshots for structured, multiline, serialized, or scenario output. Use direct assertions for small scalar values.

For Tauri command tests, deserialize through the same Tauri IPC path that production uses. Do not use a direct `serde_json` test as a substitute.

Use Storybook to present isolated component states. Do not duplicate component or end-to-end behavior tests in Storybook. Add visual-regression tests only when the project adopts them.

## Validation

Run the relevant checks for the changed area. Use `.github/workflows/` as the source of truth for complete validation. Report checks that you could not run.

## Logging

Write concise, self-contained event messages. State the subject and the event. Do not use a single word or a long prose paragraph.

Put the main event in the message. Add structured fields when filtering or correlation make them useful. Do not add fields only for a hypothetical consumer.

Use log levels consistently:

- `error` means that an operator must act.
- `warn` means that the program recovered from an unexpected or degraded state.
- `info` records normal high-level lifecycle events.
- `debug` records diagnostic details.
- `trace` records fine-grained or high-volume details.

Log raw transport payloads only at `trace`. Never log credentials or secrets.

## Technical writing

Use Simplified Technical English (ASD-STE100) for technical prose. This rule applies to agent output, documentation, code comments, commit messages, and pull request titles and descriptions. Use short active sentences. Put one idea in each sentence. Use exact terms. Remove unnecessary prose.

Do not apply ASD-STE100 to creative or marketing copy.

Document decisions, constraints, and behavior that could reasonably differ. Omit statements that only restate the implementation or describe unavoidable consequences.

If the `write-docs` skill is available, load it before your first code edit, and follow its writing rules as you write. Before each commit, check the diff against them: each public item that the diff adds or changes, and each comment that the diff adds, changes, or makes false.

Keep comments true in every commit. Update or remove a comment when the code changes the behavior that it describes.

Keep committed documentation self-contained and safe for public review. Do not rely on host-local paths, unavailable artifacts, local plans, or unpushed branches. Redact credentials, personal identifiers, and unique device identifiers.

## Agent skills

### Issue tracker

GitHub Issues on `Turbo87/updraft` through the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default triage labels. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: root `CONTEXT.md` and `docs/adr/`. See `docs/agents/domain.md`.
