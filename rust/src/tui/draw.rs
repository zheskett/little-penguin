use crate::board::Square;
use crate::pieces::{PieceType, Side};
use crate::tui::app::{AppState, xy_to_square};
use crate::tui::{PointPair, TUI_BOARD_SIZE, TuiPiece};

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Color, Style};

use ratatui::symbols::Marker;
use ratatui::symbols::pixel::OCTANTS;
use ratatui::widgets::canvas::{Canvas, Painter, Shape};
use ratatui::widgets::{Block, BorderType, Paragraph};

pub const LEFT_INFO_BLOCK_SIZE: u16 = 12;

const HOVER_SQUARE_COLOR: Color = Color::Green;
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
                let x =
                    ((octant % 2 + area_x * 2) as f64 + 0.5) * state.config.octant_size;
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

pub fn draw_rank_file(frame: &mut Frame, state: &AppState) {
    let bot_layout = Layout::horizontal([Constraint::Ratio(1, 8); 8]);
    let left_layout = Layout::vertical([Constraint::Ratio(1, 8); 8]);
    let bot_rects: [Rect; 8] = Rect::new(
        state.config.cell_area.x,
        state.config.cell_area.y + state.config.cell_area.height,
        state.config.cell_area.width,
        1,
    )
    .layout(&bot_layout);
    let left_rects: [Rect; 8] = Rect::new(
        state.config.cell_area.x - 2,
        state.config.cell_area.y,
        1,
        state.config.cell_area.height,
    )
    .layout(&left_layout);

    for (i, r) in bot_rects.iter().enumerate() {
        let x_offset = r.width.saturating_sub(1) / 2;
        let char_rect = Rect::new(r.x + x_offset, r.y, 1, 1);
        let id = if !state.flipped {
            (b'A' + i as u8) as char
        } else {
            (b'H' - i as u8) as char
        };

        frame.render_widget(
            Paragraph::new(id.to_string()).style(Style::new().bold().green()),
            char_rect,
        );
    }

    for (i, r) in left_rects.iter().enumerate() {
        let y_offset = r.height.saturating_sub(1) / 2;
        let char_rect = Rect::new(r.x, r.y + y_offset, 1, 1);
        let id = if !state.flipped {
            (b'8' - i as u8) as char
        } else {
            (b'1' + i as u8) as char
        };

        frame.render_widget(
            Paragraph::new(id.to_string()).style(Style::new().bold().red()),
            char_rect,
        );
    }
}

pub fn draw_info_blocks(frame: &mut Frame, state: &AppState) {
    let layout = Layout::vertical([Constraint::Length(8), Constraint::Length(8)])
        .flex(Flex::SpaceAround);
    let [_, centered, _] = Rect::new(
        0,
        state.config.cell_area.y,
        state.config.cell_area.x - 2,
        state.config.cell_area.height,
    )
    .layout(&Layout::horizontal([
        Constraint::Max(4),
        Constraint::Min(LEFT_INFO_BLOCK_SIZE - 2),
        Constraint::Max(4),
    ]));

    let [left_rect, _] = centered.layout(&layout);

    frame.render_widget(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .title_top("Keybinds"),
        left_rect,
    );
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

fn square_to_color(square: Square, state: &AppState) -> Color {
    if let Some(hover) = state.hover_square
        && hover == square
    {
        return HOVER_SQUARE_COLOR;
    }

    match (square.idx().0 + square.idx().1) % 2 {
        0 => SQUARE_0_COLOR,
        _ => SQUARE_1_COLOR,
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
