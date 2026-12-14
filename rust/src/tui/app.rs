use std::cmp::min;

use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Rect},
    symbols::Marker,
    widgets::canvas::Canvas,
};

use crate::{
    board::Board,
    tui::{TUI_BOARD_SIZE, TuiConfig, draw::draw_board_bg},
};

pub fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

fn render(frame: &mut Frame) {
    let vertical = Layout::vertical([Constraint::Percentage(100)]).spacing(1);
    let horizontal = Layout::horizontal([Constraint::Percentage(100)]).spacing(1);
    let [main] = frame.area().layout(&vertical);
    let [area] = main.layout(&horizontal);

    let config = calc_config(area);

    render_canvas(frame, &config, Board::new());
    draw_board_bg(frame.buffer_mut(), &config);
}

fn calc_config(area: Rect) -> TuiConfig {
    let y_cells = min(area.height, area.width / 2);
    let x_cells = y_cells * 2;

    let cell_area = Rect {
        x: area.x + (area.width - x_cells) / 2,
        y: area.y + (area.height - y_cells) / 2,
        width: x_cells,
        height: y_cells,
    };
    let octant_size = TUI_BOARD_SIZE / (x_cells as f64 * 2.0);

    TuiConfig {
        cell_area,
        octant_size,
    }
}

fn render_canvas(frame: &mut Frame, config: &TuiConfig, board: Board) {
    let half_octant = config.octant_size / 2.0;
    let bounds = [half_octant, TUI_BOARD_SIZE - half_octant];

    let canvas = Canvas::default()
        .x_bounds(bounds)
        .y_bounds(bounds)
        .marker(Marker::Braille)
        .paint(|ctx| {
            let tui_pieces = board.to_tui_pieces();
            for tp in tui_pieces {
                ctx.draw(&tp);
            }
        });

    frame.render_widget(canvas, config.cell_area);
}
