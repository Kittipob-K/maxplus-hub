use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame,
};
use std::time::Duration;

use crate::api::{Me, Model};

const SPINNER_FRAMES: &[&str] = &["⣾", "⣽", "⣻", "⢿", "⡿", "⣟", "⣯", "⣷"];

pub enum AppScreen {
    SetupKey,
    Credit,
    Models,
    Confirm,
}

pub struct App {
    pub screen: AppScreen,
    pub input: String,
    pub me: Option<Me>,
    pub models: Vec<Model>,
    pub list_state: ListState,
    pub selected_model: Option<String>,
    pub selected_model_name: Option<String>,
    pub error: Option<String>,
    /// Live filter text on the Models screen.
    pub filter_input: String,
    /// True while the filter input is focused.
    pub filter_focused: bool,
    /// Model ids from config, most recently used first.
    pub recent_models: Vec<String>,
    /// Indices into `models` shown by the current filter (and recent entries).
    pub visible: Vec<usize>,
    /// True while an API request is in flight.
    pub loading: bool,
    /// Current spinner frame index.
    pub spinner_frame: usize,
}

impl App {
    pub fn new(has_key: bool, recent_models: &[String]) -> Self {
        let mut app = Self {
            screen: if has_key {
                AppScreen::Credit
            } else {
                AppScreen::SetupKey
            },
            input: String::new(),
            me: None,
            models: Vec::new(),
            list_state: ListState::default(),
            selected_model: None,
            selected_model_name: None,
            error: None,
            filter_input: String::new(),
            filter_focused: false,
            recent_models: recent_models.to_vec(),
            visible: Vec::new(),
            loading: false,
            spinner_frame: 0,
        };
        app.rebuild_visible();
        app
    }

    pub fn set_models(&mut self, models: Vec<Model>, recent: &[String]) {
        self.models = models;
        self.recent_models = recent.to_vec();
        self.filter_input.clear();
        self.filter_focused = false;
        self.rebuild_visible();
        if !self.visible.is_empty() {
            self.list_state.select(Some(0));
        }
    }

    /// Recompute `visible` from `filter_input` and `recent_models`.
    pub fn rebuild_visible(&mut self) {
        let needle = self.filter_input.to_lowercase();
        self.visible = self
            .models
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                needle.is_empty()
                    || m.id.to_lowercase().contains(&needle)
                    || m.display_name.to_lowercase().contains(&needle)
            })
            .map(|(i, _)| i)
            .collect();
    }

    pub fn apply_filter(&mut self) {
        self.rebuild_visible();
        if self.visible.is_empty() {
            self.list_state.select(None);
        } else {
            self.list_state.select(Some(0));
        }
    }

    pub fn filtered_len(&self) -> usize {
        self.visible.len()
    }

    fn visible_recent_models(&self) -> Vec<&Model> {
        let needle = self.filter_input.to_lowercase();
        self.recent_models
            .iter()
            .filter_map(|id| self.models.iter().find(|m| &m.id == id))
            .filter(|m| {
                needle.is_empty()
                    || m.id.to_lowercase().contains(&needle)
                    || m.display_name.to_lowercase().contains(&needle)
            })
            .collect()
    }

    /// Flat ordered list of models as they appear in the list widget.
    /// Recent models first (marked), then remaining matches.
    pub fn model_rows(&self) -> Vec<(&Model, bool)> {
        let recents = self.visible_recent_models();
        let recent_ids: std::collections::HashSet<&str> =
            recents.iter().map(|m| m.id.as_str()).collect();
        let mut rows: Vec<(&Model, bool)> =
            recents.into_iter().map(|m| (m, true)).collect();
        for &idx in &self.visible {
            let m = &self.models[idx];
            if !recent_ids.contains(m.id.as_str()) {
                rows.push((m, false));
            }
        }
        rows
    }

    pub fn reset_to_setup(&mut self) {
        self.screen = AppScreen::SetupKey;
        self.input.clear();
        self.me = None;
        self.error = None;
        self.selected_model = None;
        self.selected_model_name = None;
        self.models.clear();
        self.filter_input.clear();
        self.filter_focused = false;
        self.rebuild_visible();
    }
}

pub enum UiEvent {
    SaveKey(String),
    LoadModels,
    Tick,
    /// (model_id, display_name)
    SelectModel(String, String),
    TypeChar(char),
    Backspace,
    MoveUp,
    MoveDown,
    FilterType(char),
    BackspaceFilter,
    ClearFilter,
    ToggleFilterFocus,
    ResetKey,
    RefreshCredit,
    LaunchCli,
    LaunchDesktop,
    Quit,
    None,
}

