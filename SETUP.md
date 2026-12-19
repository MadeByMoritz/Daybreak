# Daybreak 0.1.0 für Orbit DE 1.1.4

Daybreak startet über das Anwendungsmenü oder mit `daybreak`. Auf der Startseite lässt sich die Einrichtung überspringen. „Weiter“ führt über Aussehen, Leiste, Bildschirme und Geräte zu den übrigen Systemeinstellungen.

Die Leiste ändert sich sofort im aktuellen Benutzerkonto. Zurück und Schließen behalten diese Änderungen bei. Die übrigen Schaltflächen öffnen Orbit Settings am gewählten Ziel. Dort lassen sich Änderungen prüfen und bestätigen. Nach dem Schließen des Einstellungsfensters geht es in Daybreak weiter. Für Hardwareberichte benötigt die Zenit-Seite zusätzlich Zenit.

## Sitzung und Tests

- `daybreak --first-run` setzt einen offenen Durchlauf fort und bleibt nach Überspringen oder Fertig geschlossen. Der Sitzungsstarter kann diesen Befehl einmal pro Anmeldung aufrufen. Das Paket richtet keinen Autostart ein.
- `daybreak` öffnet die Begrüßung jederzeit erneut.
- `daybreak --demo --lang en` startet eine englische Vorschau ohne Speichern. Auch Orbit Settings erhält das Demo-Flag. Für Deutsch gilt `--lang de`.
- Die aktuelle Seite oder der Abschluss steht unter `$XDG_STATE_HOME/pinkstaros/daybreak/status`, standardmäßig in `~/.local/state/pinkstaros/daybreak/status`. Es gibt keinen systemweiten Einrichtungsstatus.

## Bauen auf Debian 13

Rust gemäß rust-toolchain.toml, Git, build-essential, pkg-config, libxkbcommon-dev und dpkg-dev bereitstellen. Orbit Kit wird aus dem in Cargo.toml festgelegten Git-Commit gebaut.

```sh
cargo fetch --locked
cargo fmt --check
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
./packaging/build.sh
```

Das Paket liegt in target/. Vor der Integration in ein Systemabbild in einem separaten Benutzerkonto Überspringen, Wiederaufnahme, Zurück, Sprachwechsel, Größenänderung und die Bildschirmbestätigung auf echten Monitoren testen.
