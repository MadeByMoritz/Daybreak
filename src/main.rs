// SPDX-License-Identifier: LicenseRef-MOL-1.0
mod logo;
mod setup;
use orbit_i18n::Language;
use orbit_kit::wayland;
use orbit_settings::{background, Store};
use orbit_settings_app::backend::Backend;
use orbit_xdg::BaseDirs;
use std::{env, fs, io, path::PathBuf};
const LAST: usize = 6;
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
fn main() -> Result<(), Box<dyn std::error::Error>> {
    orbit_i18n::add_catalog(include_str!("../i18n/en.toml"));
    let store = Store::from_env();
    orbit_settings::language::apply(&store);
    let mut args = arguments().skip(1);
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
                if let Some(l) = lang {
                    orbit_i18n::set_language(l);
                }
                println!("{}", orbit_i18n::tr("Ersteinrichtung für PinkStarOS"));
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
    if let Some(l) = lang {
        orbit_i18n::set_language(l);
    }

    orbit_i18n::add_catalog(orbit_settings_app::CATALOG_EN);
    let (backend, events) = if demo {
        (
            Backend::demo(background::default_dirs(&BaseDirs::from_process())),
            None,
        )
    } else {
        Backend::real()
    };
    wayland::run(move |rt| setup::open(rt, page, lang, backend, events))?;
    Ok(())
}

/// The command line like `std::env::args`. That one ends the program with a
/// panic when an argument is not UTF-8; here such an argument arrives in a
/// readable form and is answered like any other unknown argument.
fn arguments() -> impl ExactSizeIterator<Item = String> {
    std::env::args_os().map(|argument| argument.to_string_lossy().into_owned())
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