pub fn draw(frame: &mut Frame, app: &App) {
    match &app.screen {
        AppScreen::SetupKey => draw_setup(frame, app),
        AppScreen::Credit => draw_credit(frame, app),
        AppScreen::Models => draw_models(frame, app),
        AppScreen::Confirm => draw_confirm(frame, app),
    }
}

fn draw_setup(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);

    let title = Paragraph::new("MaxPlus Hub")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::NONE));
    frame.render_widget(title, chunks[0]);

    let prompt = Paragraph::new("Enter your MaxPlus API key (ccsk-…)")
        .style(Style::default().fg(Color::Gray));
    frame.render_widget(prompt, chunks[1]);

    let input_block = Paragraph::new(app.input.as_str())
        .style(Style::default().fg(Color::White))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("API Key")
                .border_style(Style::default().fg(Color::Yellow)),
        );
    frame.render_widget(input_block, chunks[2]);

    let hint_text = if app.loading {
        format!(" {} Validating key…", SPINNER_FRAMES[app.spinner_frame % SPINNER_FRAMES.len()])
    } else {
        "  Enter to save  |  Esc to quit".to_string()
    };
    let hint = Paragraph::new(hint_text)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(hint, chunks[3]);

    // Clamp cursor so it stays within the input box even on narrow terminals.
    let max_cursor_x = chunks[2].x + chunks[2].width.saturating_sub(2);
    let cursor_x = (chunks[2].x + 1 + app.input.len() as u16).min(max_cursor_x);
    frame.set_cursor_position((cursor_x, chunks[2].y + 1));

    if let Some(err) = &app.error {
        let err_widget = Paragraph::new(err.as_str()).style(Style::default().fg(Color::Red));
        let err_area = ratatui::layout::Rect {
            x: chunks[2].x,
            y: chunks[2].y + 3,
            width: chunks[2].width,
            height: 1,
        };
        frame.render_widget(err_widget, err_area);
    }
}

fn draw_credit(frame: &mut Frame, app: &App) {
    let area = frame.area();

    // Outer: hint bar at bottom, rest for content.
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(area);

    let hint_text = if app.loading {
        format!(" {} Loading models…", SPINNER_FRAMES[app.spinner_frame % SPINNER_FRAMES.len()])
    } else {
        "  Enter: view models  |  F5: refresh  |  r: change key  |  q: quit".to_string()
    };
    let hint = Paragraph::new(hint_text)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(hint, outer[1]);

    // Error / Loading states fill the whole content area.
    if app.me.is_none() {
        let msg = app
            .error
            .as_deref()
            .map(|e| Line::from(Span::styled(e, Style::default().fg(Color::Red))))
            .unwrap_or_else(|| Line::from("Loading…"));
        let block = Paragraph::new(vec![msg]).block(
            Block::default()
                .borders(Borders::ALL)
                .title("Credit Info")
                .border_style(Style::default().fg(Color::Cyan)),
        );
        frame.render_widget(block, outer[0]);
        return;
    }

    let me = app.me.as_ref().unwrap();
    let daily = me.daily_free_credit.as_ref();

    // Format the reset time: trim seconds and timezone suffix for brevity.
    // e.g. "2024-01-15T08:00:00Z" → "2024-01-15 08:00 UTC"
    let reset_display = daily
        .and_then(|d| d.reset_at.as_deref())
        .map(|s| {
            // Replace 'T' separator and strip trailing seconds/Z for compactness.
            let s = s.replace('T', " ");
            // Strip trailing ":00Z", ":00+00:00", ".000Z" etc.
            let s = if let Some(pos) = s.rfind(':') {
                // Keep only up to minutes: "2024-01-15 08:00"
                s[..pos].to_string()
            } else {
                s
            };
            format!("{} UTC", s)
        });

    // ── Account lines (shared for both layouts) ──────────────────────────────
    let mut account_lines = vec![
        Line::from(vec![
            Span::styled("Name    ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", me.user.display_name),
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Email   ", Style::default().fg(Color::DarkGray)),
            Span::styled(&me.user.email, Style::default().fg(Color::White)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Credit  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("${:.4}", me.credit_usd),
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Free    ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                daily
                    .and_then(|d| d.remaining_usd)
                    .map(|v| format!("${:.4} remaining", v))
                    .unwrap_or_else(|| "—".into()),
                Style::default().fg(Color::Cyan),
            ),
        ]),
    ];
    if let Some(reset) = &reset_display {
        account_lines.push(Line::from(vec![
            Span::styled("Reset   ", Style::default().fg(Color::DarkGray)),
            Span::styled(reset.as_str(), Style::default().fg(Color::DarkGray)),
        ]));
    }

    // ── Key info lines ────────────────────────────────────────────────────────
    let active_color = if me.key.active { Color::Green } else { Color::Red };
    let key_lines = vec![
        Line::from(vec![
            Span::styled("Name    ", Style::default().fg(Color::DarkGray)),
            Span::styled(&me.key.name, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("Preview ", Style::default().fg(Color::DarkGray)),
            Span::styled(&me.key.key_preview, Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::styled("Pool    ", Style::default().fg(Color::DarkGray)),
            Span::styled(&me.key.pool, Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("Period  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                me.key.limit_period.as_deref().unwrap_or("—"),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(vec![
            Span::styled("Active  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                if me.key.active { "yes" } else { "no" },
                Style::default().fg(active_color),
            ),
        ]),
        Line::from(vec![
            Span::styled("Used    ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!(
                    "${:.4} / {}",
                    me.key.limit_used_usd.unwrap_or(0.0),
                    me.key
                        .limit_usd
                        .map(|v| format!("${:.2}", v))
                        .unwrap_or_else(|| "∞".into()),
                ),
                Style::default().fg(Color::White),
            ),
        ]),
    ];

    // Responsive: use side-by-side columns when wide enough, stack vertically when narrow.
    if outer[0].width >= 80 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .spacing(1)
            .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
            .split(outer[0]);

        let account_block = Paragraph::new(account_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Account ")
                .border_style(Style::default().fg(Color::Cyan)),
        );
        frame.render_widget(account_block, cols[0]);

        let key_block = Paragraph::new(key_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" API Key ")
                .border_style(Style::default().fg(Color::Yellow)),
        );
        frame.render_widget(key_block, cols[1]);
    } else {
        // Narrow terminal: stack Account on top, Key info below.
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .spacing(1)
            .constraints([Constraint::Length(10), Constraint::Min(0)])
            .split(outer[0]);

        let account_block = Paragraph::new(account_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Account ")
                .border_style(Style::default().fg(Color::Cyan)),
        );
        frame.render_widget(account_block, rows[0]);

        let key_block = Paragraph::new(key_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" API Key ")
                .border_style(Style::default().fg(Color::Yellow)),
        );
        frame.render_widget(key_block, rows[1]);
    }
}

