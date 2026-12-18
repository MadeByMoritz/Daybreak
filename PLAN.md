# Daybreak project plan

## Status and vision

**Planning only. Implemented product features: none.** This repository has no
first-run flow or system integration. No product license has been selected.

Daybreak is the optional, per-user first-run assistant for PinkStarOS. It
explains existing settings, helps users adjust accessibility and discover the
desktop, and can be reopened later. It is not a root setup application, account
registration, software store, cloud onboarding, or mandatory gate after login.

## Feature status

**Planned**

- Welcome with PinkStarOS version, DE/EN, keyboard layout/test, region and time
  zone.
- Network status, captive portal guidance, offline use and diagnostics. Do not
  require a MoritzLabs account or block completion on network.
- Show PinkPkg security-update status and reboot requirement; invoke no update
  unless the user chooses the existing authorized flow. Explain retry/later.
- Offer display resolution/scaling with time-limited, safe rollback if the
  setting is not confirmed; text size, screen reader, touchpad and scroll
  direction.
- Explain existing graphitic/OLED appearance, accent, wallpaper and optional
  sounds; do not invent a separate theme system.
- Confirm selected browser/default applications; do not install unexpected
  apps or show a catalog.
- Offer an Orbit tutorial for Super key, Komet, tiling/windows, workspaces,
  screenshots, cast and clipboard; tutorial can be skipped.
- Offer optional StarSync pairing with per-feature permissions; completion
  must work without a phone.
- Explain Sanctuary recovery, backup and encryption status without creating
  automatic cloud backups.
- Explain DNS/NTP and optional services, linking to existing settings for
  changes rather than running arbitrary system commands.
- Summarize, skip or finish. Disable the autostart marker only after successful
  completion for this user.
- Respect Kosmos settings passed through a minimal, non-sensitive, versioned
  handoff; do not persist passwords.
- Handle multiple users and guests separately; missing PinkPkg, StarSync,
  Sanctuary, network or permissions must permit a clear continue/skip route.

**Optional**

- A repeatable tutorial, StarSync setup and optional services review.
- Any system-wide modification, only via an existing narrowly authorized
  interface and with explicit consent.

**Already implemented**

- No Daybreak feature exists. The planned tools are integrations, not
  implemented components.

## Proposed architecture and interfaces

| Component | Responsibility | Boundary |
|---|---|---|
| Per-user launcher/state | Decide whether to show and resume setup | User-scoped, idempotent, atomic progress; no secrets |
| Flow/UI | Localized steps, validation, preview, skip and resume | No root process and no arbitrary command execution |
| Settings adapters | Read or request changes to already-owned settings | Existing APIs only; no direct conflicting configuration writes |
| Optional service adapters | Query PinkPkg, StarSync, Sanctuary and network state | Versioned, absence-safe, read-only unless user explicitly requests action |
| Kosmos handoff | Pass only required initial locale/layout/browser selections | Versioned; no credentials; exact schema undecided |

Rust and Orbit Kit are planning candidates, not approved dependencies. The
user/session boundary and settings API must be documented before implementation.

## Prerequisites and dependencies

- First successful PinkStarOS login and a defined user session/lifecycle.
- Stable ownership/API for locale, keyboard, display, network, updates,
  accessibility and autostart settings.
- Kosmos handoff schema and PinkPkg status interface before those steps can
  show real state.
- Orbit portal/settings integration rules; StarSync/Sanctuary are optional and
  must not be hard dependencies.
- Orbit Kit exists in the Orbit workspace as `publish = false`; its build,
  API and licensing need separate review.
- No product license is selected; audit toolkit and content licenses.

## Security and privacy

- No root GUI, account, cloud, telemetry, mandatory internet or app store.
- Persist only non-sensitive, per-user progress and settings. Never persist
  passwords, pairing secrets or credentials.
- Do not change settings in the background. Show current and proposed values;
  system-wide actions use existing, narrowly authorized APIs.
- Display confirmation must have a timed safe return. A denied permission or
  missing service must not be misrepresented as completed.
- Keep users and guests isolated. Do not expose private device, notification,
  file or update contents on the lock screen.

## Failure handling

Handle offline/captive portal, missing or crashed optional component, denied
authorization, invalid Kosmos handoff, interrupted setup, corrupt progress,
multiple concurrent sessions, unavailable setting, failed display test/return,
update failure, pairing rejection and language-resource failure. Allow retry,
skip or exit; do not clear state or disable startup until completion succeeds.

## Accessibility and localization

DE/EN, keyboard-only completion, clear focus order, screen-reader names,
high contrast, text scaling, small windows, readable errors and no
color-only state are required. The tutorial is optional and cannot trap focus.
Accessibility choices must be available before visual customization.

## Inspiration and references

- [GNOME Initial Setup source](https://gitlab.gnome.org/GNOME/gnome-initial-setup) — first-run flow reference.
- [KDE Plasma Welcome](https://invent.kde.org/plasma/plasma-welcome) — optional discovery/onboarding reference.
- [Orbit](https://github.com/MadeByMoritz/orbit) and [Orbit Kit](https://github.com/MadeByMoritz/orbit/tree/main/crates/orbit-kit) — read-only integration references.
- [Styleguide-for-all](https://github.com/MadeByMoritz/Styleguide-for-all) — read-only and private.

## Delivery phases

1. **Lifecycle/API design:** per-user state model, handoff and settings
   ownership.
2. **Accessible local flow:** welcome, locale/keyboard, skip/resume and
   tutorial with fake/missing optional services.
3. **Settings integration:** display rollback, network and PinkPkg status with
   safe degraded modes.
4. **Optional integrations:** StarSync/Sanctuary and service explanations,
   each separately permission-gated.
5. **Release:** DE/EN, multiple users, interrupted flow, packaging and
   accessibility acceptance.

No phase beyond documentation has started.

## Open decisions

- UI toolkit and whether Orbit Kit is appropriate.
- Per-user startup integration and state storage/migration format.
- Kosmos handoff schema and supported version compatibility.
- Existing settings APIs for display, network and accessibility changes.
- Which steps appear by default, how often tutorial can be repeated and
  whether setup is re-entered from Settings.
- Exact scope of language/locale setup and update-status data.

## Acceptance criteria

- [ ] First login, skip, resume, second run, re-open and multiple-user cases behave idempotently and independently.
- [ ] Offline, captive portal, missing optional components, denied privileges and failed updates never block safe completion or claim success.
- [ ] An unconfirmed display change automatically returns to the previous safe mode.
- [ ] No password, credential, pairing secret or private content is written to setup state/logs.
- [ ] StarSync pairing is optional and each capability is separately authorized; setup succeeds with no phone.
- [ ] Autostart is disabled only after successful completion for that user.
- [ ] DE/EN, keyboard-only, screen reader, high contrast, text scaling, small window and guest-session checks pass.
- [ ] Kosmos handoff accepts only a documented versioned non-sensitive schema; invalid versions fail safely.
