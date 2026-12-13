use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Rect},
    symbols::Marker,
    widgets::canvas::Canvas,
};

use crate::{
    board::Board,
    tui::{TUI_X_BOUNDS, TUI_Y_BOUNDS},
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

    render_canvas(frame, area);
}

fn render_canvas(frame: &mut Frame, area: Rect) {
    let board = Board::new();

    let canvas = Canvas::default()
        .x_bounds([0.0, TUI_X_BOUNDS])
        .y_bounds([0.0, TUI_Y_BOUNDS])
        .marker(Marker::Block)
        .paint(|ctx| {
            ctx.draw(&board);
            ctx.marker(Marker::Octant);

            let tui_pieces = board.to_tui_pieces();
            for tp in tui_pieces {
                ctx.draw(&tp);
            }
        });

    frame.render_widget(canvas, area);
}
