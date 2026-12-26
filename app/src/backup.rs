//! Settings > General: export the settings and the effect favourites to a file, and bring such a file back.
//!
//! The same file in the FFmpeg Video Studio and the FFmpeg Audio Studio: a change to one is made to the other.

use crate::{
    catalog::{UisBackupError, UisStgBackup, file_name, pack, unpack},
    i18n,
    settings::{self, Settings},
};
use dioxus::prelude::*;
use engine::effects;
use serde_json::{Value, json};
use std::fs;

const APP: &str = env!("CARGO_PKG_NAME");
/// What was there before the last import, in the app's own folder. It is an export like any other: it can be imported.
const KEPT: &str = "before-import.json";

#[derive(Clone)]
struct Incoming {
    settings: Settings,
    /// `None` = the file says nothing about favourites: they stay. `Some(None)` = the catalogue's standard effects.
    favourites: Option<Option<Vec<String>>>,
}

/// What the field says after an export or an import.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Said {
    Imported,
    OtherApp,
    BadFile,
    Failed,
    NoFavourites,
}

/// The text of an export of what is there now.
fn export_text(current: &Settings) -> Option<String> {
    let mut data = json!({ "settings": serde_json::to_value(current).ok()? });
    // Without an installed catalogue the favourites cannot be read: saying nothing keeps them as they are on import.
    if effects::catalog().is_some() {
        data["favourites"] = json!(effects::favourites());
    }
    Some(pack(APP, env!("CARGO_PKG_VERSION"), data))
}

/// What an export brings, or why it is refused.
fn incoming(text: &str) -> Result<Incoming, Said> {
    let data = unpack(APP, text).map_err(|e| match e {
        UisBackupError::OtherApp => Said::OtherApp,
        UisBackupError::NotABackup => Said::BadFile,
    })?;
    let settings = data.get("settings").and_then(|s| settings::from_text(&s.to_string())).ok_or(Said::BadFile)?;
    let favourites = match data.get("favourites") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(keys) => Some(Some(serde_json::from_value(keys.clone()).map_err(|_| Said::BadFile)?)),
    };
    Ok(Incoming { settings, favourites })
}

#[component]
pub fn BackupSetting(mut settings: Signal<Settings>) -> Element {
    let mut pending = use_signal(|| Option::<Incoming>::None);
    // The words are looked up at each render: an import may change the language.
    let mut said = use_signal(|| Option::<Said>::None);
    let code = settings.read().lang.clone();
    let t = |key: &str| i18n::t(&code, key);
    let (message, failed) = match said() {
        None => (String::new(), false),
        Some(now) => (
            match now {
                Said::Imported => t("msgStgBackupImported"),
                Said::OtherApp => t("msgStgBackupOtherApp"),
                Said::BadFile => t("msgStgBackupBadFile"),
                Said::Failed => t("msgStgBackupFailed"),
                Said::NoFavourites => t("msgStgBackupNoFavourites"),
            },
            now != Said::Imported,
        ),
    };

    rsx! {
        UisStgBackup {
            label: t("lblStgBackup"),
            hint: t("msgStgBackupHint"),
            btn_export: t("btnStgBackupExport"),
            btn_import: t("btnStgBackupImport"),
            message,
            failed,
            asking: pending.read().is_some(),
            ask_title: t("ttlStgBackupAsk"),
            ask_text: t("msgStgBackupAsk"),
            btn_cancel: t("btnStgBackupCancel"),
            btn_replace: t("btnStgBackupReplace"),
            on_export: move |_| {
                let window = dioxus::desktop::window();
                spawn(async move {
                    said.set(None);
                    let picked = rfd::AsyncFileDialog::new().set_parent(&window.window).set_file_name(file_name(crate::APP_NAME).await).add_filter("JSON", &["json"]).save_file().await;
                    let Some(file) = picked else { return };
                    let written = export_text(&settings.peek()).is_some_and(|text| fs::write(file.path(), text).is_ok());
                    if !written {
                        said.set(Some(Said::Failed));
                    }
                });
            },
            on_import: move |_| {
                let window = dioxus::desktop::window();
                spawn(async move {
                    said.set(None);
                    let Some(file) = rfd::AsyncFileDialog::new().set_parent(&window.window).add_filter("JSON", &["json"]).pick_file().await else { return };
                    match fs::read_to_string(file.path()).map_err(|_| Said::BadFile).and_then(|text| incoming(&text)) {
                        Ok(new) => pending.set(Some(new)),
                        Err(why) => said.set(Some(why)),
                    }
                });
            },
            on_replace: move |_| {
                let Some(new) = pending.write().take() else { return };
                // No copy of what is there, no import.
                let kept = settings::app_dir().zip(export_text(&settings.peek())).is_some_and(|(dir, text)| fs::create_dir_all(&dir).is_ok() && fs::write(dir.join(KEPT), text).is_ok());
                if !kept {
                    said.set(Some(Said::Failed));
                    return;
                }
                settings.set(new.settings);
                // A list can only be kept once a catalogue is installed; taking a choice back where there is none changes nothing.
                let lost = new.favourites.is_some_and(|keys| {
                    let some = keys.is_some();
                    effects::set_favourites(keys).is_err() && some
                });
                said.set(Some(if lost { Said::NoFavourites } else { Said::Imported }));
            },
            on_cancel: move |_| pending.set(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_export_brings_back_the_settings_and_the_favourites() {
        let current = Settings { theme: "dark".to_owned(), ..Settings::default() }.repaired();
        let data = json!({ "settings": serde_json::to_value(&current).unwrap(), "favourites": ["equalizer"] });
        let back = incoming(&pack(APP, "1.0.0", data)).ok().unwrap();
        assert_eq!(serde_json::to_value(&back.settings).unwrap(), serde_json::to_value(&current).unwrap());
        assert_eq!(back.favourites, Some(Some(vec!["equalizer".to_owned()])));
    }

    #[test]
    fn a_file_that_holds_no_settings_is_refused() {
        for data in [json!({}), json!({ "settings": 3 }), json!({ "settings": { "presets": "x" } }), json!({ "settings": {}, "favourites": 4 })] {
            assert_eq!(incoming(&pack(APP, "1.0.0", data)).err(), Some(Said::BadFile));
        }
        assert_eq!(incoming(&pack("another", "1.0.0", json!({}))).err(), Some(Said::OtherApp));
        assert_eq!(incoming(&pack(APP, "1.0.0", json!({ "settings": {} }))).ok().unwrap().favourites, None);
    }
}