fn draw_models(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3), // filter bar
            Constraint::Min(0),    // model list
            Constraint::Length(1), // hint
        ])
        .split(area);

    // Filter bar
    let filter_border_color = if app.filter_focused {
        Color::Yellow
    } else {
        Color::DarkGray
    };
    let filter_text = if app.filter_input.is_empty() && !app.filter_focused {
        Span::styled("/ to search", Style::default().fg(Color::DarkGray))
    } else {
        Span::styled(app.filter_input.as_str(), Style::default().fg(Color::White))
    };
    let filter_bar = Paragraph::new(filter_text).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Filter")
            .border_style(Style::default().fg(filter_border_color)),
    );
    frame.render_widget(filter_bar, chunks[0]);
    if app.filter_focused {
        frame.set_cursor_position((
            chunks[0].x + 1 + app.filter_input.len() as u16,
            chunks[0].y + 1,
        ));
    }

    // Build list items using model_rows() — 1 ListItem per model, index matches directly.
    let rows = app.model_rows();
    let items: Vec<ListItem> = rows
        .iter()
        .map(|(m, is_recent)| {
            let label = if m.display_name.is_empty() || m.display_name == m.id {
                if *is_recent {
                    format!("★ {}", m.id)
                } else {
                    format!("  {}", m.id)
                }
            } else if *is_recent {
                format!("★ {} ({})", m.display_name, m.id)
            } else {
                format!("  {} ({})", m.display_name, m.id)
            };
            if *is_recent {
                ListItem::new(Span::styled(label, Style::default().fg(Color::Cyan)))
            } else {
                ListItem::new(label)
            }
        })
        .collect();

    let list_title = if app.filter_input.is_empty() {
        "Models — ↑/↓ j/k to move, Enter to select".to_string()
    } else {
        format!("Models [{}] — {} match(es)", app.filter_input, rows.len())
    };

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(list_title)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");

    let mut state = app.list_state.clone();
    frame.render_stateful_widget(list, chunks[1], &mut state);

    let hint_text = if app.filter_focused {
        "  Esc: close filter  |  ↑/↓: move  |  Enter: select  |  q: quit"
    } else {
        "  /: filter  |  Enter: select  |  q: quit"
    };
    let hint = Paragraph::new(hint_text).style(Style::default().fg(Color::DarkGray));
    frame.render_widget(hint, chunks[2]);
}

