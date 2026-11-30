use std::{
    io::{self, IsTerminal},
    time::Duration,
};

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use envsync_core::Diff;
use ratatui::{
    backend::CrosstermBackend,
    layout::Constraint,
    style::{Modifier, Style},
    widgets::{Block, Row, Table, TableState},
    Terminal,
};

use crate::{printable, report::category, Result};

pub fn show(diff: &Diff) -> Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("dashboard requires an interactive terminal".into());
    }
    enable_raw_mode()?;
    let _restore = RestoreTerminal;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;
    let mut state = TableState::default().with_selected((!diff.entries.is_empty()).then_some(0));
    let rows: Vec<_> = diff
        .entries
        .iter()
        .map(|entry| {
            Row::new([
                format!("{:?}", entry.severity),
                category(entry.category).to_owned(),
                printable(&entry.key),
                printable(&entry.expected),
                printable(entry.actual.as_deref().unwrap_or("missing")),
            ])
        })
        .collect();
    loop {
        terminal.draw(|frame| {
            let title = if rows.is_empty() {
                " EnvSync · No drift · q to quit "
            } else {
                " EnvSync · Drift · ↑/↓ to scroll · q to quit "
            };
            let table = Table::new(
                rows.iter().cloned(),
                [
                    Constraint::Length(8),
                    Constraint::Length(9),
                    Constraint::Percentage(20),
                    Constraint::Percentage(35),
                    Constraint::Fill(1),
                ],
            )
            .header(Row::new([
                "Severity",
                "Category",
                "Requirement",
                "Expected",
                "Observed",
            ]))
            .row_highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .block(Block::bordered().title(title));
            frame.render_stateful_widget(table, frame.area(), &mut state);
        })?;
        if !event::poll(Duration::from_millis(250))? {
            continue;
        }
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Release {
                continue;
            }
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Down if !rows.is_empty() => {
                    state.select(Some(
                        (state.selected().unwrap_or(0) + 1).min(rows.len() - 1),
                    ));
                }
                KeyCode::Up if !rows.is_empty() => {
                    state.select(Some(state.selected().unwrap_or(0).saturating_sub(1)));
                }
                _ => {}
            }
        }
    }
}

struct RestoreTerminal;

impl Drop for RestoreTerminal {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, crossterm::cursor::Show);
    }
}
