use rust_xlsxwriter::{Color as XlsxColor, Format, FormatAlign, FormatBorder, FormatUnderline};
use crate::excel::ast::ExcelStyleAst;

/// Construye un `Format` de `rust_xlsxwriter` a partir de un `ExcelStyleAst`.
pub fn build_format_from_ast(ast: &ExcelStyleAst) -> Format {
    let mut fmt = Format::new();

    if ast.bold.unwrap_or(false) {
        fmt = fmt.set_bold();
    }
    if ast.italic.unwrap_or(false) {
        fmt = fmt.set_italic();
    }
    if ast.underline.unwrap_or(false) {
        fmt = fmt.set_underline(FormatUnderline::Single);
    }
    if let Some(sz) = ast.font_size {
        fmt = fmt.set_font_size(sz);
    }
    if let Some(name) = &ast.font_name {
        fmt = fmt.set_font_name(name);
    }
    if let Some(fc) = &ast.font_color {
        if let Some(color) = parse_color_to_xlsx(fc) {
            fmt = fmt.set_font_color(color);
        }
    }
    if let Some(bg) = &ast.background {
        if let Some(color) = parse_color_to_xlsx(bg) {
            fmt = fmt.set_background_color(color);
        }
    }
    if let Some(num_fmt) = &ast.num_fmt {
        fmt = fmt.set_num_format(num_fmt);
    }
    if let Some(align) = &ast.align_h {
        match align.to_lowercase().as_str() {
            "center" => { fmt = fmt.set_align(FormatAlign::Center); }
            "right" => { fmt = fmt.set_align(FormatAlign::Right); }
            "left" => { fmt = fmt.set_align(FormatAlign::Left); }
            "fill" => { fmt = fmt.set_align(FormatAlign::Fill); }
            "justify" => { fmt = fmt.set_align(FormatAlign::Justify); }
            _ => {}
        }
    }
    if let Some(align) = &ast.align_v {
        match align.to_lowercase().as_str() {
            "top" => { fmt = fmt.set_align(FormatAlign::Top); }
            "center" | "middle" => { fmt = fmt.set_align(FormatAlign::VerticalCenter); }
            "bottom" => { fmt = fmt.set_align(FormatAlign::Bottom); }
            _ => {}
        }
    }
    if ast.wrap_text.unwrap_or(false) {
        fmt = fmt.set_text_wrap();
    }
    if let Some(border) = &ast.border {
        let b_style = match border.to_lowercase().as_str() {
            "medium" => FormatBorder::Medium,
            "thick" => FormatBorder::Thick,
            "double" => FormatBorder::Double,
            "dashed" => FormatBorder::Dashed,
            "dotted" => FormatBorder::Dotted,
            _ => FormatBorder::Thin,
        };
        fmt = fmt.set_border(b_style);
    }
    if let Some(bc) = &ast.border_color {
        if let Some(color) = parse_color_to_xlsx(bc) {
            fmt = fmt.set_border_color(color);
        }
    }

    fmt
}

/// Convierte una cadena de color (#RRGGBB o nombre) en `rust_xlsxwriter::Color`.
pub fn parse_color_to_xlsx(val: &str) -> Option<XlsxColor> {
    let clean = val.trim();
    if clean.is_empty() {
        return None;
    }

    match clean.to_lowercase().as_str() {
        "black" => return Some(XlsxColor::Black),
        "white" => return Some(XlsxColor::White),
        "red" => return Some(XlsxColor::Red),
        "blue" => return Some(XlsxColor::Blue),
        "green" => return Some(XlsxColor::Green),
        "yellow" => return Some(XlsxColor::Yellow),
        "cyan" => return Some(XlsxColor::Cyan),
        "magenta" => return Some(XlsxColor::Magenta),
        "gray" | "grey" => return Some(XlsxColor::Gray),
        _ => {}
    }

    let hex = clean.trim_start_matches('#');
    if hex.len() == 6 {
        let rgb = u32::from_str_radix(hex, 16).ok()?;
        Some(XlsxColor::RGB(rgb))
    } else if hex.len() == 8 {
        // RGBA: tomar RGB
        let rgb = u32::from_str_radix(&hex[..6], 16).ok()?;
        Some(XlsxColor::RGB(rgb))
    } else if hex.len() == 3 {
        let r = &hex[0..1];
        let g = &hex[1..2];
        let b = &hex[2..3];
        let expanded = format!("{}{}{}{}{}{}", r, r, g, g, b, b);
        let rgb = u32::from_str_radix(&expanded, 16).ok()?;
        Some(XlsxColor::RGB(rgb))
    } else {
        None
    }
}
