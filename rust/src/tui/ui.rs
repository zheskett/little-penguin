use ansi_to_tui::IntoText;
use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Rect},
    style::{Color, Style},
    symbols::Marker,
    text::{Line, Span, Text},
    widgets::{
        Block, BorderType, Clear, Padding, Paragraph, Scrollbar, ScrollbarOrientation,
        ScrollbarState, Wrap, canvas::Canvas,
    },
};

use crate::{
    board::{GameFlag, Square},
    consts::PIECES,
    moves::Move,
    pieces::{PieceType, Side},
    tui::{
        TUI_SQUARE_SIZE, TuiPiece,
        app::AppState,
        draw::{CLICK_SQUARE_COLOR, HOVER_SQUARE_COLOR, draw_promo_board_bg},
    },
};

pub const LEFT_INFO_BLOCK_SIZE: u16 = 20;
pub const RIGHT_DEBUG_BLOCK_SIZE: u16 = 40;
pub const BORDERED_TUI_SQUARE_SIZE: f64 = TUI_SQUARE_SIZE + 2.0;

pub const PROMO_BOX_COLOR: Color = Color::Rgb(0x99, 0x6B, 0);
const BG_SQUARE_COLOR: Color = Color::Rgb(85, 40, 5);
const KEYBINDS_BOX_COLOR: Color = Color::Magenta;
const LOG_BOX_COLOR: Color = Color::Rgb(40, 200, 40);

const OVER_POPUP_COLOR: Color = Color::Rgb(0xCC, 0x11, 0x11);

#[derive(Debug)]
pub enum PopupType {
    Promo(PromoPopup),
    Over(OverPopup),
}

pub trait Popup: std::fmt::Debug {
    fn draw(&mut self, frame: &mut Frame, board_area: Rect);
}

impl Popup for Option<PopupType> {
    fn draw(&mut self, frame: &mut Frame, board_area: Rect) {
        let Some(inside) = self else {
            return;
        };
        inside.draw(frame, board_area);
    }
}

impl Popup for PopupType {
    fn draw(&mut self, frame: &mut Frame, board_area: Rect) {
        match self {
            PopupType::Promo(promo_popup) => promo_popup.draw(frame, board_area),
            PopupType::Over(over_popup) => over_popup.draw(frame, board_area),
        }
    }
}

#[derive(Debug, Default)]
pub struct PromoPopup {
    pub moves: Vec<Move>,
    pub turn: Side,
    pub cell_area: Rect,
    pub octant_size: f64,
    pub hover_square: Option<Square>,
    pub click_square: Option<Square>,
}

impl Popup for PromoPopup {
    fn draw(&mut self, frame: &mut Frame, board_area: Rect) {
        let inside = Rect::new(
            board_area.width / 6 + board_area.x,
            board_area.height / 6 + board_area.y,
            (2 * board_area.width) / 3,
            board_area.height / 2,
        );
        (self.cell_area, self.octant_size) = calc_inside_canvas(inside);
        let outside = Rect::new(
            self.cell_area.x - 1,
            self.cell_area.y - 1,
            self.cell_area.width + 2,
            self.cell_area.height + 2,
        );

        frame.render_widget(Clear, outside);
        frame.render_widget(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title("Promote Piece")
                .style(Style::new().bg(PROMO_BOX_COLOR)),
            outside,
        );

        let half_octant = self.octant_size / 2.0;
        let bounds_x = [half_octant, 4.0 * BORDERED_TUI_SQUARE_SIZE - half_octant];
        let bounds_y = [half_octant, BORDERED_TUI_SQUARE_SIZE - half_octant];
        let canvas = Canvas::default()
            .x_bounds(bounds_x)
            .y_bounds(bounds_y)
            .marker(Marker::Octant)
            .paint(|ctx| {
                for (i, &p) in PIECES[PieceType::Knight as usize..=PieceType::Queen as usize]
                    .iter()
                    .enumerate()
                {
                    let tui_p = TuiPiece {
                        class: p,
                        side: self.turn,
                        square: Square(i as u8),
                        coords: (i as f64 * BORDERED_TUI_SQUARE_SIZE + 3.0, 3.0),
                    };
                    ctx.draw(&tui_p);
                }
            });
        frame.render_widget(canvas, self.cell_area);

        draw_promo_board_bg(frame.buffer_mut(), self);
    }
}

