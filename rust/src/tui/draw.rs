use crate::board::Square;
use crate::pieces::{PieceType, Side};
use crate::tui::{PointPair, TUI_BOARD_SIZE, TUI_SQUARE_SIZE, TuiConfig, TuiPiece};

use ratatui::buffer::Buffer;
use ratatui::style::Color;

use ratatui::symbols::pixel::OCTANTS;
use ratatui::widgets::canvas::{Painter, Shape};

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

pub fn draw_board_bg(buffer: &mut Buffer, config: &TuiConfig) {
    for cell_y in config.cell_area.top()..config.cell_area.bottom() {
        let area_y = (cell_y - config.cell_area.top()) as usize;

        for cell_x in config.cell_area.left()..config.cell_area.right() {
            let area_x = (cell_x - config.cell_area.left()) as usize;
            let cell = &mut buffer[(cell_x, cell_y)];

            let mut mask: u8 = 0;
            let mut fg_color: Color = Color::Reset;
            let mut bg_color: Color = Color::Reset;

            for octant in 0..8 {
                let x = ((octant % 2 + area_x * 2) as f64 + 0.5) * config.octant_size;
                let y = TUI_BOARD_SIZE
                    - ((octant / 2 + area_y * 4) as f64 + 0.5) * config.octant_size;
                let Some(sq) = xy_to_square((x, y)) else {
                    continue;
                };

                let sq_color = square_to_color(sq);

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

fn xy_to_square(xy: (f64, f64)) -> Option<Square> {
    let (x, y) = xy;
    let file = (x / TUI_SQUARE_SIZE).floor() as i32;
    let rank = (y / TUI_SQUARE_SIZE).floor() as i32;
    if (0..8).contains(&file) && (0..8).contains(&rank) {
        return Some(Square::from_idx((file as u8, rank as u8)));
    }

    None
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
        let Some((x2, y2)) =
            painter.get_point(self.xy.0 + self.wh.0, self.xy.1 + self.wh.1)
        else {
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

fn square_to_color(square: Square) -> Color {
    match (square.idx().0 + square.idx().1) % 2 {
        0 => Color::Rgb(85, 40, 5),
        _ => Color::Rgb(180, 145, 120),
    }
}

const PAWN_COORDS: [PointPair; 8] = [
    ((1.0, 0.0), (8.0, 1.0)),
    ((2.0, 1.0), (7.0, 2.0)),
    ((3.0, 2.0), (6.0, 3.0)),
    ((3.0, 3.0), (6.0, 4.0)),
    ((3.0, 4.0), (6.0, 5.0)),
    ((2.0, 5.0), (7.0, 6.0)),
    ((2.0, 6.0), (7.0, 7.0)),
    ((3.0, 7.0), (6.0, 8.0)),
];

const KNIGHT_COORDS: [PointPair; 10] = [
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

const BISHOP_COORDS: [PointPair; 10] = [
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

const ROOK_COORDS: [PointPair; 12] = [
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

const QUEEN_COORDS: [PointPair; 13] = [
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

const KING_COORDS: [PointPair; 13] = [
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
