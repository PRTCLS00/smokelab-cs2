//! Configurable global keyboard shortcuts (manual alternative to GSI).
use crate::gsi_server::RoundStart;
use crate::state::{AppState, HotAction};
use crate::window;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

pub fn apply(app: &AppHandle) {
    let state = app.state::<AppState>();
    let s = state.settings();
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let mut registered = vec![];
    let mut errors = vec![];
    for (accel, action) in [(&s.hotkey_toggle, HotAction::Toggle), (&s.hotkey_instant, HotAction::Instant)] {
        if accel.trim().is_empty() {
            continue;
        }
        match accel.parse::<Shortcut>() {
            Ok(sc) => match gs.register(sc) {
                Ok(()) => registered.push((sc, action)),
                Err(e) => errors.push(format!("{accel}: {e}")),
            },
            Err(e) => errors.push(format!("{accel}: {e}")),
        }
    }
    *state.hotkeys.lock().unwrap_or_else(|e| e.into_inner()) = registered;
    *state.hotkey_errors.lock().unwrap_or_else(|e| e.into_inner()) = errors;
}

pub fn on_shortcut(app: &AppHandle, shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() != ShortcutState::Pressed {
        return;
    }
    let state = app.state::<AppState>();
    let action = state
        .hotkeys
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(s, _)| s == shortcut)
        .map(|(_, a)| *a);
    let Some(action) = action else { return };
    let Some(w) = window::main_window(app) else { return };
    let settings = state.settings();
    let (map_id, map_name, team) = {
        let mut g = state.gsi.lock().unwrap_or_else(|e| e.into_inner());
        g.tracker.user_took_over();
        (g.status.map_id.clone(), g.status.map_name.clone(), g.status.team.clone())
    };
    match action {
        HotAction::Toggle => {
            if window::is_visible(&w) {
                window::hide(&w);
            } else {
                window::show_no_activate(&w, settings.always_on_top);
            }
        }
        HotAction::Instant => {
            let _ = app.emit(
                "open-instant",
                RoundStart {
                    map_id: map_id.or(settings.last_map.clone()),
                    map_name: map_name.unwrap_or_default(),
                    side: team.unwrap_or(settings.last_side.clone()),
                },
            );
            window::show_no_activate(&w, settings.always_on_top);
        }
    }
}
