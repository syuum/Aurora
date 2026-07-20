#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] 
pub struct Style {
    pub fg: Option<(u8, u8, u8)>,
    pub bg: Option<(u8, u8, u8)>,
    pub bold: bool,
    pub italic: bool,
}

#[derive(Debug, Clone)]
pub enum DrawCommand {
    Text { x: u16, y: u16, content: String, style: Style },
    Rect { x: u16, y: u16, w: u16, h: u16, style: Style, radius: u8 },
    Image { x: u16, y: u16, w: u16, h: u16, handle: u64 },
    Clear { x: u16, y: u16, w: u16, h: u16 },
}