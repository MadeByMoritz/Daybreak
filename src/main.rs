mod logo;
use orbit_i18n::{tr, Language};
use orbit_kit::{
    geom::{Insets, Size},
    layout::{CrossAlign, Flex, Grid, Spacer, Surface},
    painter::Align,
    wayland::{self, WindowDesc},
    widgets::{Button, ButtonKind, ComboBox, Label, LabelStyle, ScrollArea, Separator, Switch},
    Action, ActionKind, App, WidgetId,
};
use orbit_settings::{DesktopSettings, Panel, PanelPosition, Store};
use std::{env, fs, io, path::PathBuf, process::Command};

#[derive(Clone, Copy)]
enum Cmd {
    Language,
    Next,
    Back,
    Skip,
    Open(&'static str),
    Height,
    Position,
    Toggle(fn(&mut Panel) -> &mut bool),
}
struct Wizard {
    page: usize,
    demo: bool,
    lang: Option<Language>,
    panel: Panel,
    links: Vec<(WidgetId, Cmd)>,
    error: Option<&'static str>,
}
const LAST: usize = 5;
fn state_path() -> Option<PathBuf> {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(".local/state"))
        })
        .map(|p| p.join("pinkstaros/daybreak/status"))
}
fn save(status: &str) -> io::Result<()> {
    let path = state_path().ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(path.parent().unwrap())?;
    orbit_settings::atomic::write_atomic(&path, status.as_bytes())
}
fn resume(status: &str) -> Option<usize> {
    match status {
        "done" | "skipped" => None,
        _ => Some(status.parse().ok().filter(|n| *n <= LAST).unwrap_or(0)),
    }
}
fn space(app: &mut App, parent: WidgetId) {
    let id = app.add_child(parent, Spacer::flexible());
    app.update_props(id, |p| p.flex = 1.);
}
fn save_panel(store: &Store, edit: impl FnOnce(&mut Panel)) -> io::Result<Panel> {
    let loaded = store.load::<DesktopSettings>();
    if !loaded.warnings.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "desktop.toml"));
    }
    let mut desktop = loaded.value;
    edit(&mut desktop.panel);
    store.save(&desktop)?;
    Ok(desktop.panel)
}
impl Wizard {
    fn draw(&mut self, app: &mut App) {
        self.links.clear();
        if let Some(old) = app.root() {
            app.remove(old);
        }
        let root = app.add(
            Flex::column()
                .padding(Insets::all(26.))
                .spacing(16.)
                .surface(Surface::Window),
        );
        app.set_root(root);
        let top = app.add_child(root, Flex::row().spacing(10.).cross(CrossAlign::Center));
        app.add_child(
            top,
            Label::new(if self.demo {
                tr("Ersteinrichtung · Vorschau")
            } else {
                tr("Ersteinrichtung")
            })
            .style(LabelStyle::Bold),
        );
        space(app, top);
        app.add_child(top, Label::new(tr("Sprache")));
        self.links.push((
            app.add_child(
                top,
                ComboBox::new(&["Deutsch", "English"])
                    .selected(usize::from(orbit_i18n::language() == Language::English)),
            ),
            Cmd::Language,
        ));
        let scroll = app.add_child(root, ScrollArea::vertical());
        app.update_props(scroll, |p| p.flex = 1.);
        let body = app.add_child(scroll, Flex::column().spacing(14.).padding(Insets::all(8.)));
        let (title,desc)=match self.page{
 0=>(tr("Willkommen bei PinkStarOS"),tr("Richte deinen Desktop ein. Du kannst später alles in den Einstellungen ändern.")),
 1=>(tr("Dein Desktop"),tr("Wähle Farben, Hintergrund und Schrift in den Orbit-Einstellungen.")),
 2=>(tr("Leiste und Uhr"),tr("Änderungen gelten sofort. Die Größe der Programme bleibt gleich.")),
 3=>(tr("Bildschirme"),tr("Prüfe die Anzeige in Orbit und bestätige das neue Bild, bevor die Zeit abläuft.")),
 4=>(tr("Geräte und Verbindungen"),tr("Richte Eingabe, Ton und Netzwerk ein. Zenit prüft Treiber und Firmware.")),
 _=>(tr("Zum Abschluss"),tr("Hier findest du weitere Einstellungen. Mit „Fertig“ schließt du die Einrichtung."))
 };
        if self.page == 0 {
            app.add_child(body, logo::Logo::new());
        }
        let align = if self.page == 0 {
            Align::Center
        } else {
            Align::Start
        };
        app.add_child(
            body,
            Label::new(title).style(LabelStyle::Heading).align(align),
        );
        app.add_child(body, Label::paragraph(desc).align(align));
        if self.page == 2 {
            let p = &mut self.panel;
            let row = app.add_child(body, Grid::new(2).spacing(16., 8.).stretch(1));
            app.add_child(row, Label::new(tr("Leistengröße")));
            let names: Vec<_> = (24..=64)
                .map(|h| format!("{} %", (h * 100 + 18) / 36))
                .collect();
            let refs: Vec<_> = names.iter().map(String::as_str).collect();
            self.links.push((
                app.add_child(
                    row,
                    ComboBox::new(&refs).selected((p.height.clamp(24, 64) - 24) as usize),
                ),
                Cmd::Height,
            ));
            app.add_child(row, Label::new(tr("Position")));
            self.links.push((
                app.add_child(
                    row,
                    ComboBox::new(&[tr("Unten"), tr("Oben")])
                        .selected(usize::from(p.position == PanelPosition::Top)),
                ),
                Cmd::Position,
            ));
            let grid = app.add_child(body, Grid::new(2).spacing(14., 10.).stretch(0).stretch(1));
            type Field = fn(&mut Panel) -> &mut bool;
            let fields: [(_, Field); 8] = [
                (tr("Automatisch ausblenden"), |p| &mut p.auto_hide),
                (tr("Suche anzeigen"), |p| &mut p.show_search),
                (tr("Akku in Prozent"), |p| &mut p.battery_percent),
                (tr("Fenstertitel"), |p| &mut p.task_titles),
                (tr("Datum"), |p| &mut p.clock_date),
                (tr("Sekunden"), |p| &mut p.clock_seconds),
                (tr("24-Stunden-Uhr"), |p| &mut p.clock_24h),
                (tr("Arbeitsflächen"), |p| &mut p.show_desktops),
            ];
            for (text, field) in fields {
                self.links.push((
                    app.add_child(grid, Switch::new(text).on(*field(p))),
                    Cmd::Toggle(field),
                ));
            }
        }
        let routes: &[(&str, &str)] = match self.page {
            1 => &[
                (tr("Design"), "look.theme"),
                (tr("Akzentfarbe"), "look.accent"),
                (tr("Hintergrundbild"), "bg.images"),
                (tr("Schriftgröße"), "look.font_scale"),
                (tr("Animationen"), "look.animations"),
                (tr("Barrierefreiheit"), "barrierefreiheit"),
            ],
            2 => &[(tr("Alle Leistenoptionen"), "leiste")],
            3 => &[
                (tr("Anordnung"), "display.arrangement"),
                (tr("Hauptbildschirm"), "display.primary"),
                (tr("Skalierung"), "display.scale"),
                (tr("Auflösung"), "display.mode"),
                (tr("Bildwiederholrate"), "display.refresh"),
                (tr("Spiegeln"), "display.mirror"),
                (tr("Ausrichtung"), "display.rotation"),
                (tr("Farbprofil"), "display.profile"),
            ],
            4 => &[
                (tr("Tastatur"), "tastatur"),
                (tr("Maus und Touchpad"), "maus"),
                (tr("Ton"), "ton"),
                ("Bluetooth", "bluetooth"),
                (tr("Netzwerk"), "netzwerk"),
                (tr("Freigaben"), "freigaben"),
                (tr("Drucker"), "drucker"),
                ("Zenit", "zenit"),
            ],
            5 => &[
                (tr("Benutzer"), "benutzer"),
                (tr("Datum und Uhrzeit"), "zeit"),
                (tr("Energie"), "energie"),
                (tr("Benachrichtigungen"), "benachrichtigungen"),
                (tr("Datenschutz"), "datenschutz"),
                (tr("Sicherheit"), "sicherheit"),
                (tr("Suche"), "suche"),
                (tr("Speicher"), "speicher"),
                (tr("Standardprogramme"), "standardprogramme"),
                (tr("Autostart"), "autostart"),
                (tr("Über PinkStarOS"), "ueber"),
            ],
            _ => &[],
        };
        if !routes.is_empty() {
            let grid = app.add_child(body, Grid::new(2).spacing(12., 12.).stretch(0).stretch(1));
            for &(label, key) in routes {
                self.links
                    .push((app.add_child(grid, Button::new(label)), Cmd::Open(key)));
            }
        }
        if let Some(message) = self.error {
            app.add_child(root, Label::paragraph(message));
        }
        app.add_child(root, Separator::horizontal());
        let foot = app.add_child(root, Flex::row().spacing(12.));
        let (label, cmd) = if self.page == 0 {
            (tr("Überspringen"), Cmd::Skip)
        } else {
            (tr("Zurück"), Cmd::Back)
        };
        self.links
            .push((app.add_child(foot, Button::new(label)), cmd));
        space(app, foot);
        let next = app.add_child(
            foot,
            Button::new(if self.page == LAST {
                tr("Fertig")
            } else {
                tr("Weiter")
            })
            .kind(ButtonKind::Default),
        );
        self.links.push((next, Cmd::Next));
        app.set_focus(Some(next));
    }
    fn change(&mut self, f: impl FnOnce(&mut Panel)) -> io::Result<()> {
        if self.demo {
            f(&mut self.panel)
        } else {
            self.panel = save_panel(&Store::from_env(), f)?;
        }
        Ok(())
    }
    fn handle(&mut self, a: Action) -> io::Result<bool> {
        let Some(&(_, cmd)) = self.links.iter().find(|(id, _)| *id == a.source) else {
            return Ok(false);
        };
        match (cmd, a.kind) {
            (Cmd::Language, ActionKind::Selected(Some(i))) => {
                let lang = if i == 1 {
                    Language::English
                } else {
                    Language::German
                };
                self.lang = Some(lang);
                orbit_i18n::set_language(lang);
            }
            (Cmd::Skip, ActionKind::Clicked) | (Cmd::Next, ActionKind::Clicked)
                if matches!(cmd, Cmd::Skip) || self.page == LAST =>
            {
                if !self.demo {
                    save(if self.page == LAST { "done" } else { "skipped" })?;
                }
                return Ok(true);
            }
            (Cmd::Back | Cmd::Next, ActionKind::Clicked) => {
                let n = if matches!(cmd, Cmd::Back) {
                    self.page - 1
                } else {
                    self.page + 1
                };
                if !self.demo {
                    if !state_path()
                        .and_then(|p| fs::read_to_string(p).ok())
                        .is_some_and(|s| resume(&s).is_none())
                    {
                        save(&n.to_string())?;
                    }
                    self.panel = Store::from_env().load::<DesktopSettings>().value.panel;
                }
                self.page = n;
            }
            (Cmd::Open(key), ActionKind::Clicked) => {
                let mut c = Command::new("/usr/bin/orbit-settings");
                c.arg(key);
                if self.demo {
                    c.arg("--demo");
                }
                if let Some(l) = self.lang {
                    c.args(["--lang", if l == Language::English { "en" } else { "de" }]);
                }
                let mut child = c.spawn()?;
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
            }
            (Cmd::Toggle(field), ActionKind::Toggled(on)) => self.change(|p| *field(p) = on)?,
            (Cmd::Height, ActionKind::Selected(Some(i))) if i <= 40 => {
                self.change(|p| p.height = 24 + i as u32)?
            }
            (Cmd::Position, ActionKind::Selected(Some(i))) => self.change(|p| {
                p.position = if i == 1 {
                    PanelPosition::Top
                } else {
                    PanelPosition::Bottom
                }
            })?,
            _ => {}
        }
        Ok(false)
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let (mut demo, mut first, mut lang) = (false, false, None);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" => demo = true,
            "--first-run" => first = true,
            "--lang" => {
                lang = Some(match args.next().as_deref() {
                    Some("en") => Language::English,
                    Some("de") => Language::German,
                    _ => return Err("--lang de|en".into()),
                })
            }
            "--help" => {
                println!("daybreak [--first-run] [--demo] [--lang de|en]");
                return Ok(());
            }
            _ => return Err(arg.into()),
        }
    }
    let mut page = 0;
    if first && !demo {
        if let Some(s) = state_path().and_then(|p| fs::read_to_string(p).ok()) {
            let Some(n) = resume(&s) else { return Ok(()) };
            page = n;
        }
    }
    orbit_i18n::add_catalog(include_str!("../i18n/en.toml"));
    let store = Store::from_env();
    orbit_settings::language::apply(&store);
    if let Some(l) = lang {
        orbit_i18n::set_language(l);
    }
    let mut wiz = Wizard {
        page,
        demo,
        lang,
        panel: store.load::<DesktopSettings>().value.panel,
        links: vec![],
        error: None,
    };
    wayland::run(move |rt| {
        orbit_look::follow(rt, |t| t)?;
        let w = rt.open_window(
            WindowDesc::toplevel(
                tr("Ersteinrichtung"),
                "org.pinkstaros.Daybreak",
                Size::new(740., 560.),
            ),
            |app| wiz.draw(app),
        )?;
        let shared = std::rc::Rc::new(std::cell::RefCell::new(wiz));
        if !demo {
            if let Ok(watch) = store.watch() {
                let state = shared.clone();
                rt.add_fd(watch, move |rt, watch| {
                    if watch.dispatch().is_empty() {
                        return;
                    }
                    let mut wiz = state.borrow_mut();
                    let old = orbit_i18n::language();
                    if wiz.lang.is_none() {
                        orbit_settings::language::apply(&store);
                    }
                    let panel = store.load::<DesktopSettings>().value.panel;
                    let changed = wiz.page == 2 && panel != wiz.panel;
                    wiz.panel = panel;
                    if changed || old != orbit_i18n::language() {
                        rt.set_title(w, tr("Ersteinrichtung"));
                        if let Some(app) = rt.ui(w) {
                            wiz.draw(app)
                        }
                    }
                })?;
            }
        }
        rt.on_action(w, move |rt, a| {
            let mut wiz = shared.borrow_mut();
            let old_lang = orbit_i18n::language();
            let old = (wiz.page, wiz.error);
            match wiz.handle(a) {
                Ok(true) => {
                    rt.quit();
                    return;
                }
                Ok(false) => wiz.error = None,
                Err(e) => {
                    eprintln!("Daybreak: {e}");
                    wiz.panel = Store::from_env().load::<DesktopSettings>().value.panel;
                    wiz.error = Some(if e.kind()==io::ErrorKind::InvalidData {tr("Prüfe desktop.toml in Orbit Settings. Die Datei blieb unverändert.")}else{tr("Vorgang fehlgeschlagen. Prüfe Orbit Settings und die Schreibrechte im Benutzerordner.")})
                }
            }
            if old_lang != orbit_i18n::language() {
                rt.set_title(w, tr("Ersteinrichtung"));
            } else if old == (wiz.page, wiz.error) && wiz.error.is_none() {
                return;
            }
            if let Some(app) = rt.ui(w) {
                wiz.draw(app);
            }
        });
        Ok(())
    })?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_run_status() {
        for k in 0..=LAST {
            assert_eq!(resume(&k.to_string()), Some(k));
        }
        for s in ["done", "skipped"] {
            assert_eq!(resume(s), None);
        }
        for s in ["", "999", "?"] {
            assert_eq!(resume(s), Some(0));
        }
    }
    #[test]
    fn translations() {
        orbit_i18n::check::assert_complete(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            include_str!("../i18n/en.toml"),
        );
    }
}
#[test]
fn protect_existing_preferences() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    let file = store.path::<DesktopSettings>();
    let original = "version = 2\n[panel]\nheight = 48\ncustom_test = \"keep\"\n";
    fs::write(&file, original).unwrap();
    assert!(save_panel(&store, |p| p.height = 32).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    fs::remove_file(&file).unwrap();
    save_panel(&store, |p| p.height = 48).unwrap();
    save_panel(&store, |p| p.clock_seconds = true).unwrap();
    let p = store.load::<DesktopSettings>().value.panel;
    assert!(p.clock_seconds);
    assert_eq!(p.height, 48);
}
