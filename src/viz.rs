use std::io::{self, Stdout, stdout};
use std::time::Instant;

use crossterm::ExecutableCommand;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::backend::CrosstermBackend;
use ratatui::prelude::*;
use ratatui::widgets::canvas::{Canvas, Painter, Shape};
use ratatui::widgets::{
    Block, BorderType, Borders, Gauge, List, ListItem, Padding, Paragraph, Sparkline,
};
use symbols::Marker;

use crate::game::Game;
use crate::{FourDirs, GRID_SIZE, Point, VIZ_GAME_SCALE, VIZ_OFFSET};

const COLOR_WALLS: Color = Color::Indexed(137);
const COLOR_BODY: Color = Color::Indexed(140);
const COLOR_HEAD: Color = Color::White;
const COLOR_DEAD: Color = Color::Indexed(205);
const COLOR_FOOD: Color = Color::LightGreen;

struct GameRender<'a> {
    game: &'a Game,
}

impl<'a> GameRender<'a> {
    fn draw_rect(&self, painter: &mut Painter, point: Point, color: Color) {
        let scale = VIZ_GAME_SCALE;
        let offset = ((VIZ_OFFSET) * scale, (VIZ_OFFSET + 2) * scale);
        for dx in 0..scale {
            for dy in 0..scale {
                let x = point.x * scale + dx + offset.0;
                let y = point.y * scale + dy + offset.1;
                painter.paint(x as usize, y as usize, color);
            }
        }
    }

    fn draw_border(&self, painter: &mut Painter) {
        for i in 0..=GRID_SIZE {
            for j in 0..=GRID_SIZE {
                if i == 0 || i == GRID_SIZE || j == 0 || j == GRID_SIZE {
                    self.draw_rect(painter, Point { x: i, y: j }, COLOR_WALLS);
                }
            }
        }
    }

    fn draw_snake(&self, painter: &mut Painter) {
        let body_color = if self.game.is_dead {
            COLOR_DEAD
        } else {
            COLOR_BODY
        };
        let head_color = if self.game.is_dead {
            COLOR_DEAD
        } else {
            COLOR_HEAD
        };
        for &segment in &self.game.body {
            self.draw_rect(painter, segment, body_color);
        }
        self.draw_rect(painter, self.game.head, head_color);
    }

    fn draw_food(&self, painter: &mut Painter) {
        self.draw_rect(painter, self.game.food, COLOR_FOOD);
    }
}
