use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Rect},
    symbols::Marker,
    widgets::canvas::Canvas,
};

use crate::{board::Board, pieces::Side, tui::TuiPiece};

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
        .x_bounds([-120.0, 120.0])
        .y_bounds([-60.0, 60.0])
        .marker(Marker::Octant)
        .paint(|ctx| {
            for i in 0..8 {
                ctx.draw(&TuiPiece {
                    class: i.into(),
                    side: Side::Black,
                    coords: (0.0, ((i * 13) as f64 - 55.0)),
                });
            }
        });

    frame.render_widget(canvas, area);
}
