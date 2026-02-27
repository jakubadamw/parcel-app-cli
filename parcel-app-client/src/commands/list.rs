use std::io::{self, stdout};

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Constraint;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Cell, Row, Table};

use crate::carriers::Carrier;
use crate::display;

/// Guard that restores the terminal on drop, even if the function returns early or panics.
struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = crossterm::execute!(io::stdout(), LeaveAlternateScreen);
    }
}

pub async fn run(
    client: &parcel_app_api_client::Client,
    filter: &str,
    output_format: &crate::OutputFormat,
) -> Result<()> {
    let response = match client.get_deliveries().filter_mode(filter).send().await {
        Ok(response) => response.into_inner(),
        Err(error) => anyhow::bail!("{}", parcel_app_api_client::friendly_error_message(&error)),
    };

    if !response.success {
        let message = response
            .error_message
            .unwrap_or_else(|| "Unknown error".to_string());
        anyhow::bail!("{message}");
    }

    let deliveries = response.deliveries;

    if *output_format == crate::OutputFormat::Json {
        println!("{}", serde_json::to_string_pretty(&deliveries)?);
        return Ok(());
    }

    if deliveries.is_empty() {
        println!("No deliveries found.");
        return Ok(());
    }

    // Set up the terminal.
    enable_raw_mode()?;
    let _guard = TerminalGuard;
    crossterm::execute!(stdout(), EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout());
    let mut terminal = Terminal::new(backend)?;

    let header = Row::new(vec![
        Cell::from("Status"),
        Cell::from("Description"),
        Cell::from("Tracking Number"),
        Cell::from("Carrier"),
        Cell::from("Expected"),
        Cell::from("Last Event"),
    ])
    .style(
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    );

    let rows: Vec<Row> = deliveries
        .iter()
        .map(|delivery| {
            use std::str::FromStr as _;

            let status_label = display::status_label(&delivery.status_code);
            let status_color = display::status_color(&delivery.status_code);
            let expected_date = delivery.date_expected.as_deref().unwrap_or("-");
            let last_event = delivery
                .events
                .last()
                .map(|event| event.event.as_str())
                .unwrap_or("-");

            let carrier = Carrier::from_str(delivery.carrier_code.as_str())
                .expect("assume the API returns valid carrier codes")
                .human_readable();

            Row::new(vec![
                Cell::from(status_label).style(Style::default().fg(status_color)),
                Cell::from(delivery.description.as_str()),
                Cell::from(delivery.tracking_number.as_str()),
                Cell::from(carrier),
                Cell::from(expected_date),
                Cell::from(last_event),
            ])
        })
        .collect();

    let widths = [
        Constraint::Length(16),
        Constraint::Min(30),
        Constraint::Length(24),
        Constraint::Min(20),
        Constraint::Length(14),
        Constraint::Min(30),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Deliveries (press q to quit) "),
        )
        .row_highlight_style(Style::default().add_modifier(Modifier::REVERSED));

    // Draw the table once.
    terminal.draw(|frame| {
        frame.render_widget(table, frame.area());
    })?;

    // Wait for quit keypress.
    loop {
        if let Event::Key(key_event) = event::read()?
            && matches!(key_event.code, KeyCode::Char('q') | KeyCode::Esc)
        {
            break;
        }
    }

    Ok(())
}
