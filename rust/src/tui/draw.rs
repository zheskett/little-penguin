use crate::board::Square;
use crate::pieces::{PieceType, Side};
use crate::tui::app::{AppState, xy_to_square};
use crate::tui::ui::{BORDERED_TUI_SQUARE_SIZE, PROMO_BOX_COLOR, PromoPopup};
use crate::tui::{PointPair, TUI_BOARD_SIZE, TuiPiece};

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::style::Color;

use ratatui::symbols::Marker;
use ratatui::symbols::pixel::OCTANTS;
use ratatui::widgets::canvas::{Canvas, Painter, Shape};

pub const HOVER_SQUARE_COLOR: Color = Color::Rgb(80, 200, 80);
const SELECT_SQUARE_COLOR: Color = Color::Rgb(180, 100, 20);
pub const CLICK_SQUARE_COLOR: Color = Color::Rgb(120, 120, 120);
const MOVE_SQUARE_COLOR: Color = Color::Rgb(180, 180, 20);
const CAPTURE_SQUARE_COLOR: Color = Color::Rgb(180, 20, 20);
const SQUARE_0_COLOR: Color = Color::Rgb(85, 40, 5);
const SQUARE_1_COLOR: Color = Color::Rgb(180, 145, 120);

impl Shape for TuiPiece {
    fn draw(&self, painter: &mut Painter) {
        let color = side_to_color(&self.side);
        let points: &[PointPair] = match self.class {
            PieceType::Pawn => &PAWN_COORDS,
            PieceType::Knight => &KNIGHT_COORDS,
            PieceType::Bishop => &BISHOP_COORDS,
            PieceType::Rook => &ROOK_COORDS,
            PieceType::Queen => &QUEEN_COORDS,
            PieceType::King => &KING_COORDS,
        };

        let (x, y) = self.coords;

        for ((x1, y1), (x2, y2)) in points {
            FilledRect {
                xy: (x1 + x, y1 + y),
                wh: (x2 - x1, y2 - y1),
                color,
            }
            .draw(painter);
        }
    }
}

pub fn render_canvas(frame: &mut Frame, state: &AppState) {
    let half_octant = state.config.octant_size / 2.0;
    let bounds = [half_octant, TUI_BOARD_SIZE - half_octant];

    let canvas = Canvas::default()
        .x_bounds(bounds)
        .y_bounds(bounds)
        .marker(Marker::Octant)
        .paint(|ctx| {
            let tui_pieces = state.board.to_tui_pieces(state.flipped);
            for tp in tui_pieces {
                ctx.draw(&tp);
            }
        });

    frame.render_widget(canvas, state.config.cell_area);
}

pub fn draw_board_bg(buffer: &mut Buffer, state: &AppState) {
    for cell_y in state.config.cell_area.top()..state.config.cell_area.bottom() {
        let area_y = (cell_y - state.config.cell_area.top()) as usize;

        for cell_x in state.config.cell_area.left()..state.config.cell_area.right() {
            let area_x = (cell_x - state.config.cell_area.left()) as usize;
            let cell = &mut buffer[(cell_x, cell_y)];

            let mut mask: u8 = 0;
            let mut fg_color: Color = Color::Reset;
            let mut bg_color: Color = Color::Reset;

            for octant in 0..8 {
                let x = ((octant % 2 + area_x * 2) as f64 + 0.5) * state.config.octant_size;
                let y = TUI_BOARD_SIZE
                    - ((octant / 2 + area_y * 4) as f64 + 0.5) * state.config.octant_size;
                let Some(sq) = xy_to_square((x, y)) else {
                    continue;
                };

                let sq_color = square_to_color(sq, state);

                if fg_color == Color::Reset {
                    fg_color = sq_color;
                } else if fg_color != sq_color {
                    bg_color = sq_color;
                }

                if fg_color == sq_color {
                    mask |= 1u8 << octant;
                }
            }

            if cell.symbol() != " " {
                cell.set_bg(fg_color);
            } else {
                cell.set_fg(fg_color)
                    .set_bg(bg_color)
                    .set_char(OCTANTS[mask as usize]);
            }
        }
    }
}

