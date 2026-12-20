// SPDX-License-Identifier: LicenseRef-MOL-1.0
//! Daybreak wizard. Page lifecycle, timers and worker dispatch adapted from
//! Orbit 1.1.4 crates/orbit-settings-app/src/ui/window.rs.
use super::{logo, resume, save, state_path, LAST};
use orbit_i18n::{tr, Language};
use orbit_kit::{
    geom::{Insets, Size},
    layout::{CrossAlign, Flex, Spacer, Surface},
    painter::Align,
    wayland::{self, Repeat, Runtime, SourceId, Window, WindowDesc},
    widgets::{Button, ButtonKind, ComboBox, Label, LabelStyle, Separator},
    Action, ActionKind, App, WidgetId,
};
use orbit_settings::{DesktopSettings, InputSettings, Store};
use orbit_settings_app::{
    backend::{Backend, Done, Job, Later},
    catalog::Category,
    ui::{
        form::Builder,
        pages::{self, to_pixmap, Ctx, Effects, Page, Pictures},
        widgets::scroll::PageScroll,
    },
};
use orbit_system::EventReceiver;
use std::{
    cell::RefCell,
    fs,
    rc::Rc,
    sync::{mpsc, Arc},
    time::Duration,
};
const NOTE_TIME: Duration = Duration::from_secs(8);
const MAX_ROUNDS: usize = 4;
const GROUPS: [&[Category]; LAST + 1] = {
    use Category::*;
    [
        &[],
        &[Appearance, Accessibility],
        &[Panel, Notifications, Search],
        &[Display],
        &[
            Keyboard, Mouse, Sound, Network, Bluetooth, Sharing, Printers, Zenit,
        ],
        &[
            Power,
            DateTime,
            Users,
            Privacy,
            Security,
            Storage,
            DefaultApps,
            Startup,
            About,
        ],
        &[],
    ]
};
#[derive(Clone, Copy)]
struct Ids {
    lang: WidgetId,
    selector: Option<WidgetId>,
    scroll: WidgetId,
    status: WidgetId,
    back: WidgetId,
    next: WidgetId,
}
struct Bookend(bool);
impl Page for Bookend {
    fn build(&mut self, b: &mut Builder<'_>, page: WidgetId, _: &mut Ctx<'_>) {
        b.add(page, logo::Logo::new());
        let (title, desc) = if self.0 {
            (tr("Dein Desktop ist bereit"),tr("Du kannst die Einrichtung jederzeit erneut ausführen. Öffne dazu „Ersteinrichtung“ (DayBreak) im Startmenü."))
        } else {
            (tr("Willkommen bei PinkStarOS"),tr("Vielen Dank, dass du PinkStarOS installiert hast! Hier kannst du deinen Desktop einrichten."))
        };
        b.add(
            page,
            Label::new(title)
                .style(LabelStyle::Heading)
                .align(Align::Center),
        );
        b.add(page, Label::paragraph(desc).align(Align::Center));
    }
    fn action(&mut self, _: &mut App, _: &mut Ctx<'_>, _: &Action) -> bool {
        false
    }
}
fn create(step: usize, section: usize) -> Box<dyn Page> {
    match GROUPS[step].get(section) {
        Some(&cat) => pages::create(cat),
        None => Box::new(Bookend(step == LAST)),
    }
}
fn space(app: &mut App, parent: WidgetId) {
    let id = app.add_child(parent, Spacer::flexible());
    app.update_props(id, |p| p.flex = 1.);
}
fn chrome(app: &mut App, step: usize, section: usize, demo: bool) -> Ids {
    if let Some(old) = app.root() {
        app.remove(old);
    }
    let root = app.add(
        Flex::column()
            .padding(Insets::all(20.))
            .spacing(12.)
            .surface(Surface::Window),
    );
    app.set_root(root);
    let top = app.add_child(root, Flex::row().spacing(10.).cross(CrossAlign::Center));
    let title = match step {
        1 => tr("Dein Desktop"),
        2 => tr("Leiste und Uhr"),
        3 => tr("Bildschirme"),
        4 => tr("Geräte und Verbindungen"),
        5 => tr("System und Programme"),
        _ => tr("Ersteinrichtung"),
    };
    app.add_child(top, Label::new(title).style(LabelStyle::Heading));
    space(app, top);
    if demo {
        app.add_child(top, Label::new(tr("Vorschau")).style(LabelStyle::Dim));
    }
    app.add_child(top, Label::new(tr("Sprache")));
    let lang = app.add_child(
        top,
        ComboBox::new(&["Deutsch", "English"])
            .selected(usize::from(orbit_i18n::language() == Language::English)),
    );
    let selector = if GROUPS[step].len() > 1 {
        let row = app.add_child(root, Flex::row().spacing(12.).cross(CrossAlign::Center));
        app.add_child(row, Label::new(tr("Bereich")));
        let choices: Vec<_> = GROUPS[step].iter().map(|cat| cat.title()).collect();
        let id = app.add_child(row, ComboBox::new(&choices).selected(section));
        app.update_props(id, |p| p.flex = 1.);
        Some(id)
    } else {
        None
    };
    let scroll = app.add_child(root, PageScroll::new());
    app.update_props(scroll, |p| p.flex = 1.);
    app.add_child(root, Separator::horizontal());
    let foot = app.add_child(root, Flex::row().spacing(12.).cross(CrossAlign::Center));
    let back = app.add_child(
        foot,
        Button::new(if step == 0 {
            tr("Überspringen")
        } else {
            tr("Zurück")
        }),
    );
    let status = app.add_child(foot, Label::paragraph(""));
    app.update_props(status, |p| p.flex = 1.);
    let next = app.add_child(
        foot,
        Button::new(if step == LAST {
            tr("Fertig")
        } else {
            tr("Weiter")
        })
        .kind(ButtonKind::Default),
    );
    app.set_focus(Some(next));
    Ids {
        lang,
        selector,
        scroll,
        status,
        back,
        next,
    }
}
struct Shell {
    step: usize,
    sections: [usize; LAST + 1],
    category: Option<Category>,
    window: Window,
    ids: Ids,
    backend: Backend,
    pictures: Pictures,
    page: Box<dyn Page>,
    content: Option<WidgetId>,
    jobs: Option<mpsc::Sender<Job>>,
    tick: Option<SourceId>,
    in_tick: bool,
    note: Option<SourceId>,
    language: Option<Language>,
    stored_language: orbit_settings::Language,
}
type Shared = Rc<RefCell<Shell>>;
impl Shell {
    fn show_chrome(&mut self, rt: &mut Runtime) {
        if let Some(app) = rt.ui(self.window) {
            self.content = None;
            self.ids = chrome(
                app,
                self.step,
                self.sections[self.step],
                self.backend.is_demo(),
            );
        }
    }
    fn apply_desktop(&mut self, rt: &mut Runtime) -> bool {
        let desktop = self.backend.files.load::<DesktopSettings>();
        if desktop.locale.language != self.stored_language {
            self.stored_language = desktop.locale.language;
            self.language = None;
        }
        let language = self
            .language
            .unwrap_or_else(|| orbit_i18n::resolve_from_env(desktop.locale.language.as_str()));
        let changed = language != orbit_i18n::language();
        orbit_i18n::set_language(language);
        if changed {
            self.backend.language_changed();
        }
        let theme = look(&desktop, &self.backend);
        if *rt.theme() != theme {
            rt.set_theme(theme);
        }
        changed
    }

