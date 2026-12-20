use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame,
};

use crate::api::{Me, Model};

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
}

impl App {
    pub fn new(has_key: bool) -> Self {
        Self {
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
        }
    }
}

pub enum UiEvent {
    SaveKey(String),
    LoadModels,
    /// (model_id, display_name)
    SelectModel(String, String),
    TypeChar(char),
    Backspace,
    MoveUp,
    MoveDown,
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

    let hint = Paragraph::new("  Enter to save  |  Esc to quit")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(hint, chunks[3]);

    // position cursor
    frame.set_cursor_position((
        chunks[2].x + 1 + app.input.len() as u16,
        chunks[2].y + 1,
    ));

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
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(area);

    let lines = if let Some(me) = &app.me {
        let daily = me.daily_free_credit.as_ref();
        vec![
            Line::from(vec![
                Span::styled("User:          ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("{} <{}>", me.user.display_name, me.user.email),
                    Style::default().fg(Color::White),
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Total credit:  ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("${:.4}", me.credit_usd),
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    "Daily free:    ",
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled(
                    daily
                        .and_then(|d| d.remaining_usd)
                        .map(|v| format!("${:.4} remaining", v))
                        .unwrap_or_else(|| "—".into()),
                    Style::default().fg(Color::Cyan),
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Key name:      ", Style::default().fg(Color::DarkGray)),
                Span::styled(&me.key.name, Style::default().fg(Color::White)),
            ]),
            Line::from(vec![
                Span::styled("Key preview:   ", Style::default().fg(Color::DarkGray)),
                Span::styled(&me.key.key_preview, Style::default().fg(Color::Yellow)),
            ]),
            Line::from(vec![
                Span::styled("Pool:          ", Style::default().fg(Color::DarkGray)),
                Span::styled(&me.key.pool, Style::default().fg(Color::White)),
            ]),
            Line::from(vec![
                Span::styled("Active:        ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    if me.key.active { "yes" } else { "no" },
                    Style::default().fg(if me.key.active {
                        Color::Green
                    } else {
                        Color::Red
                    }),
                ),
            ]),
            Line::from(vec![
                Span::styled("Used / Limit:  ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!(
                        "${:.4} / {} ({})",
                        me.key.limit_used_usd.unwrap_or(0.0),
                        me.key
                            .limit_usd
                            .map(|v| format!("${:.2}", v))
                            .unwrap_or_else(|| "∞".into()),
                        me.key.limit_period.as_deref().unwrap_or("—"),
                    ),
                    Style::default().fg(Color::White),
                ),
            ]),
        ]
    } else if let Some(err) = &app.error {
        vec![Line::from(Span::styled(
            err.as_str(),
            Style::default().fg(Color::Red),
        ))]
    } else {
        vec![Line::from("Loading…")]
    };

    let block = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Credit Info")
            .border_style(Style::default().fg(Color::Cyan)),
    );
    frame.render_widget(block, chunks[0]);

    let hint = Paragraph::new("  Enter to view models  |  q to quit")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(hint, chunks[1]);
}

fn draw_models(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(area);

    let items: Vec<ListItem> = app
        .models
        .iter()
        .map(|m| {
            let label = if m.display_name.is_empty() {
                m.id.clone()
            } else {
                format!("{} ({})", m.display_name, m.id)
            };
            ListItem::new(label)
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Models — ↑/↓ j/k to move, Enter to select")
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");

    let mut state = app.list_state.clone();
    frame.render_stateful_widget(list, chunks[0], &mut state);

    let hint = Paragraph::new("  Enter to select  |  q to quit")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(hint, chunks[1]);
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
    if let Ok(Event::Key(key)) = event::read() {
        if key.kind != KeyEventKind::Press {
            return UiEvent::None;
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
                KeyCode::Char('q') | KeyCode::Esc => UiEvent::Quit,
                _ => UiEvent::None,
            },
            AppScreen::Models => match key.code {
                KeyCode::Char('j') | KeyCode::Down => UiEvent::MoveDown,
                KeyCode::Char('k') | KeyCode::Up => UiEvent::MoveUp,
                KeyCode::Enter => {
                    if let Some(i) = app.list_state.selected() {
                        if let Some(m) = app.models.get(i) {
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
            },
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