pub fn draw_promo_board_bg(buffer: &mut Buffer, popup: &PromoPopup) {
    for cell_y in popup.cell_area.top()..popup.cell_area.bottom() {
        let area_y = (cell_y - popup.cell_area.top()) as usize;

        for cell_x in popup.cell_area.left()..popup.cell_area.right() {
            let area_x = (cell_x - popup.cell_area.left()) as usize;
            let cell = &mut buffer[(cell_x, cell_y)];

            let mut mask: u8 = 0;
            let mut fg_color: Color = PROMO_BOX_COLOR;
            let mut bg_color: Color = PROMO_BOX_COLOR;

            for octant in 0..8 {
                let x = ((octant % 2 + area_x * 2) as f64 + 0.5) * popup.octant_size;
                let y = BORDERED_TUI_SQUARE_SIZE * 4.0
                    - ((octant / 2 + area_y * 4) as f64 + 0.5) * popup.octant_size;

                let sq_color = popup.xy_to_color((x, y));
                if sq_color == PROMO_BOX_COLOR {
                    continue;
                }

                if fg_color == PROMO_BOX_COLOR {
                    fg_color = sq_color;
                } else if fg_color != sq_color {
                    bg_color = sq_color;
                }

                if fg_color == sq_color {
                    mask |= 1u8 << octant;
                }
            }

            if cell.symbol() != " " {
                cell.set_bg(fg_color);
            } else {
                cell.set_fg(fg_color)
                    .set_bg(bg_color)
                    .set_char(OCTANTS[mask as usize]);
            }
        }
    }
}

struct FilledRect {
    xy: (f64, f64),
    wh: (f64, f64),
    color: Color,
}

impl Shape for FilledRect {
    fn draw(&self, painter: &mut Painter) {
        let Some((x1, y1)) = painter.get_point(self.xy.0, self.xy.1) else {
            return;
        };
        let Some((x2, y2)) = painter.get_point(self.xy.0 + self.wh.0, self.xy.1 + self.wh.1) else {
            return;
        };

        for y in (y2..y1).rev() {
            for x in x1..x2 {
                painter.paint(x, y, self.color);
            }
        }
    }
}

fn side_to_color(side: &Side) -> Color {
    match side {
        Side::White => Color::White,
        Side::Black => Color::Rgb(45, 40, 40),
    }
}

fn square_to_color(square: Square, state: &AppState) -> Color {
    if let Some(click) = state.click_square
        && click == square
    {
        return CLICK_SQUARE_COLOR;
    }
    if let Some(select) = state.select_square
        && select == square
    {
        return SELECT_SQUARE_COLOR;
    }
    if let Some(hover) = state.hover_square
        && hover == square
    {
        return HOVER_SQUARE_COLOR;
    }
    if state.capture_squares.contains(&square) {
        return CAPTURE_SQUARE_COLOR;
    }
    if state.move_squares.contains(&square) {
        return MOVE_SQUARE_COLOR;
    }
    match (square.idx().0 + square.idx().1) % 2 {
        0 => SQUARE_0_COLOR,
        _ => SQUARE_1_COLOR,
    }
}

static PAWN_COORDS: [PointPair; 8] = [
    ((1.0, 0.0), (8.0, 1.0)),
    ((2.0, 1.0), (7.0, 2.0)),
    ((3.0, 2.0), (6.0, 3.0)),
    ((3.0, 3.0), (6.0, 4.0)),
    ((3.0, 4.0), (6.0, 5.0)),
    ((2.0, 5.0), (7.0, 6.0)),
    ((2.0, 6.0), (7.0, 7.0)),
    ((3.0, 7.0), (6.0, 8.0)),
];

