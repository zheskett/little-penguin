use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Padding, Paragraph, Wrap},
};

use crate::tui::app::AppState;

pub const LEFT_INFO_BLOCK_SIZE: u16 = 20;

const KEYBINDS_BOX_COLOR: Color = Color::Magenta;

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
        let id =
            if !state.flipped { (b'A' + i as u8) as char } else { (b'H' - i as u8) as char };

        frame.render_widget(
            Paragraph::new(id.to_string()).style(Style::new().bold().green()),
            char_rect,
        );
    }

    for (i, r) in left_rects.iter().enumerate() {
        let y_offset = r.height.saturating_sub(1) / 2;
        let char_rect = Rect::new(r.x, r.y + y_offset, 1, 1);
        let id =
            if !state.flipped { (b'8' - i as u8) as char } else { (b'1' + i as u8) as char };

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
    .layout(
        &Layout::horizontal([Constraint::Length(LEFT_INFO_BLOCK_SIZE - 2)]).flex(Flex::Center),
    );

    let layout = Layout::vertical([Constraint::Max(2), Constraint::Length(4)]);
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
