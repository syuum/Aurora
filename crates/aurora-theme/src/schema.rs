use serde::{Deserialize, Serialize};

/// テーマ定義そのもの。JSON <-> struct のシリアライズ境界。
/// 仕様の「Color / Border / Radius / Padding / Shadow / Animation / Cursor / Font / Icon」
/// をそれぞれ独立したサブ構造体にし、部分的な共有(色だけ共有 等)がしやすいようにする。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub author: Option<String>,
    pub version: String,

    pub colors: ColorScheme,
    pub border: BorderStyle,
    pub radius: u8,
    pub padding: Spacing,
    pub shadow: ShadowStyle,
    pub animation: AnimationStyle,
    pub cursor: CursorStyle,
    pub font: FontStyle,
    pub icon_theme: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorScheme {
    pub background: (u8, u8, u8),
    pub foreground: (u8, u8, u8),
    pub accent: (u8, u8, u8),
    pub surface: (u8, u8, u8),
    pub error: (u8, u8, u8),
    pub warning: (u8, u8, u8),
    pub success: (u8, u8, u8),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BorderStyle {
    pub width: u8,
    pub color: (u8, u8, u8),
    pub focused_color: (u8, u8, u8),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spacing {
    pub top: u8,
    pub right: u8,
    pub bottom: u8,
    pub left: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShadowStyle {
    pub enabled: bool,
    pub blur: u8,
    pub opacity: f32, // 0.0 - 1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationStyle {
    pub enabled: bool,
    pub duration_ms: u32,
    pub easing: String, // "ease-in-out" 等、Renderer側で解釈
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorStyle {
    pub shape: String, // "block" | "bar" | "underline"
    pub blink: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontStyle {
    pub family: String,
    pub size: u8,
}

impl Default for Theme {
    fn default() -> Self {
        // 仕様の「ダークテーマ中心」を満たすデフォルト値
        Self {
            name: "aurora-dark".into(),
            author: Some("Aurora Team".into()),
            version: "1.0.0".into(),
            colors: ColorScheme {
                background: (18, 18, 24),
                foreground: (220, 220, 230),
                accent: (100, 140, 255),
                surface: (30, 30, 38),
                error: (240, 90, 90),
                warning: (240, 190, 90),
                success: (100, 220, 140),
            },
            border: BorderStyle {
                width: 1,
                color: (60, 60, 70),
                focused_color: (100, 140, 255),
            },
            radius: 8,
            padding: Spacing { top: 1, right: 1, bottom: 1, left: 1 },
            shadow: ShadowStyle { enabled: true, blur: 12, opacity: 0.35 },
            animation: AnimationStyle { enabled: true, duration_ms: 150, easing: "ease-out".into() },
            cursor: CursorStyle { shape: "bar".into(), blink: true },
            font: FontStyle { family: "JetBrainsMono Nerd Font".into(), size: 13 },
            icon_theme: "aurora-icons".into(),
        }
    }
}