impl PromoPopup {
    pub fn xy_to_color(&self, xy: (f64, f64)) -> Color {
        let file = (xy.0 / BORDERED_TUI_SQUARE_SIZE).floor();
        let rank = (xy.1 / BORDERED_TUI_SQUARE_SIZE).floor();
        let diff_x = xy.0 - file * BORDERED_TUI_SQUARE_SIZE;
        let diff_y = xy.1 - rank * BORDERED_TUI_SQUARE_SIZE;

        let in_center = (1.0..BORDERED_TUI_SQUARE_SIZE - 1.0).contains(&diff_x)
            && (1.0..BORDERED_TUI_SQUARE_SIZE - 1.0).contains(&diff_y);

        if !in_center {
            return PROMO_BOX_COLOR;
        }

        let sq = Square::from_idx((file as u8, 0));
        if Some(sq) == self.click_square {
            return CLICK_SQUARE_COLOR;
        }
        if Some(sq) == self.hover_square {
            return HOVER_SQUARE_COLOR;
        }

        BG_SQUARE_COLOR
    }

    pub fn cell_to_square(&self, cell_x: u16, cell_y: u16) -> Option<Square> {
        let area_x = (cell_x as i16 - self.cell_area.left() as i16) as f64;
        let area_y = (cell_y as i16 - self.cell_area.top() as i16) as f64;
        let x = (area_x * 2.0 + 0.5) * self.octant_size;
        let y = BORDERED_TUI_SQUARE_SIZE - (area_y * 4.0 + 2.5) * self.octant_size;
        let file = (x / BORDERED_TUI_SQUARE_SIZE).floor() as i32;
        let rank = (y / BORDERED_TUI_SQUARE_SIZE).floor() as i32;

        if (0..4).contains(&file) && (0..1).contains(&rank) {
            return Some(Square::from_idx((file as u8, rank as u8)));
        }

        None
    }
}

#[derive(Debug, Default)]
pub struct OverPopup {
    pub turn: Side,
    pub flag: GameFlag,
}

impl Popup for OverPopup {
    fn draw(&mut self, frame: &mut Frame, board_area: Rect) {
        let inside = Rect::new(
            board_area.width / 3 + board_area.x,
            board_area.height / 6 + board_area.y,
            board_area.width / 3,
            6,
        );

        let color_str = if self.turn == Side::White { "Black" } else { "White" };
        let over_str = if self.flag.is_loss() {
            format!("{color_str} wins via {}", self.flag)
        } else {
            format!("Tie via {}", self.flag)
        };
        let lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("Game Over", Style::new().white().bold())]),
            Line::from(vec![Span::styled(
                over_str,
                Style::new().white().bold().underlined(),
            )]),
            Line::from(vec![Span::default()]),
            Line::from(vec![
                Span::styled("r", Style::new().white().bold().underlined()),
                Span::styled(" - Reset", Style::new().white().not_bold()),
            ]),
        ];

        let paragraph = Paragraph::new(Text::from(lines));
        frame.render_widget(Clear, inside);
        frame.render_widget(
            paragraph
                .block(Block::bordered().style(Style::new().bg(OVER_POPUP_COLOR)))
                .centered(),
            inside,
        );
    }
}

#[derive(Debug, Default)]
pub struct LogBox {
    pub lines: Vec<Line<'static>>,
    pub scroll: u16,
    pub max_scroll: u16,
    pub auto_scroll: bool,
    pub area: Rect,
}

impl LogBox {
    pub fn push(&mut self, log: String) {
        let line = match log.into_text() {
            Ok(text) => text.lines.into_iter().next().unwrap_or_default(),
            Err(_) => Line::raw(log),
        };

        self.lines.push(line);

        if self.lines.len() >= 2048 {
            self.lines.remove(0);

            if !self.auto_scroll {
                self.scroll = self.scroll.saturating_sub(1);
            }
        }
    }

