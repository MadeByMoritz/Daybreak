# DayBreak 1.0.5 für Orbit DE 1.3.0

Die Ersteinrichtung startet über den Menüeintrag Ersteinrichtung (DayBreak) oder mit `daybreak`. Auf der Startseite lässt sich die Einrichtung überspringen. „Weiter“ führt über Aussehen, Leiste, Bildschirme und Geräte zu den übrigen Systemeinstellungen.

Die Leiste ändert sich sofort im aktuellen Benutzerkonto. Zurück und Schließen behalten diese Änderungen bei. Alle 23 Orbit-Bereiche laufen im selben Fenster. Über „Bereich“ wechselst du innerhalb eines Schrittes die Seite. „Weiter“ und „Zurück“ wechseln die Schritte. Die erste Seite begrüßt dich, die letzte erklärt, wie du DayBreak später erneut starten kannst. Für Hardwareberichte benötigt die Zenit-Seite zusätzlich Zenit.

## Sitzung und Tests

- `daybreak --first-run` setzt einen offenen Durchlauf fort und bleibt nach Überspringen oder Fertig geschlossen. Das Paket installiert dazu den Eintrag daybreak-first-run.desktop unter /etc/xdg/autostart für PinkStarOS. Jedes Konto hat seinen eigenen Status. Auch bestehende Konten ohne Abschluss sehen den Assistenten bei der nächsten Anmeldung.
- `daybreak` öffnet die Begrüßung jederzeit erneut.
- `daybreak --demo --lang en` startet eine englische Vorschau ohne Speichern. Die eingebetteten Seiten verwenden dabei das Demo-Backend. Für Deutsch gilt `--lang de`.
- Die aktuelle Seite oder der Abschluss steht unter `$XDG_STATE_HOME/pinkstaros/daybreak/status`, standardmäßig in `~/.local/state/pinkstaros/daybreak/status`. Es gibt keinen systemweiten Einrichtungsstatus.

## Bauen auf Debian 13

Rust gemäß rust-toolchain.toml, Git, build-essential, pkg-config, libpam0g-dev, libxkbcommon-dev und dpkg-dev bereitstellen. Orbit Kit wird aus dem in Cargo.toml festgelegten Git-Commit gebaut.

```sh
cargo fetch --locked
cargo fmt --check
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
./packaging/build.sh
```

Das Paket liegt in target/. Vor der Integration in ein Systemabbild in einem separaten Benutzerkonto Überspringen, Wiederaufnahme, Zurück, Sprachwechsel, Größenänderung und die Bildschirmbestätigung auf echten Monitoren testen.

Die Sprachauswahl gilt für den laufenden Assistenten samt eingebetteten Seiten. Beim nächsten Start gilt wieder die Orbit-Sprache. Nach einem Abschluss aktiviert manuelles Öffnen den automatischen Start nicht erneut.

Die beiden eingebetteten Original-Logos mit Unterzeile stammen aus [PinkStarOS](https://github.com/MadeByMoritz/PinkStarOS/tree/main/branding/logos/03-logo/png), jeweils pinkstaros-logo-farbig-fuer-hell bzw. -dunkel mit 1024 Pixel Breite. Die Markenrechte verbleiben beim Rechteinhaber.
