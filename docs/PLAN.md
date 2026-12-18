# Plan — WinForge Control Center

**Repository:** https://github.com/drsamonline/WinForge
**Written:** 2026-12-18

## Where it stands

Hardware-adaptive, reversible Windows tuning: a pure-`std` Rust CLI with zero external crates
and zero `unwrap` in production paths, plus a zero-console Flask/Edge-app GUI. The discipline is
visible in the code. The open question is not quality but positioning — this is one of three
reversible-tweak tools in the fleet, and the rollback guarantee is not yet proven by tests.

## Now — this fortnight

1. **Prove reversibility.** One test that applies every rule, captures registry values and
   service states, rolls back, and asserts an exact match. Acceptance: the test runs on
   `windows-latest` and fails if any rule leaks state.
2. **Show your reasoning.** Emit the detected hardware profile and, per rule, the reason it was
   selected or skipped, in both `--json` and the GUI. Acceptance: every rule in the output has a
   one-line justification.
3. **Decide the relationship with `ULTIMATE-WINDOWS-OPTIMIZER`.** Either WinForge consumes its
   rule definitions, or that repo is marked as the PowerShell front-end for the same ruleset.
   Two independently maintained rule lists will drift, and a drifted tweak is a broken PC.

## Next — one to three months

4. **Rule-level tests.** Turn `rules.rs` into a table-driven test that asserts each rule's
   apply/rollback pair, so adding a rule without a test is impossible.
5. **A one-click "put it back"** that restores the newest snapshot from the GUI, with a diff shown
   before it runs.
6. **Portable blueprint export/import**, so a tuned machine's profile can be replayed on a second
   machine with a preview of every change first.

## Later — once the above is green

7. Scheduled health check that reports drift from the applied blueprint.
8. Tray presence via `CLDR`'s model, if a resident tool is wanted at all.

## What to reuse from your own fleet

- **`ULTIMATE-WINDOWS-OPTIMIZER`** — PowerShell/batch, documented and reversible debloat and
  performance tweaks. The nearest overlap in the fleet; treat it as the rule source or the
  PowerShell shell around this engine.
- **`trestle`** — twelve Windows maintenance tools in one Rust workspace with one shared Win32
  layer and two binaries per tool. A proven pattern for exactly this kind of tool.
- **`savehorse`** — one workspace replacing twenty-two small Windows utilities with thirteen
  modules behind one command line. Worth reading before adding a 27th rule or a second binary.
- **`CLDR`** — a tray binary on a keystroke; the model for any resident component.
- **`backup`** — snapshot this repo before touching the rule engine.


## Non-goals

- No cloud profile sync, no telemetry, no account.
- No irreversible tweaks; anything that cannot be rolled back does not belong here.
- No Electron or WebView2 dependency — the Edge `--app` approach is deliberate.

## Definition of done per milestone

A milestone ships when the apply/rollback test proves state equality, the release zip verifies
against its `SHA256SUMS.txt`, and every rule in the catalogue has a stated reason in the output.
