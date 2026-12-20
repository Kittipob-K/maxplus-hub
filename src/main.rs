mod api;
mod config;
mod ui;

use anyhow::Result;
use tokio::runtime::Runtime;
use ui::{App, AppScreen, UiEvent};

fn main() -> Result<()> {
    let rt = Runtime::new()?;

    let mut cfg = config::load();
    let has_key = cfg.api_key.is_some();

    let mut terminal = ratatui::init();
    let mut app = App::new(has_key);

    // If we already have a key, fetch credit immediately
    if let Some(key) = &cfg.api_key {
        match rt.block_on(api::fetch_me(key)) {
            Ok(me) => app.me = Some(me),
            Err(e) => app.error = Some(format!("Error: {e}")),
        }
    }

    loop {
        terminal.draw(|f| ui::draw(f, &app))?;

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
                match rt.block_on(api::fetch_me(&key)) {
                    Ok(me) => {
                        cfg.api_key = Some(key.clone());
                        config::save(&cfg)?;
                        app.me = Some(me);
                        app.screen = AppScreen::Credit;
                    }
                    Err(e) => {
                        app.error = Some(format!("Invalid key: {e}"));
                    }
                }
            }
            UiEvent::LoadModels => {
                if let Some(key) = &cfg.api_key {
                    match rt.block_on(api::fetch_models(key)) {
                        Ok(resp) => {
                            app.models = resp.data;
                            if !app.models.is_empty() {
                                app.list_state.select(Some(0));
                            }
                            app.screen = AppScreen::Models;
                        }
                        Err(e) => {
                            app.error = Some(format!("Error: {e}"));
                        }
                    }
                }
            }
            UiEvent::MoveUp => {
                let len = app.models.len();
                if len > 0 {
                    let i = app.list_state.selected().unwrap_or(0);
                    app.list_state.select(Some(i.saturating_sub(1)));
                }
            }
            UiEvent::MoveDown => {
                let len = app.models.len();
                if len > 0 {
                    let i = app.list_state.selected().unwrap_or(0);
                    app.list_state.select(Some((i + 1).min(len - 1)));
                }
            }
            UiEvent::SelectModel(id) => {
                app.selected_model = Some(id);
                app.screen = AppScreen::Confirm;
            }
            UiEvent::Quit => break,
            UiEvent::None => {}
        }
    }

    ratatui::restore();
    Ok(())
}
