use std::cmp::min;

use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Flex, Layout, Rect},
    symbols::Marker,
    widgets::{Paragraph, canvas::Canvas},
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
    let vertical = Layout::vertical([Constraint::Fill(1)]).vertical_margin(1);
    let horizontal = Layout::horizontal([Constraint::Fill(1)]).horizontal_margin(2);
    let [main] = frame.area().layout(&vertical);
    let [area] = main.layout(&horizontal);

    let config = calc_config(area);
    let bot_layout = Layout::horizontal([Constraint::Ratio(1, 8); 8]);
    let left_layout = Layout::vertical([Constraint::Ratio(1, 8); 8]);

    let bot_rects: [Rect; 8] = Rect::new(
        config.cell_area.x,
        config.cell_area.y + config.cell_area.height,
        config.cell_area.width,
        1,
    )
    .layout(&bot_layout);
    let left_rects: [Rect; 8] = Rect::new(
        config.cell_area.x - 2,
        config.cell_area.y,
        1,
        config.cell_area.height,
    )
    .layout(&left_layout);

    for (i, r) in bot_rects.iter().enumerate() {
        let x_offset = r.width.saturating_sub(1) / 2;
        let char_rect = Rect::new(r.x + x_offset, r.y, 1, 1);

        frame.render_widget(
            Paragraph::new(((b'A' + i as u8) as char).to_string()),
            char_rect,
        );
    }

    for (i, r) in left_rects.iter().enumerate() {
        let y_offset = r.height.saturating_sub(1) / 2;
        let char_rect = Rect::new(r.x, r.y + y_offset, 1, 1);

        frame.render_widget(
            Paragraph::new(((b'1' + i as u8) as char).to_string()),
            char_rect,
        );
    }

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
        .marker(Marker::Octant)
        .paint(|ctx| {
            let tui_pieces = board.to_tui_pieces();
            for tp in tui_pieces {
                ctx.draw(&tp);
            }
        });

    frame.render_widget(canvas, config.cell_area);
}
