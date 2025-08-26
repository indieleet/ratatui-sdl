use ratatui::backend::{self, Backend};
use ratatui::buffer;
use ratatui::style::Color;
use ratatui::prelude::*;
use std::io;

const IOSEVKA: &[u8; 13065528] = core::include_bytes!("../IosevkaTermSlabNerdFontPropo-Regular.ttf");

pub struct SdlBackend {
    pub canvas: sdl2::render::Canvas<sdl2::video::Window>,
    pub ctx: sdl2::Sdl,
    pub ttf_context: sdl2::ttf::Sdl2TtfContext,
    pub size: (u16, u16)
}

impl SdlBackend {
    pub fn new(name: &str, size: (u16, u16)) -> SdlBackend {
        let sdl_context = sdl2::init().unwrap();
        let video_subsystem = sdl_context.video().unwrap();
        let window = video_subsystem
            .window(name, size.0 as u32, size.1 as u32)
            .position_centered()
            .build()
            .map_err(|e| e.to_string())
            .unwrap();
        let canvas = window
            .into_canvas()
            .software()
            .build()
            .map_err(|e| e.to_string())
            .unwrap();
        let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string()).unwrap();
        SdlBackend {
            canvas,
            ctx: sdl_context,
            ttf_context,
            size
        }
    }

    pub fn get_ctx(&self) -> &sdl2::Sdl {
        &self.ctx
    }

    pub fn get_ctx_mut(&mut self) -> &mut sdl2::Sdl {
        &mut self.ctx
    }
}

impl Default for SdlBackend {
    fn default() -> Self {
        SdlBackend::new("sdl2-ratatui", (640, 480))
    }
}

impl Backend for SdlBackend {
    fn draw<'a, I>(&mut self, content: I) -> std::io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a buffer::Cell)>,
    {
        let ttf_context = &self.ttf_context;

        let mut font = ttf_context
            .load_font_from_rwops(sdl2::rwops::RWops::from_bytes(IOSEVKA).unwrap(), 9)
            .unwrap();
        font.set_style(sdl2::ttf::FontStyle::NORMAL);
        let texture_creator = self.canvas.texture_creator();
        for (x, y, el) in content {
            let target = sdl2::rect::Rect::new(x as i32 * 8, y as i32 * 12, 8, 12);
            let mut color_fg = match el.fg {
                Color::Rgb(red, green, blue) => (red, green, blue),
                _ => (255, 255, 255),
            };
            let mut color_bg = match el.bg {
                Color::Rgb(red, green, blue) => (red, green, blue),
                _ => (0, 0, 0),
            };
            if let ratatui::style::Modifier::REVERSED = el.modifier {
                core::mem::swap(&mut color_bg, &mut color_fg);
            };
            let bg_rect = sdl2::rect::Rect::new(x as i32 * 8, y as i32 * 12, 8, 12);
            self.canvas.set_draw_color(sdl2::pixels::Color::RGBA(
                color_bg.0, color_bg.1, color_bg.2, 255,
            ));
            let _ = self.canvas.fill_rect(bg_rect);
            let surface = font
                .render(el.symbol())
                .blended(sdl2::pixels::Color::RGBA(
                    color_fg.0, color_fg.1, color_fg.2, 255,
                ))
                .map_err(|e| e.to_string())
                .unwrap();
            let texture = texture_creator
                .create_texture_from_surface(&surface)
                .map_err(|e| e.to_string())
                .unwrap();

            //let sdl2::render::TextureQuery { width, height, .. } = texture.query();
            self.canvas.copy(&texture, None, Some(target)).unwrap();
        }
        self.canvas.present();
        Ok(())
    }
    fn size(&self) -> io::Result<Size> {
        Ok(Size::new(self.size.0 / 8, self.size.0 / 12))
    }
    fn clear(&mut self) -> io::Result<()> {
        self.canvas.clear();
        Ok(())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
    fn get_cursor(&mut self) -> io::Result<(u16, u16)> {
        Ok((0, 0))
    }
    fn set_cursor(&mut self, _x: u16, _y: u16) -> io::Result<()> {
        Ok(())
    }
    fn hide_cursor(&mut self) -> io::Result<()> {
        Ok(())
    }
    fn show_cursor(&mut self) -> io::Result<()> {
        Ok(())
    }
    fn window_size(&mut self) -> io::Result<backend::WindowSize> {
        Ok(backend::WindowSize {
            columns_rows: (self.size.0 / 8, self.size.1 / 12).into(),
            pixels: (self.size.0, self.size.1).into(),
        })
    }
    fn append_lines(&mut self, _n: u16) -> io::Result<()> {
        Ok(())
    }
    fn clear_region(&mut self, _clear_type: backend::ClearType) -> io::Result<()> {
        Ok(())
    }
    fn get_cursor_position(&mut self) -> io::Result<Position> {
        Ok(Position::new(0, 0))
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, _position: P) -> io::Result<()> {
        Ok(())
    }
}
