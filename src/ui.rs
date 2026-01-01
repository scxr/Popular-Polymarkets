use crate::state::SharedState;
use crate::types::MarketData;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style, Stylize},
    symbols::Marker,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, Paragraph},
};
use std::io;
use std::time::Duration;

const COLORS: [Color; 5] = [
    Color::Rgb(0, 255, 255),  
    Color::Rgb(255, 200, 0),   
    Color::Rgb(255, 100, 255), 
    Color::Rgb(100, 255, 100), 
    Color::Rgb(255, 100, 100), 
];

const WINDOW_SIZE: f64 = 120.0;
const TOP_MARKETS_COUNT: usize = 5;

pub fn run(state: SharedState) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        let frame_data = prepare_frame_data(&state);

        terminal.draw(|frame| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Length(7),
                    Constraint::Min(10),
                ])
                .split(frame.area());

            frame.render_widget(render_header(&frame_data), chunks[0]);
            frame.render_widget(render_legend(&frame_data.markets), chunks[1]);
            frame.render_widget(render_chart(&frame_data), chunks[2]);
        })?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    break;
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}

struct FrameData {
    markets: Vec<MarketData>,
    tick: f64,
    y_min: f64,
    y_max: f64,
    total_volume: f64,
    trade_count: u64,
}

fn prepare_frame_data(state: &SharedState) -> FrameData {
    let mut state = state.lock().unwrap();
    state.increment_tick();
    state.extend_all_markets_to_current_tick();

    let markets = state.top_markets(TOP_MARKETS_COUNT);
    let (y_min, y_max) = calculate_y_bounds(&markets);

    FrameData {
        markets,
        tick: state.tick,
        y_min,
        y_max,
        total_volume: state.total_volume,
        trade_count: state.trade_count,
    }
}

fn calculate_y_bounds(markets: &[MarketData]) -> (f64, f64) {
    let max_volume = markets
        .iter()
        .map(|m| m.volume)
        .fold(0.0_f64, |a, b| a.max(b));

    match max_volume {
        v if v <= 1_000.0 => (0.0, 1_000.0),
        v if v <= 2_000.0 => (0.0, 2_000.0),
        v if v <= 5_000.0 => (0.0, 5_000.0),
        v if v <= 10_000.0 => (0.0, 10_000.0),
        v if v <= 20_000.0 => (1.0, 20_000.0),
        v if v <= 40_000.0 => (5_000.0, 40_000.0),
        v if v <= 80_000.0 => (10_000.0, 80_000.0),
        v if v <= 100_000.0 => (15_000.0, 100_000.0),
        v => (v * 0.1, v * 1.1),
    }
}

fn render_header(data: &FrameData) -> Paragraph<'static> {
    Paragraph::new(Line::from(vec![
        Span::raw("  Total Volume: ").fg(Color::DarkGray),
        Span::raw(format_volume(data.total_volume))
            .fg(Color::White)
            .bold(),
        Span::raw("  │  Trades: ").fg(Color::DarkGray),
        Span::raw(format!("{}", data.trade_count))
            .fg(Color::White)
            .bold(),
        Span::raw("  │  Markets: ").fg(Color::DarkGray),
        Span::raw(format!("{}", data.markets.len()))
            .fg(Color::White)
            .bold(),
    ]))
    .block(
        Block::default()
            .title(" 📈 Polymarket Live ")
            .title_style(Style::default().fg(Color::Cyan).bold())
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    )
}

fn render_legend(markets: &[MarketData]) -> Paragraph<'static> {
    let lines: Vec<Line> = markets
        .iter()
        .enumerate()
        .map(|(i, m)| {
            Line::from(vec![
                Span::raw(" █ ").fg(COLORS[i]),
                Span::raw(format!("#{} ", i + 1)).fg(Color::DarkGray),
                Span::raw(truncate_name(&m.name, 50)).fg(Color::White),
                Span::raw("  ").fg(Color::DarkGray),
                Span::raw(format_volume(m.volume)).fg(COLORS[i]).bold(),
            ])
        })
        .collect();

    Paragraph::new(lines).block(
        Block::default()
            .title(" Top Markets ")
            .title_style(Style::default().fg(Color::Yellow))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    )
}

fn render_chart(data: &FrameData) -> Chart<'_> {
    let datasets: Vec<Dataset> = data
        .markets
        .iter()
        .enumerate()
        .map(|(i, m)| {
            Dataset::default()
                .marker(Marker::Dot)
                .graph_type(GraphType::Line)
                .style(Style::default().fg(COLORS[i]))
                .data(&m.history)
        })
        .collect();

    let x_min = (data.tick - WINDOW_SIZE).max(0.0);
    let x_max = data.tick.max(WINDOW_SIZE);

    Chart::new(datasets)
        .block(
            Block::default()
                .title(" Volume Over Time ")
                .title_style(Style::default().fg(Color::Green))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray)),
        )
        .x_axis(
            Axis::default()
                .style(Style::default().fg(Color::DarkGray))
                .bounds([x_min, x_max]),
        )
        .y_axis(
            Axis::default()
                .style(Style::default().fg(Color::DarkGray))
                .bounds([data.y_min, data.y_max])
                .labels(vec![
                    Span::raw(format_volume(data.y_min)).fg(Color::DarkGray),
                    Span::raw(format_volume(data.y_max / 2.0)).fg(Color::DarkGray),
                    Span::raw(format_volume(data.y_max)).fg(Color::DarkGray),
                ]),
        )
}

fn format_volume(v: f64) -> String {
    if v >= 1_000_000.0 {
        format!("${:.2}M", v / 1_000_000.0)
    } else if v >= 1_000.0 {
        format!("${:.1}K", v / 1_000.0)
    } else {
        format!("${:.0}", v)
    }
}

fn truncate_name(name: &str, max_len: usize) -> String {
    if name.len() <= max_len {
        name.to_string()
    } else {
        format!("{}…", &name[..max_len - 1])
    }
}