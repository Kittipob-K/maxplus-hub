mod api;
mod config;
mod opencode;
mod ui;

use anyhow::Result;
use tokio::runtime::Runtime;
use ui::{App, AppScreen, UiEvent};

/// Result of a background API task, delivered over a channel.
enum TaskResult {
    Me(Result<api::Me, api::ApiError>),
    Models(Result<api::ModelsResponse, api::ApiError>),
}

/// Spawn `fetch_me` on the runtime; the result arrives later via `tx`.
/// `pending_key` is Some when the fetch validates a newly entered key.
fn spawn_fetch_me(rt: &Runtime, tx: &std::sync::mpsc::Sender<TaskResult>, key: String) {
    let tx = tx.clone();
    rt.spawn(async move {
        let res = api::fetch_me(&key).await;
        let _ = tx.send(TaskResult::Me(res));
    });
}

fn spawn_fetch_models(rt: &Runtime, tx: &std::sync::mpsc::Sender<TaskResult>, key: String) {
    let tx = tx.clone();
    rt.spawn(async move {
        let res = api::fetch_models(&key).await;
        let _ = tx.send(TaskResult::Models(res));
    });
}

fn main() -> Result<()> {
    let rt = Runtime::new()?;
    let (tx, rx) = std::sync::mpsc::channel::<TaskResult>();

    let mut cfg = config::load();
    let has_key = cfg.api_key.is_some();

    let mut terminal = ratatui::init();
    let mut app = App::new(has_key, &cfg.recent_models);

    // Key present but credit not loaded yet — fetch in the background so the
    // spinner animates instead of freezing the terminal.
    let mut pending_key: Option<String> = None;
    if let Some(key) = cfg.api_key.clone() {
        app.loading = true;
        spawn_fetch_me(&rt, &tx, key);
    }

    loop {
        terminal.draw(|f| ui::draw(f, &app))?;

        // Apply any finished background task before handling new input.
        while let Ok(result) = rx.try_recv() {
            match result {
                TaskResult::Me(res) => {
                    app.loading = false;
                    match res {
                        Ok(me) => {
                            if let Some(key) = pending_key.take() {
                                cfg.api_key = Some(key);
                                config::save(&cfg)?;
                                app.screen = AppScreen::Credit;
                            }
                            app.me = Some(me);
                            app.error = None;
                        }
                        Err(e) => {
                            pending_key.take();
                            app.error = Some(e.to_string());
                        }
                    }
                }
                TaskResult::Models(res) => {
                    app.loading = false;
                    match res {
                        Ok(resp) => {
                            app.set_models(resp.data, &cfg.recent_models);
                            app.screen = AppScreen::Models;
                        }
                        Err(e) => {
                            app.error = Some(e.to_string());
                        }
                    }
                }
            }
        }

        match ui::handle_input(&app) {
            UiEvent::TypeChar(c) => {
                app.input.push(c);
                app.error = None;
            }
            UiEvent::Backspace => {
                app.input.pop();
            }
            UiEvent::SaveKey(key) => {
                app.error = None;
                app.loading = true;
                pending_key = Some(key.clone());
                spawn_fetch_me(&rt, &tx, key);
            }
            UiEvent::LoadModels => {
                if let Some(key) = cfg.api_key.clone() {
                    app.loading = true;
                    spawn_fetch_models(&rt, &tx, key);
                }
            }
            UiEvent::FilterType(c) => {
                app.filter_input.push(c);
                app.apply_filter();
            }
            UiEvent::BackspaceFilter => {
                app.filter_input.pop();
                app.apply_filter();
            }
            UiEvent::ClearFilter => {
                app.filter_input.clear();
                app.filter_focused = false;
                app.apply_filter();
            }
            UiEvent::ToggleFilterFocus => {
                app.filter_focused = !app.filter_focused;
            }
            UiEvent::MoveUp => {
                let len = app.filtered_len();
                if len > 0 {
                    let i = app.list_state.selected().unwrap_or(0);
                    app.list_state.select(Some(i.saturating_sub(1)));
                }
            }
            UiEvent::MoveDown => {
                let len = app.filtered_len();
                if len > 0 {
                    let i = app.list_state.selected().unwrap_or(0);
                    app.list_state.select(Some((i + 1).min(len - 1)));
                }
            }
            UiEvent::SelectModel(id, display) => {
                cfg.selected_model = Some(id.clone());
                cfg.push_recent(&id);
                config::save(&cfg)?;
                app.selected_model = Some(id);
                app.selected_model_name = Some(display);
                app.error = None;
                app.screen = AppScreen::Confirm;
            }
            UiEvent::ResetKey => {
                cfg.api_key = None;
                cfg.selected_model = None;
                cfg.recent_models.clear();
                config::save(&cfg)?;
                opencode::clear_apikey_file();
                app.reset_to_setup();
            }
            UiEvent::RefreshCredit => {
                // No spinner on F5: loading stays false and old data stays visible.
                if let Some(key) = cfg.api_key.clone() {
                    spawn_fetch_me(&rt, &tx, key);
                }
            }
            UiEvent::LaunchCli => {
                perform_launch(&mut app, &cfg, opencode::LaunchTarget::Cli);
            }
            UiEvent::LaunchDesktop => {
                perform_launch(&mut app, &cfg, opencode::LaunchTarget::Desktop);
            }
            UiEvent::Tick => {
                app.spinner_frame = app.spinner_frame.wrapping_add(1);
            }
            UiEvent::Quit => break,
            UiEvent::None => {}
        }
    }

    ratatui::restore();
    Ok(())
}

/// Write the OpenCode project config and spawn the requested target.
/// On success: restores the terminal and exits the process.
/// On error: sets app.error so the Confirm screen shows it; returns without exiting.
fn perform_launch(app: &mut App, cfg: &config::Config, target: opencode::LaunchTarget) {
    let id = match cfg.selected_model.clone() {
        Some(v) => v,
        None => {
            app.error = Some("No model selected".into());
            return;
        }
    };
    let key = match cfg.api_key.clone() {
        Some(v) => v,
        None => {
            app.error = Some("No API key configured".into());
            return;
        }
    };

    let display = app.selected_model_name.clone().unwrap_or_default();

    let cwd = match std::env::current_dir() {
        Ok(d) => d,
        Err(e) => {
            app.error = Some(format!("Cannot determine working directory: {e}"));
            return;
        }
    };

    if let Err(e) = opencode::write_project_config(&cwd, &id, &display) {
        app.error = Some(format!("Config write failed: {e}"));
        return;
    }

    ratatui::restore();

    if let Err(e) = opencode::launch(&target, &cwd, &key) {
        eprintln!("Launch error: {e}");
        std::process::exit(1);
    }

    std::process::exit(0);
}
