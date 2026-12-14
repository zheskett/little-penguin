use std::cmp::min;

use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Rect},
    symbols::Marker,
    widgets::canvas::Canvas,
};

use crate::{
    board::Board,
    tui::{
        TUI_BOARD_SIZE, TuiConfig,
        draw::{draw_board_bg, draw_rank_file},
    },
};

pub fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut config = TuiConfig {
        flipped: true,
        ..Default::default()
    };
    loop {
        terminal.draw(|frame| render(frame, &mut config))?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

fn render(frame: &mut Frame, config: &mut TuiConfig) {
    let vertical = Layout::vertical([Constraint::Fill(1)]).vertical_margin(1);
    let horizontal = Layout::horizontal([Constraint::Fill(1)]).horizontal_margin(2);
    let [main] = frame.area().layout(&vertical);
    let [area] = main.layout(&horizontal);

    let (cell_area, octant_size) = calc_canvas_config(area);
    config.cell_area = cell_area;
    config.octant_size = octant_size;

    render_canvas(frame, config, Board::new());
    draw_rank_file(frame, config);
    draw_board_bg(frame.buffer_mut(), config);
}

fn calc_canvas_config(area: Rect) -> (Rect, f64) {
    let y_cells = min(area.height, area.width / 2);
    let x_cells = y_cells * 2;

    let cell_area = Rect {
        x: area.x + (area.width - x_cells) / 2,
        y: area.y + (area.height - y_cells) / 2,
        width: x_cells,
        height: y_cells,
    };
    let octant_size = TUI_BOARD_SIZE / (x_cells as f64 * 2.0);

    (cell_area, octant_size)
}

fn render_canvas(frame: &mut Frame, config: &TuiConfig, board: Board) {
    let half_octant = config.octant_size / 2.0;
    let bounds = [half_octant, TUI_BOARD_SIZE - half_octant];

    let canvas = Canvas::default()
        .x_bounds(bounds)
        .y_bounds(bounds)
        .marker(Marker::Octant)
        .paint(|ctx| {
            let tui_pieces = board.to_tui_pieces(config.flipped);
            for tp in tui_pieces {
                ctx.draw(&tp);
            }
        });

    frame.render_widget(canvas, config.cell_area);
}
