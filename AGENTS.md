# Daybreak repository instructions

## Scope and status

- `PLAN.md` is a plan; no setup assistant or integration has been implemented.
- Preserve existing user content. Do not add product code, an autostart unit,
  privileged service, or license during documentation preparation.

## User and privilege boundaries

- Daybreak is optional and per-user. Never require account, cloud, network,
  telemetry, StarSync or any other optional component.
- Never run a root GUI or arbitrary command. Respect settings from Kosmos and
  use existing APIs; system changes need explicit consent and narrow
  authorization.
- Store no passwords, pairing keys or credentials. Keep multiple users'
  progress isolated; lock-screen content stays private.
- Display experiments require a safe timeout/rollback. Do not disable
  autostart or report completion after a partial/failed setup.

## References and review

- Rust and Orbit Kit are proposals only. Orbit Kit is a `publish = false`
  workspace crate and needs API/license review.
- [Orbit](https://github.com/MadeByMoritz/orbit),
  [Orbit Kit](https://github.com/MadeByMoritz/orbit/tree/main/crates/orbit-kit)
  and [Styleguide-for-all](https://github.com/MadeByMoritz/Styleguide-for-all)
  are read-only. The styleguide is private: never edit, push or open a PR
  there without prior explicit permission.
- Keep DE/EN, keyboard-only, screen-reader, contrast, scaling and small-window
  behavior in acceptance criteria.
- Verify links, Markdown and `git diff --check`; no unreviewed license or
  product implementation.