fn draw_confirm(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(area);

    let model_id = app.selected_model.as_deref().unwrap_or("—");
    let model_display = app.selected_model_name.as_deref().unwrap_or("");

    let name_line = if model_display.is_empty() || model_display == model_id {
        Line::from(vec![
            Span::styled("   ", Style::default()),
            Span::styled(model_id, Style::default().fg(Color::Cyan)),
        ])
    } else {
        Line::from(vec![
            Span::styled("   ", Style::default()),
            Span::styled(
                format!("{} ({})", model_display, model_id),
                Style::default().fg(Color::Cyan),
            ),
        ])
    };

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "✓  Model selected",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        name_line,
        Line::from(""),
        Line::from(Span::styled(
            "   How do you want to open OpenCode?",
            Style::default().fg(Color::Gray),
        )),
    ];

    let hint_text = "  c: CLI (opencode TUI)  |  d: Desktop app  |  q: quit without launching";
    let error_lines: Vec<Line> = if let Some(err) = &app.error {
        vec![Line::from(Span::styled(
            err.as_str(),
            Style::default().fg(Color::Red),
        ))]
    } else {
        vec![]
    };

    let all_lines: Vec<Line> = lines.into_iter().chain(error_lines).collect();

    let block = Paragraph::new(all_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Launch")
            .border_style(Style::default().fg(Color::Green)),
    );
    frame.render_widget(block, chunks[0]);

    let hint = Paragraph::new(hint_text).style(Style::default().fg(Color::DarkGray));
    frame.render_widget(hint, chunks[1]);
}

pub fn handle_input(app: &App) -> UiEvent {
    // If loading, we still need to poll so the spinner can tick.
    let timeout = Duration::from_millis(100);
    if !event::poll(timeout).unwrap_or(false) {
        return if app.loading { UiEvent::Tick } else { UiEvent::None };
    }
    if let Ok(Event::Key(key)) = event::read() {
        if key.kind != KeyEventKind::Press {
            return if app.loading { UiEvent::Tick } else { UiEvent::None };
        }
        return match &app.screen {
            AppScreen::SetupKey => match key.code {
                KeyCode::Char(c) => UiEvent::TypeChar(c),
                KeyCode::Backspace => UiEvent::Backspace,
                KeyCode::Enter => {
                    if app.input.trim().is_empty() {
                        UiEvent::None
                    } else {
                        UiEvent::SaveKey(app.input.trim().to_string())
                    }
                }
                KeyCode::Esc => UiEvent::Quit,
                _ => UiEvent::None,
            },
            AppScreen::Credit => match key.code {
                KeyCode::Enter => UiEvent::LoadModels,
                KeyCode::Char('r') => UiEvent::ResetKey,
                KeyCode::F(5) => UiEvent::RefreshCredit,
                KeyCode::Char('q') | KeyCode::Esc => UiEvent::Quit,
                _ => UiEvent::None,
            },
            AppScreen::Models => {
                if app.filter_focused {
                    match key.code {
                        KeyCode::Up => UiEvent::MoveUp,
                        KeyCode::Down => UiEvent::MoveDown,
                        KeyCode::Enter => {
                            if let Some(i) = app.list_state.selected() {
                                if let Some((m, _)) = app.model_rows().into_iter().nth(i) {
                                    return UiEvent::SelectModel(
                                        m.id.clone(),
                                        m.display_name.clone(),
                                    );
                                }
                            }
                            UiEvent::None
                        }
                        KeyCode::Backspace => UiEvent::BackspaceFilter,
                        KeyCode::Esc => UiEvent::ClearFilter,
                        KeyCode::Char(c) => UiEvent::FilterType(c),
                        _ => UiEvent::None,
                    }
                } else {
                    match key.code {
                        KeyCode::Char('/') => UiEvent::ToggleFilterFocus,
                        KeyCode::Char('j') | KeyCode::Down => UiEvent::MoveDown,
                        KeyCode::Char('k') | KeyCode::Up => UiEvent::MoveUp,
                        KeyCode::Enter => {
                            if let Some(i) = app.list_state.selected() {
                                if let Some((m, _)) = app.model_rows().into_iter().nth(i) {
                                    return UiEvent::SelectModel(
                                        m.id.clone(),
                                        m.display_name.clone(),
                                    );
                                }
                            }
                            UiEvent::None
                        }
                        KeyCode::Char('q') | KeyCode::Esc => UiEvent::Quit,
                        _ => UiEvent::None,
                    }
                }
            }
            AppScreen::Confirm => match key.code {
                KeyCode::Char('c') => UiEvent::LaunchCli,
                KeyCode::Char('d') => UiEvent::LaunchDesktop,
                KeyCode::Char('q') | KeyCode::Esc => UiEvent::Quit,
                _ => UiEvent::None,
            },
        };
    }
    UiEvent::None
}
