<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/dunkel.png">
    <img src="assets/hell.png" width="420" alt="PinkStar Operating System">
  </picture>
</p>

# DayBreak

DayBreak ist die Ersteinrichtung für [PinkStarOS](https://github.com/MadeByMoritz/PinkStarOS). Vom ersten Hintergrundbild bis zum zweiten Monitor richtest du deinen Desktop in einem Fenster ein. DayBreak verwendet Orbit Kit und bindet alle 23 Einstellungsbereiche von Orbit direkt ein.

[Version 1.0.5 herunterladen](https://github.com/MadeByMoritz/Daybreak/releases/tag/v1.0.5) · [Bedienung und Build](SETUP.md) · [Orbit](https://github.com/MadeByMoritz/orbit)

## Beim ersten Start

Bei der nächsten Orbit-Anmeldung begrüßt DayBreak jedes Konto, das die Einrichtung noch nicht abgeschlossen oder übersprungen hat. Du kannst zwischen Deutsch und Englisch wechseln. Mit **Weiter** und **Zurück** wechselst du den Schritt, mit **Bereich** wählst du die passende Einstellungsseite.

- Wähle Design, Hintergrundbild und Schriftgröße.
- Passe Leiste und Uhr unabhängig von der Bildschirmskalierung an.
- Ordne Monitore an und prüfe Auflösung und Bildwiederholrate.
- Richte Tastatur, Touchpad, Ton und Netzwerk ein. Für Treiber und Firmware steht die Integration mit [Zenit](https://github.com/MadeByMoritz/Zenit) bereit.

Änderungen an der Leiste gelten sofort. Wenn du das Fenster schließt, setzt DayBreak einen offenen Durchlauf bei der nächsten Anmeldung fort. **Fertig** und **Überspringen** beenden den automatischen Start für dein Konto. Über **Ersteinrichtung** (DayBreak) im Startmenü kannst du die Einrichtung jederzeit wiederholen.

## Installation

Du benötigst Debian 13 für amd64 mit Orbit ab 1.3.0. Lade das Debian-Paket und `SHA256SUMS` aus demselben Release herunter. Führe im Download-Ordner Folgendes aus.

```sh
sha256sum -c SHA256SUMS && sudo apt install "$PWD/daybreak_1.0.5_amd64.deb"
```

## Vorschau ohne Speichern

```sh
daybreak --demo --lang de
daybreak --demo --lang en
```

Die Vorschau verwendet simulierte Geräte. Mit `daybreak` startest du die Einrichtung für dein tatsächliches Benutzerkonto.

## Lizenz

[Moritz Open License 1.0](LICENSE). Die Lizenzen der eingebundenen Bibliotheken stehen in [THIRD-PARTY-LICENSES](THIRD-PARTY-LICENSES) und im Paket unter `/usr/share/doc/daybreak/`.
