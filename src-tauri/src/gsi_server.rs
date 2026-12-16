//! Local HTTP listener for CS2 GSI pushes (127.0.0.1 only).
use crate::gsi::{self, Action, AutoRules, Payload};
use crate::state::AppState;
use crate::window;
use serde::Serialize;
use std::io::Read;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundStart {
    pub map_id: Option<String>,
    pub map_name: String,
    pub side: String,
}

pub fn stop(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut g = state.gsi.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = g.server.take() {
        s.unblock();
    }
    g.status = Default::default();
    g.error = None;
}

/// (Re)start the listener according to current settings.
pub fn restart(app: &AppHandle) {
    stop(app);
    let state = app.state::<AppState>();
    let settings = state.settings();
    if !settings.gsi_enabled {
        return;
    }
    let port = settings.gsi_port;
    match tiny_http::Server::http(("127.0.0.1", port)) {
        Ok(server) => {
            let server = Arc::new(server);
            {
                let mut g = state.gsi.lock().unwrap_or_else(|e| e.into_inner());
                g.server = Some(server.clone());
                g.port = port;
            }
            let app = app.clone();
            std::thread::Builder::new()
                .name("gsi-listener".into())
                .spawn(move || serve(app, server))
                .ok();
        }
        Err(e) => {
            let mut g = state.gsi.lock().unwrap_or_else(|e| e.into_inner());
            g.error = Some(format!("Could not listen on 127.0.0.1:{port}: {e}"));
        }
    }
}

fn serve(app: AppHandle, server: Arc<tiny_http::Server>) {
    for mut req in server.incoming_requests() {
        let mut body = String::new();
        let ok = req.as_reader().take(256 * 1024).read_to_string(&mut body).is_ok();
        let _ = req.respond(tiny_http::Response::empty(200));
        if ok {
            handle(&app, &body);
        }
    }
}

fn handle(app: &AppHandle, body: &str) {
    let Ok(payload) = serde_json::from_str::<Payload>(body) else { return };
    let state = app.state::<AppState>();
    let settings = state.settings();
    if !gsi::token_ok(&payload, &settings.gsi_token) {
        return;
    }
    let rules = AutoRules {
        show_t: settings.auto_show_t,
        show_ct: settings.auto_show_ct,
        hide_on_live: settings.auto_hide_on_live,
    };
    let (action, status) = {
        let mut g = state.gsi.lock().unwrap_or_else(|e| e.into_inner());
        let action = g.tracker.update(&payload, rules);
        let map_name = g.tracker.map_name.clone();
        g.status.connected = true;
        g.status.map_id = match &map_name {
            Some(m) if g.status.map_name.as_ref() != Some(m) || g.status.map_id.is_none() => {
                state.db.map_id_for_internal(m).ok().flatten()
            }
            Some(_) => g.status.map_id.clone(),
            None => None,
        };
        g.status.map_name = map_name;
        g.status.map_phase = payload.map.as_ref().and_then(|m| m.phase.clone());
        g.status.round = payload.map.as_ref().and_then(|m| m.round);
        g.status.round_phase = g.tracker.round_phase.clone();
        g.status.team = g.tracker.team.clone();
        g.status.last_message_at = Some(crate::db::now());
        (action, g.status.clone())
    };
    let _ = app.emit("gsi-status", &status);

    match action {
        Action::None => {}
        Action::ShowGrid { map_name, side } => {
            let map_id = state.db.map_id_for_internal(&map_name).ok().flatten();
            let _ = app.emit("round-start", RoundStart { map_id, map_name, side });
            if let Some(w) = window::main_window(app) {
                window::show_no_activate(&w, settings.always_on_top);
            }
        }
        Action::Hide => {
            if let Some(w) = window::main_window(app) {
                window::hide(&w);
            }
        }
    }
}