static KNIGHT_COORDS: [PointPair; 10] = [
    ((1.0, 0.0), (8.0, 1.0)),
    ((2.0, 1.0), (7.0, 2.0)),
    ((2.0, 2.0), (7.0, 3.0)),
    ((3.0, 3.0), (8.0, 4.0)),
    ((3.0, 4.0), (8.0, 5.0)),
    ((1.0, 5.0), (7.0, 6.0)),
    ((1.0, 6.0), (3.0, 7.0)),
    ((4.0, 6.0), (7.0, 7.0)),
    ((2.0, 7.0), (6.0, 8.0)),
    ((4.0, 8.0), (5.0, 9.0)),
];

static BISHOP_COORDS: [PointPair; 10] = [
    ((2.0, 0.0), (7.0, 1.0)),
    ((2.0, 1.0), (7.0, 2.0)),
    ((3.0, 2.0), (6.0, 3.0)),
    ((3.0, 3.0), (6.0, 4.0)),
    ((3.0, 4.0), (6.0, 5.0)),
    ((2.0, 5.0), (4.0, 6.0)),
    ((5.0, 5.0), (6.0, 6.0)),
    ((2.0, 6.0), (4.0, 7.0)),
    ((3.0, 7.0), (4.0, 8.0)),
    ((4.0, 8.0), (5.0, 9.0)),
];

static ROOK_COORDS: [PointPair; 12] = [
    ((1.0, 0.0), (8.0, 1.0)),
    ((1.0, 1.0), (8.0, 2.0)),
    ((2.0, 2.0), (7.0, 3.0)),
    ((2.0, 3.0), (7.0, 4.0)),
    ((2.0, 4.0), (7.0, 5.0)),
    ((1.0, 5.0), (8.0, 6.0)),
    ((1.0, 6.0), (3.0, 7.0)),
    ((4.0, 6.0), (5.0, 7.0)),
    ((6.0, 6.0), (8.0, 7.0)),
    ((1.0, 7.0), (3.0, 8.0)),
    ((4.0, 7.0), (5.0, 8.0)),
    ((6.0, 7.0), (8.0, 8.0)),
];

static QUEEN_COORDS: [PointPair; 13] = [
    ((1.0, 0.0), (8.0, 1.0)),
    ((2.0, 1.0), (7.0, 2.0)),
    ((3.0, 2.0), (6.0, 3.0)),
    ((3.0, 3.0), (6.0, 4.0)),
    ((2.0, 4.0), (7.0, 5.0)),
    ((3.0, 5.0), (6.0, 6.0)),
    ((2.0, 6.0), (7.0, 7.0)),
    ((1.0, 7.0), (2.0, 8.0)),
    ((3.0, 7.0), (6.0, 8.0)),
    ((7.0, 7.0), (8.0, 8.0)),
    ((0.0, 8.0), (1.0, 9.0)),
    ((4.0, 8.0), (5.0, 9.0)),
    ((8.0, 8.0), (9.0, 9.0)),
];

static KING_COORDS: [PointPair; 13] = [
    ((1.0, 0.0), (8.0, 1.0)),
    ((2.0, 1.0), (7.0, 2.0)),
    ((3.0, 2.0), (6.0, 3.0)),
    ((2.0, 3.0), (7.0, 4.0)),
    ((1.0, 4.0), (8.0, 5.0)),
    ((1.0, 5.0), (2.0, 6.0)),
    ((4.0, 5.0), (5.0, 6.0)),
    ((7.0, 5.0), (8.0, 6.0)),
    ((0.0, 6.0), (1.0, 7.0)),
    ((4.0, 6.0), (5.0, 7.0)),
    ((8.0, 6.0), (9.0, 7.0)),
    ((3.0, 7.0), (6.0, 8.0)),
    ((4.0, 8.0), (5.0, 9.0)),
];
