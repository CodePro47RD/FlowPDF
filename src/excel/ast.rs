use serde::{Deserialize, Serialize};

/// Definición formal de un libro de Excel avanzado (JSON AST).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExcelWorkbookAst {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub company: Option<String>,
    #[serde(default)]
    pub sheets: Vec<ExcelSheetAst>,
}

/// Definición de una hoja de trabajo en el libro.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelSheetAst {
    pub name: String,
    #[serde(default)]
    pub tab_color: Option<String>,
    #[serde(default)]
    pub freeze: Option<ExcelFreezeAst>,
    #[serde(default)]
    pub columns: Vec<ExcelColumnAst>,
    #[serde(default)]
    pub rows: Vec<ExcelRowAst>,
    #[serde(default)]
    pub cells: Vec<ExcelCellAst>,
    #[serde(default)]
    pub tables: Vec<ExcelTableAst>,
    #[serde(default)]
    pub charts: Vec<ExcelChartAst>,
    #[serde(default)]
    pub merges: Vec<String>,
    #[serde(default)]
    pub autofit: bool,
    #[serde(default)]
    pub show_gridlines: Option<bool>,
    #[serde(default)]
    pub protection: Option<ExcelProtectionAst>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelProtectionAst {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelFreezeAst {
    #[serde(default)]
    pub rows: u32,
    #[serde(default)]
    pub cols: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelColumnAst {
    pub index: Option<u16>,
    pub width: Option<f64>,
    pub num_fmt: Option<String>,
    pub hidden: Option<bool>,
    pub style: Option<ExcelStyleAst>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelRowAst {
    pub index: u32,
    #[serde(default)]
    pub height: Option<f64>,
    #[serde(default)]
    pub hidden: Option<bool>,
    #[serde(default)]
    pub cells: Vec<ExcelCellAst>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelCellAst {
    pub row: Option<u32>,
    pub col: Option<u16>,
    pub address: Option<String>, // e.g. "A1", "B2"
    pub value: Option<serde_json::Value>,
    pub formula: Option<String>,
    pub cached_result: Option<serde_json::Value>,
    pub style: Option<ExcelStyleAst>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExcelStyleAst {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub font_name: Option<String>,
    pub font_size: Option<f64>,
    pub font_color: Option<String>,
    pub background: Option<String>,
    pub num_fmt: Option<String>,
    pub align_h: Option<String>, // "left", "center", "right"
    pub align_v: Option<String>, // "top", "center", "bottom"
    pub wrap_text: Option<bool>,
    pub border: Option<String>,  // "thin", "medium", "thick", "double"
    pub border_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelTableAst {
    pub range: String, // e.g. "A1:D10"
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default = "default_table_style")]
    pub style: String,
    #[serde(default = "default_true")]
    pub autofilter: bool,
    #[serde(default)]
    pub totals_row: bool,
    #[serde(default)]
    pub columns: Vec<ExcelTableColumnAst>,
}

fn default_table_style() -> String {
    "Medium9".to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelTableColumnAst {
    pub name: String,
    #[serde(default)]
    pub total_function: Option<String>, // "sum", "average", "count", "min", "max"
    #[serde(default)]
    pub formula: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelChartAst {
    #[serde(rename = "type")]
    pub chart_type: String, // "bar", "column", "line", "pie", "doughnut", "area", "scatter"
    pub title: Option<String>,
    #[serde(default = "default_chart_position")]
    pub position: ExcelChartPositionAst,
    #[serde(default = "default_chart_size")]
    pub size: ExcelChartSizeAst,
    pub categories: Option<ExcelRangeRefAst>,
    #[serde(default)]
    pub series: Vec<ExcelChartSeriesAst>,
    pub x_axis: Option<String>,
    pub y_axis: Option<String>,
    pub show_legend: Option<bool>,
    pub style: Option<u8>,
}

fn default_chart_position() -> ExcelChartPositionAst {
    ExcelChartPositionAst {
        row: 1,
        col: 5,
        row_offset: 0,
        col_offset: 0,
    }
}

fn default_chart_size() -> ExcelChartSizeAst {
    ExcelChartSizeAst {
        width: 480,
        height: 288,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelChartPositionAst {
    pub row: u32,
    pub col: u16,
    #[serde(default)]
    pub row_offset: u32,
    #[serde(default)]
    pub col_offset: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelChartSizeAst {
    #[serde(default = "default_chart_w")]
    pub width: u32,
    #[serde(default = "default_chart_h")]
    pub height: u32,
}

fn default_chart_w() -> u32 {
    480
}

fn default_chart_h() -> u32 {
    288
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelRangeRefAst {
    pub sheet: Option<String>,
    pub range: String, // e.g. "A2:A10"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelChartSeriesAst {
    pub name: Option<String>,
    pub name_range: Option<ExcelRangeRefAst>,
    pub sheet: Option<String>,
    pub range: String, // e.g. "B2:B10"
    pub secondary_axis: Option<bool>,
}