    fn build_page(&mut self, rt: &mut Runtime) -> Effects {
        let Some(app) = rt.ui(self.window) else {
            return Effects::default();
        };
        if let Some(old) = self.content.take() {
            app.remove(old);
        }
        let mut b = Builder::new(app);
        let content = b.page(self.ids.scroll);
        let mut cx = Ctx::new(&mut self.backend, &mut self.pictures);
        self.page.build(&mut b, content, &mut cx);

        self.content = Some(content);
        cx.out
    }

    /// Runs `f` with the page and returns what it asks for.
    fn with_page(
        &mut self,
        rt: &mut Runtime,
        f: impl FnOnce(&mut dyn Page, &mut App, &mut Ctx<'_>),
    ) -> Effects {
        let Some(app) = rt.ui(self.window) else {
            return Effects::default();
        };
        let mut cx = Ctx::new(&mut self.backend, &mut self.pictures);
        f(self.page.as_mut(), app, &mut cx);
        cx.out
    }

    fn show_note(&mut self, rt: &mut Runtime, me: &Shared, text: &str) {
        if let Some(app) = rt.ui(self.window) {
            pages::set_text(app, self.ids.status, text);
        }
        if let Some(old) = self.note.take() {
            rt.remove_source(old);
        }
        if text.is_empty() {
            return;
        }
        let me = Rc::clone(me);
        self.note = rt
            .add_timer(NOTE_TIME, move |rt| {
                // Taken out first: the timer is over once this returns.
                let Ok(mut shell) = me.try_borrow_mut() else {
                    return Repeat::After(Duration::from_millis(50));
                };
                shell.note = None;
                if let Some(app) = rt.ui(shell.window) {
                    pages::set_text(app, shell.ids.status, "");
                }
                Repeat::Stop
            })
            .ok();
    }

    /// Carries out what a page asked for, including what the follow-ups
    /// ask for in turn.
    fn settle(&mut self, rt: &mut Runtime, me: &Shared, mut fx: Effects) {
        for _ in 0..MAX_ROUNDS {
            for job in std::mem::take(&mut fx.jobs) {
                if let Some(tx) = &self.jobs {
                    if tx.send(job).is_err() {
                        self.jobs = None;
                    }
                }
            }
            if let Some(text) = fx.message.take() {
                self.show_note(rt, me, &text);
            }
            let mut relabel = false;
            if std::mem::take(&mut fx.theme) {
                relabel = self.apply_desktop(rt);
            }
            let next = if relabel {
                self.show_chrome(rt);
                self.build_page(rt)
            } else if std::mem::take(&mut fx.rebuild) {
                self.build_page(rt)
            } else if std::mem::take(&mut fx.refresh) {
                self.with_page(rt, |p, app, cx| p.refresh(app, cx))
            } else {
                break;
            };
            fx = next;
        }
        self.sync_tick(rt, me);
    }

    fn wants_tick(&self, rt: &Runtime) -> bool {
        let visible = rt.window_state(self.window).is_none_or(|s| !s.suspended);
        visible && self.page.ticks()
    }

    /// The clock runs only while the page shows something that moves and
    /// the window can be seen.
    fn sync_tick(&mut self, rt: &mut Runtime, me: &Shared) {
        if self.in_tick {
            // The timer decides for itself when its callback returns; a
            // source must not be removed from inside its own callback.
            return;
        }
        match (self.wants_tick(rt), self.tick) {
            (true, None) => {
                let me = Rc::clone(me);
                self.tick = rt
                    .add_timer(Duration::from_secs(1), move |rt| {
                        let Ok(mut shell) = me.try_borrow_mut() else {
                            return Repeat::After(Duration::from_secs(1));
                        };
                        shell.in_tick = true;
                        let fx = shell.with_page(rt, |p, app, cx| p.tick(app, cx));
                        shell.settle(rt, &me, fx);
                        shell.in_tick = false;
                        if shell.wants_tick(rt) {
                            Repeat::After(Duration::from_secs(1))
                        } else {
                            shell.tick = None;
                            Repeat::Stop
                        }
                    })
                    .ok();
            }
            (false, Some(id)) => {
                rt.remove_source(id);
                self.tick = None;
            }
            _ => {}
        }
    }

    fn navigate(&mut self, rt: &mut Runtime, me: &Shared, step: usize, section: usize) {
        let fx = self.with_page(rt, |p, _, cx| p.leave(cx));
        self.settle(rt, me, fx);
        self.step = step;
        self.sections[step] = section;
        self.category = GROUPS[step].get(section).copied();
        self.page = create(step, section);
        self.show_chrome(rt);
        let fx = self.build_page(rt);
        self.settle(rt, me, fx);
    }
    fn on_action(&mut self, rt: &mut Runtime, me: &Shared, action: Action) {
        let id = action.source;
        if id == self.ids.lang {
            if let ActionKind::Selected(Some(i)) = action.kind {
                if self
                    .backend
                    .files
                    .update::<DesktopSettings>(|desktop| {
                        desktop.locale.language = if i == 1 {
                            orbit_settings::Language::En
                        } else {
                            orbit_settings::Language::De
                        };
                    })
                    .is_err()
                {
                    self.show_chrome(rt);
                    let fx = self.build_page(rt);
                    self.settle(rt, me, fx);
                    self.show_note(rt, me, tr("Sprache konnte nicht gespeichert werden."));
                    return;
                }
                self.language = Some(if i == 1 {
                    Language::English
                } else {
                    Language::German
                });
                self.on_files(rt, me);
            }
        } else if Some(id) == self.ids.selector {
            if let ActionKind::Selected(Some(i)) = action.kind {
                if i < GROUPS[self.step].len() && i != self.sections[self.step] {
                    self.navigate(rt, me, self.step, i);
                }
            }
        } else if (id == self.ids.next || id == self.ids.back)
            && matches!(action.kind, ActionKind::Clicked)
        {
            let forward = id == self.ids.next;
            let n = if forward {
                self.step.checked_add(1).filter(|n| *n <= LAST)
            } else {
                self.step.checked_sub(1)
            };
            if !self.backend.is_demo() {
                let finished = state_path()
                    .and_then(|p| fs::read_to_string(p).ok())
                    .is_some_and(|s| resume(&s).is_none());
                if !finished {
                    let status = match n {
                        Some(step) => step.to_string(),
                        None if forward => "done".into(),
                        None => "skipped".into(),
                    };
                    if save(&status).is_err() {
                        self.show_note(rt, me, tr("Fortschritt konnte nicht gespeichert werden."));
                        return;
                    }
                }
            }
            if let Some(step) = n {
                self.navigate(rt, me, step, self.sections[step]);
            } else {
                rt.quit();
            }
        } else {
            if self.category == Some(Category::Panel)
                && !self.backend.is_demo()
                && !Store::from_env()
                    .load::<DesktopSettings>()
                    .warnings
                    .is_empty()
            {
                self.show_note(
                    rt,
                    me,
                    tr("Prüfe desktop.toml. Die Datei blieb unverändert."),
                );
                let fx = self.build_page(rt);
                self.settle(rt, me, fx);
                return;
            }
            let fx = self.with_page(rt, |p, app, cx| {
                p.action(app, cx, &action);
            });
            self.settle(rt, me, fx);
        }
    }
    fn on_done(&mut self, rt: &mut Runtime, me: &Shared, done: Done) {
        match &done {
            Done::Thumbnail(path, result) | Done::Square(path, result) => {
                let picture = result.as_ref().ok().and_then(to_pixmap);
                if let Err(e) = result {
                    eprintln!("no preview for {}: {e}", path.display());
                }
                self.pictures.insert(path.clone(), picture);
            }
            Done::Users(users) => {
                self.backend.snap.users = users.clone();
                if self.category == Some(Category::Users) {
                    let fx = self.with_page(rt, |p, app, cx| p.refresh(app, cx));
                    self.settle(rt, me, fx);
                }
                return;
            }
            Done::Handling(handling) => {
                self.backend.snap.handling = Some(handling.clone());
                if self.category == Some(Category::Power) {
                    let fx = self.with_page(rt, |p, app, cx| p.refresh(app, cx));
                    self.settle(rt, me, fx);
                }
                return;
            }
            Done::Locale(state) => {
                self.backend.snap.locale = state.clone();
                self.backend.snap.locale_loaded = true;
                if self.category == Some(Category::DateTime) {
                    let fx = self.with_page(rt, |p, app, cx| p.refresh(app, cx));
                    self.settle(rt, me, fx);
                }
                return;
            }
            Done::LocaleSet(Ok(entries)) => {
                self.backend.snap.locale.entries = entries.clone();
            }
            Done::User(user) => {
                let changed = self.backend.snap.user != *user;
                self.backend.snap.user = user.clone();
                if changed && self.category == Some(Category::Users) {
                    let fx = self.with_page(rt, |p, app, cx| p.refresh(app, cx));
                    self.settle(rt, me, fx);
                }
                return;
            }
            _ => {}
        }
        let fx = self.with_page(rt, |p, app, cx| p.done(app, cx, &done));
        self.settle(rt, me, fx);
    }

    fn on_system(&mut self, rt: &mut Runtime, me: &Shared, events: Vec<orbit_system::Event>) {
        let mut refresh = false;
        let mut note = None;
        for e in events {
            let update = self.backend.on_event(e);
            refresh |= self.category.is_some() && update.category == self.category;
            note = update.message.or(note);
        }
        let mut fx = if refresh {
            self.with_page(rt, |p, app, cx| p.refresh(app, cx))
        } else {
            Effects::default()
        };
        if fx.message.is_none() {
            fx.message = note;
        }
        self.settle(rt, me, fx);
    }

    /// The settings files changed on disk: another program, an editor, or
    /// this window itself a moment ago.
    fn on_files(&mut self, rt: &mut Runtime, me: &Shared) {
        if self.apply_desktop(rt) {
            self.show_chrome(rt);
            let fx = self.build_page(rt);
            self.settle(rt, me, fx);
        }
    }
}
fn look(desktop: &DesktopSettings, backend: &Backend) -> orbit_kit::theme::Theme {
    let mut theme = orbit_look::theme(desktop);
    let ms = backend
        .files
        .load::<InputSettings>()
        .pointer
        .double_click_ms;
    theme.double_click = std::time::Duration::from_millis(u64::from(ms));
    theme
}

pub fn open(
    rt: &mut Runtime,
    step: usize,
    language: Option<Language>,
    backend: Backend,
    events: Option<EventReceiver>,
) -> Result<(), wayland::Error> {
    let desktop = backend.files.load::<DesktopSettings>();
    rt.set_theme(look(&desktop, &backend));
    let mut ids = None;
    let mut desc =
        WindowDesc::toplevel("DayBreak", "org.pinkstaros.Daybreak", Size::new(860., 630.));
    desc.min_size = Some(Size::new(560., 360.));
    let window = rt.open_window(desc, |app| {
        ids = Some(chrome(app, step, 0, backend.is_demo()))
    })?;
    let Some(ids) = ids else {
        return Err(wayland::Error::EventLoop("window was not built".into()));
    };

    let runner = backend.runner();
    let load_user = (!backend.is_demo()).then(|| Job::LoadUser(backend.snap.user.clone()));
    let watcher = (!backend.files.is_memory())
        .then(|| Store::from_env().watch())
        .and_then(|w| match w {
            Ok(w) => Some(w),
            Err(e) => {
                eprintln!("settings are not watched: {e}");
                None
            }
        });
    let me: Shared = Rc::new(RefCell::new(Shell {
        window,

        step,
        sections: [0; LAST + 1],
        ids,
        backend,
        pictures: Pictures::default(),
        category: GROUPS[step].first().copied(),
        page: create(step, 0),
        content: None,
        jobs: None,
        tick: None,
        in_tick: false,
        note: None,
        language,
        stored_language: desktop.locale.language,
    }));
    let s = Rc::clone(&me);
    let results = rt.channel(move |rt, done: Done| {
        if let Ok(mut shell) = s.try_borrow_mut() {
            shell.on_done(rt, &s, done);
        }
    })?;
    let later = results.clone();
    let runner = runner.later(Later(Arc::new(move |done| {
        later.send(done);
    })));
    let (tx, rx) = mpsc::channel::<Job>();
    std::thread::Builder::new()
        .name("daybreak-work".into())
        .spawn(move || {
            for job in rx {
                runner.run(job, &mut |done| {
                    results.send(done);
                });
            }
        })
        .map_err(|e| wayland::Error::EventLoop(e.to_string()))?;

    {
        let mut shell = me.borrow_mut();
        shell.jobs = Some(tx);
        let mut fx = shell.build_page(rt);
        fx.jobs.extend(load_user);
        shell.settle(rt, &me, fx);
    }

    let s = Rc::clone(&me);
    rt.on_action(window, move |rt, action| {
        if let Ok(mut shell) = s.try_borrow_mut() {
            shell.on_action(rt, &s, action);
        }
    });
    let s = Rc::clone(&me);
    rt.on_close(window, move |rt| {
        if let Ok(mut shell) = s.try_borrow_mut() {
            let fx = shell.with_page(rt, |p, _, cx| p.leave(cx));
            shell.settle(rt, &s, fx);
        }
        rt.quit();
    });
    let s = Rc::clone(&me);
    rt.on_state(window, move |rt, _| {
        if let Ok(mut shell) = s.try_borrow_mut() {
            shell.sync_tick(rt, &s);
        }
    });
    if let Some(events) = events {
        let s = Rc::clone(&me);
        rt.add_fd(events, move |rt, events| {
            let list = events.drain();
            if let Ok(mut shell) = s.try_borrow_mut() {
                shell.on_system(rt, &s, list);
            }
        })?;
    }
    if let Some(watcher) = watcher {
        let s = Rc::clone(&me);
        rt.add_fd(watcher, move |rt, w| {
            if !w.dispatch().is_empty() {
                if let Ok(mut shell) = s.try_borrow_mut() {
                    shell.on_files(rt, &s);
                }
            }
        })?;
    }

    Ok(())
}
#[test]
fn all_settings_are_reachable_once() {
    let all: Vec<_> = GROUPS.iter().flat_map(|g| g.iter().copied()).collect();
    assert_eq!(all.len(), Category::ALL.len());
    for cat in Category::ALL {
        assert!(all.contains(&cat));
    }
}

#[test]
fn render_wizard_and_every_section_in_both_languages() {
    orbit_i18n::add_catalog(include_str!("../i18n/en.toml"));
    orbit_i18n::add_catalog(orbit_settings_app::CATALOG_EN);
    for language in [Language::German, Language::English] {
        orbit_i18n::set_language(language);
        let mut backend = Backend::demo(vec![]);
        let mut pictures = Pictures::default();
        let theme = look(&backend.files.load::<DesktopSettings>(), &backend);
        let mut app = App::new(theme, Size::new(860., 630.), 1.).unwrap();
        for (step, group) in GROUPS.iter().enumerate() {
            for section in 0..group.len().max(1) {
                let ids = chrome(&mut app, step, section, true);
                let mut page = create(step, section);
                let mut cx = Ctx::new(&mut backend, &mut pictures);
                let mut builder = Builder::new(&mut app);
                let content = builder.page(ids.scroll);
                page.build(&mut builder, content, &mut cx);
                app.render();
                let next = app.rect(ids.next).unwrap();
                assert!(
                    next.w > 0. && next.y + next.h <= 630.,
                    "step {step} section {section}"
                );
                assert!(app.rect(content).unwrap().h > 0.);
                page.leave(&mut cx);
            }
        }
    }
}

#[test]
fn embedded_panel_changes_survive_rebuilding_the_page() {
    fn find_combo(app: &App, node: WidgetId) -> Option<WidgetId> {
        if app.widget::<ComboBox>(node).is_some() {
            return Some(node);
        }
        app.children(node)
            .iter()
            .find_map(|&child| find_combo(app, child))
    }
    let mut backend = Backend::demo(vec![]);
    let mut pictures = Pictures::default();
    let theme = look(&backend.files.load::<DesktopSettings>(), &backend);
    let mut app = App::new(theme, Size::new(860., 630.), 1.).unwrap();
    let ids = chrome(&mut app, 2, 0, true);
    let mut builder = Builder::new(&mut app);
    let content = builder.page(ids.scroll);
    let mut page = create(2, 0);
    let mut cx = Ctx::new(&mut backend, &mut pictures);
    page.build(&mut builder, content, &mut cx);
    let row = builder
        .marks
        .iter()
        .find(|(key, _)| *key == "panel.scale")
        .unwrap()
        .1;
    let source = find_combo(&app, row).unwrap();
    assert!(page.action(
        &mut app,
        &mut cx,
        &Action {
            source,
            kind: ActionKind::Selected(Some(24))
        }
    ));
    page.leave(&mut cx);
    let ids = chrome(&mut app, 2, 0, true);
    let mut builder = Builder::new(&mut app);
    let content = builder.page(ids.scroll);
    create(2, 0).build(&mut builder, content, &mut cx);
    assert_eq!(cx.load::<DesktopSettings>().panel.height, 48);
}
