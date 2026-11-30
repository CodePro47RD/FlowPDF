use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Size {
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }

    pub fn zero() -> Self {
        Self { width: 0.0, height: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn from_origin_and_size(origin: Point, size: Size) -> Self {
        Self {
            x: origin.x,
            y: origin.y,
            width: size.width,
            height: size.height,
        }
    }

    pub fn deflate(&self, insets: EdgeInsets) -> Self {
        Self {
            x: self.x + insets.left,
            y: self.y + insets.top,
            width: (self.width - insets.horizontal()).max(0.0),
            height: (self.height - insets.vertical()).max(0.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct EdgeInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl EdgeInsets {
    pub fn all(value: f32) -> Self {
        Self { top: value, right: value, bottom: value, left: value }
    }

    pub fn symmetric(vertical: f32, horizontal: f32) -> Self {
        Self { top: vertical, bottom: vertical, left: horizontal, right: horizontal }
    }

    pub fn horizontal(&self) -> f32 {
        self.left + self.right
    }

    pub fn vertical(&self) -> f32 {
        self.top + self.bottom
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoxConstraints {
    pub min_width: f32,
    pub max_width: f32,
    pub min_height: f32,
    pub max_height: f32,
}

impl BoxConstraints {
    pub fn new(min_width: f32, max_width: f32, min_height: f32, max_height: f32) -> Self {
        Self { min_width, max_width, min_height, max_height }
    }

    pub fn tight_for(width: Option<f32>, height: Option<f32>) -> Self {
        Self {
            min_width: width.unwrap_or(0.0),
            max_width: width.unwrap_or(f32::INFINITY),
            min_height: height.unwrap_or(0.0),
            max_height: height.unwrap_or(f32::INFINITY),
        }
    }

    pub fn constrain(&self, size: Size) -> Size {
        Size {
            width: size.width.clamp(self.min_width, self.max_width),
            height: size.height.clamp(self.min_height, self.max_height),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(hex: &str) -> Self {
        let hex = hex.trim_start_matches('#');
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
            Self::rgb(r, g, b)
        } else if hex.len() == 8 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
            let a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255) as f32 / 255.0;
            Self::rgba(r, g, b, a)
        } else {
            Self::rgb(0.0, 0.0, 0.0)
        }
    }

    pub fn black() -> Self { Self::rgb(0.0, 0.0, 0.0) }
    pub fn white() -> Self { Self::rgb(1.0, 1.0, 1.0) }
    pub fn transparent() -> Self { Self::rgba(0.0, 0.0, 0.0, 0.0) }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PageSize {
    A4,
    Letter,
    Legal,
    A3,
    A5,
    Roll80,
    Roll58,
    Roll57,
}

impl PageSize {
    pub const ROLL_80_WIDTH: f32 = 226.77; // 80mm en puntos (80 * 72 / 25.4)
    pub const ROLL_58_WIDTH: f32 = 164.41; // 58mm en puntos (58 * 72 / 25.4)
    pub const ROLL_57_WIDTH: f32 = 161.57; // 57mm en puntos (57 * 72 / 25.4)

    pub fn dimensions(&self, orientation: &str) -> (f32, f32) {
        let (mut w, mut h) = match self {
            PageSize::A4 => (595.28, 841.89),
            PageSize::Letter => (612.0, 792.0),
            PageSize::Legal => (612.0, 1008.0),
            PageSize::A3 => (841.89, 1190.55),
            PageSize::A5 => (419.53, 595.28),
            PageSize::Roll80 => (Self::ROLL_80_WIDTH, 841.89),
            PageSize::Roll58 => (Self::ROLL_58_WIDTH, 841.89),
            PageSize::Roll57 => (Self::ROLL_57_WIDTH, 841.89),
        };
        if orientation.eq_ignore_ascii_case("landscape") {
            std::mem::swap(&mut w, &mut h);
        }
        (w, h)
    }

    /// Indica si este tamaño corresponde a un formato de rollo continuo térmico (POS).
    pub fn is_roll(&self) -> bool {
        matches!(self, PageSize::Roll80 | PageSize::Roll58 | PageSize::Roll57)
    }

    pub fn from_str(s: &str) -> Self {
        let norm = s.trim().to_uppercase().replace(['_', '-'], "");
        match norm.as_str() {
            "LETTER" => PageSize::Letter,
            "LEGAL" => PageSize::Legal,
            "A3" => PageSize::A3,
            "A5" => PageSize::A5,
            "ROLL80" | "80MM" | "POS80" | "TICKET80" | "RECEIPT80" | "THERMAL80" | "TICKET" | "RECEIPT" | "POS" => {
                PageSize::Roll80
            }
            "ROLL58" | "58MM" | "POS58" | "TICKET58" | "RECEIPT58" | "THERMAL58" => {
                PageSize::Roll58
            }
            "ROLL57" | "57MM" | "POS57" | "TICKET57" | "RECEIPT57" | "THERMAL57" => {
                PageSize::Roll57
            }
            _ => PageSize::A4,
        }
    }

    /// Parsea dimensiones personalizadas desde una cadena (ej. "80x200mm", "80mm x 150mm", "226.77x400").
    /// Retorna `Some((width_pt, height_pt))` si la cadena tiene formato `ANCHO x ALTO`.
    pub fn parse_custom_dimensions(s: &str) -> Option<(f32, f32)> {
        let s = s.trim();
        let parts: Vec<&str> = if s.contains('x') || s.contains('X') {
            s.split(['x', 'X']).collect()
        } else if s.contains(',') {
            s.split(',').collect()
        } else {
            return None;
        };

        if parts.len() == 2 {
            let w = parse_length_unit_to_pt(parts[0])?;
            let h = parse_length_unit_to_pt(parts[1])?;
            Some((w, h))
        } else {
            None
        }
    }
}

/// Convierte una cadena de longitud con unidad (mm, cm, in, pt) a puntos tipográficos.
pub fn parse_length_unit_to_pt(s: &str) -> Option<f32> {
    let s = s.trim().to_lowercase();
    if s.ends_with("mm") {
        let v = s.trim_end_matches("mm").trim().parse::<f32>().ok()?;
        Some(v * 72.0 / 25.4)
    } else if s.ends_with("cm") {
        let v = s.trim_end_matches("cm").trim().parse::<f32>().ok()?;
        Some(v * 720.0 / 25.4)
    } else if s.ends_with("in") {
        let v = s.trim_end_matches("in").trim().parse::<f32>().ok()?;
        Some(v * 72.0)
    } else if s.ends_with("pt") {
        let v = s.trim_end_matches("pt").trim().parse::<f32>().ok()?;
        Some(v)
    } else {
        s.parse::<f32>().ok()
    }
}