    pub fn render(&mut self, frame: &mut Frame) {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title("Penguin Logs")
            .border_style(Style::new().fg(LOG_BOX_COLOR).bold())
            .padding(Padding::horizontal(1));

        let paragraph = Paragraph::new(Text::from(self.lines.clone())).wrap(Wrap { trim: true });

        let inner = block.inner(self.area);
        self.max_scroll = (paragraph.line_count(inner.width) as u16).saturating_sub(inner.height);

        self.scroll =
            if self.auto_scroll { self.max_scroll } else { self.scroll.min(self.max_scroll) };

        frame.render_widget(paragraph.scroll((self.scroll, 0)).block(block), self.area);

        if self.max_scroll > 0 {
            let mut scroll_state =
                ScrollbarState::new(self.max_scroll as usize + 1).position(self.scroll as usize);
            frame.render_stateful_widget(
                Scrollbar::new(ScrollbarOrientation::VerticalRight),
                self.area,
                &mut scroll_state,
            );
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
        let id = if !state.flipped { (b'A' + i as u8) as char } else { (b'H' - i as u8) as char };

        frame.render_widget(
            Paragraph::new(id.to_string()).style(Style::new().bold().green()),
            char_rect,
        );
    }

    for (i, r) in left_rects.iter().enumerate() {
        let y_offset = r.height.saturating_sub(1) / 2;
        let char_rect = Rect::new(r.x, r.y + y_offset, 1, 1);
        let id = if !state.flipped { (b'8' - i as u8) as char } else { (b'1' + i as u8) as char };

        frame.render_widget(
            Paragraph::new(id.to_string()).style(Style::new().bold().red()),
            char_rect,
        );
    }
}

pub fn draw_info_blocks(frame: &mut Frame, state: &AppState) {
    let [centered] = Rect::new(
        0,
        state.config.cell_area.y,
        state.config.cell_area.x - 2,
        state.config.cell_area.height,
    )
    .layout(&Layout::horizontal([Constraint::Length(LEFT_INFO_BLOCK_SIZE - 2)]).flex(Flex::Center));

    let layout = Layout::vertical([Constraint::Max(2), Constraint::Length(8)]);
    let [_, left_rect] = centered.layout(&layout);

    let text: Vec<Line> = vec![
        Line::from(vec![
            Span::styled("q", Style::new().white().bold().underlined()),
            Span::styled(" - Quit", Style::new().white().not_bold()),
        ]),
        Line::from(vec![
            Span::styled("f", Style::new().white().bold().underlined()),
            Span::styled(" - Flip Board", Style::new().white().not_bold()),
        ]),
        Line::from(vec![
            Span::styled("u", Style::new().white().bold().underlined()),
            Span::styled(" - Undo", Style::new().white().not_bold()),
        ]),
        Line::from(vec![
            Span::styled("r", Style::new().white().bold().underlined()),
            Span::styled(" - Reset", Style::new().white().not_bold()),
        ]),
        Line::from(vec![
            Span::styled("↕", Style::new().white().bold()),
            Span::styled(" - ± Movetime", Style::new().white().not_bold()),
        ]),
        Line::from(vec![
            Span::styled("␣", Style::new().white().bold()),
            Span::styled(" - Go Penguin", Style::new().white().not_bold()),
        ]),
    ];
    let keybinds_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title_top("Keybinds")
        .style(Style::new().fg(KEYBINDS_BOX_COLOR).bold())
        .padding(Padding::horizontal(1));
    let keybinds_par = Paragraph::new(text)
        .block(keybinds_block)
        .wrap(Wrap { trim: true });

    frame.render_widget(keybinds_par, left_rect);
}

fn calc_inside_canvas(area: Rect) -> (Rect, f64) {
    let x_cells = (area.width / 2) * 2;
    let y_cells = area.width / 8;

    let cell_area = Rect {
        x: area.x + (area.width - x_cells) / 2,
        y: area.y + (area.height - y_cells) / 2,
        width: x_cells,
        height: y_cells,
    };
    let octant_size = BORDERED_TUI_SQUARE_SIZE * 4.0 / (x_cells as f64 * 2.0);

    (cell_area, octant_size)
}
