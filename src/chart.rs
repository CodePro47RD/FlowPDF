//! Gráficos vectoriales nativos para PDF.
//!
//! El flujo tiene dos etapas bien separadas:
//!
//! 1. **Normalización** ([`ChartSpec::normalize`]): convierte la entrada del usuario (`values`,
//!    `series`, o ambas) en una estructura interna común ([`NormalizedChart`]) sin perder datos.
//! 2. **Renderizado** ([`ChartRenderer::render_spec`]): dibuja la estructura normalizada con
//!    primitivas vectoriales PDF (`PdfOp`).
//!
//! ## Semántica de `values` y `series`
//!
//! * **Solo `values`**
//!   * `[10, 20, 30]` → en gráficos cartesianos es una serie única ("Valores"); en `pie`/`donut`
//!     cada número es un sector.
//!   * `[[10, 20], [30, 40]]` → varias series ("Serie 1", "Serie 2", ...).
//!   * `[{ "label": "A", "value": 10, "color": "#F00" }, ...]` → serie única con etiqueta y color
//!     por punto (las etiquetas actúan como categorías si no se dieron `categories`/`labels`).
//! * **Solo `series`** → comportamiento multiserie clásico. En `pie`/`donut`:
//!   * si cada serie tiene un único valor, cada serie es un sector;
//!   * si hay una única serie con varios valores, cada valor es un sector (etiquetado por categoría);
//!   * si hay varias series con varios valores, cada serie es un sector con la suma de sus valores.
//! * **Ambas** → nunca se descarta nada: los datos de `values` van primero y a continuación los de
//!   `series` (como series adicionales, o como sectores adicionales en `pie`/`donut`).
//!
//! Colores: color explícito (serie o punto) → `colors[i]` → paleta por defecto.

use crate::ast::{ChartSeriesAst, ChartValuesAst};
use crate::core::{Color, Rect, Size};
use crate::metrics::helvetica_width;
use crate::pdf_engine::PdfOp;
use std::f64::consts::PI;

const FONT_REGULAR: &str = "/F1";
const FONT_BOLD: &str = "/F2";
const LABEL_SIZE: f32 = 7.5;
const VALUE_SIZE: f32 = 6.5;
/// Fracción del radio exterior que ocupa el agujero de una dona.
pub const DONUT_HOLE_RATIO: f32 = 0.58;
const NO_DATA: &str = "Sin datos";

pub struct ChartTheme {
    pub bg_color: Color,
    pub border_color: Color,
    pub grid_color: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
}

impl ChartTheme {
    pub fn light() -> Self {
        Self {
            bg_color: Color::rgb(0.98, 0.985, 0.99),
            border_color: Color::rgb(0.88, 0.91, 0.94),
            grid_color: Color::rgb(0.89, 0.91, 0.94),
            text_primary: Color::rgb(0.06, 0.09, 0.16),
            text_secondary: Color::rgb(0.39, 0.45, 0.55),
        }
    }

    pub fn dark() -> Self {
        Self {
            bg_color: Color::rgb(0.06, 0.09, 0.16),
            border_color: Color::rgb(0.12, 0.16, 0.23),
            grid_color: Color::rgb(0.12, 0.16, 0.23),
            text_primary: Color::rgb(0.97, 0.98, 0.99),
            text_secondary: Color::rgb(0.58, 0.64, 0.72),
        }
    }

    pub fn from_str(s: &str) -> Self {
        if s.eq_ignore_ascii_case("dark") {
            Self::dark()
        } else {
            Self::light()
        }
    }
}

/// Paleta por defecto (los 6 primeros colores se mantienen por compatibilidad).
pub fn default_color(index: usize) -> Color {
    const PALETTE: [&str; 10] = [
        "#0066FF", // Azul eléctrico
        "#10B981", // Esmeralda
        "#F59E0B", // Ámbar
        "#8B5CF6", // Púrpura
        "#EC4899", // Rosa
        "#06B6D4", // Cian
        "#EF4444", // Rojo
        "#84CC16", // Lima
        "#F97316", // Naranja
        "#6366F1", // Índigo
    ];
    Color::from_hex(PALETTE[index % PALETTE.len()])
}

/// Interpreta `#RGB`, `#RRGGBB` o `#RRGGBBAA`. Devuelve `None` si no es un color válido
/// (en lugar de caer silenciosamente en negro).
pub fn parse_color(value: &str) -> Option<Color> {
    let hex = value.trim().trim_start_matches('#');
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        3 => {
            let expanded: String = hex.chars().flat_map(|c| [c, c]).collect();
            Some(Color::from_hex(&expanded))
        }
        6 | 8 => Some(Color::from_hex(hex)),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Tipo de gráfico
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartKind {
    Bar,
    Line,
    Area,
    Pie,
    Donut,
}

impl ChartKind {
    /// `donut: true` convierte un `pie` en dona. Tipos desconocidos → barras (comportamiento previo).
    pub fn parse(chart_type: &str, donut: bool) -> Self {
        let t = chart_type.trim().to_ascii_lowercase().replace(['-', ' '], "_");
        let kind = match t.as_str() {
            "line" | "lines" | "spline" => ChartKind::Line,
            "area" | "areas" => ChartKind::Area,
            "pie" | "circle" => ChartKind::Pie,
            "donut" | "doughnut" | "ring" => ChartKind::Donut,
            _ => ChartKind::Bar, // bar, column, multi_bar, grouped_bar...
        };
        if donut && kind == ChartKind::Pie {
            ChartKind::Donut
        } else {
            kind
        }
    }

    pub fn is_circular(self) -> bool {
        matches!(self, ChartKind::Pie | ChartKind::Donut)
    }
}

// ---------------------------------------------------------------------------
// Normalización
// ---------------------------------------------------------------------------

/// Origen de un dato normalizado (útil para depurar y para las pruebas).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataSource {
    Values,
    Series,
}

#[derive(Debug, Clone)]
pub struct NormalizedSeries {
    pub name: String,
    /// Valores por categoría. Los no finitos se tratan como huecos.
    pub values: Vec<f64>,
    pub color: Color,
    /// Colores por punto (barras de una sola serie con `colors`, o `values` con color por elemento).
    pub point_colors: Option<Vec<Color>>,
    pub source: DataSource,
    /// `true` si el nombre fue generado automáticamente (p. ej. "Valores").
    pub auto_named: bool,
}

#[derive(Debug, Clone)]
pub struct NormalizedSlice {
    pub label: String,
    pub value: f64,
    pub color: Color,
    pub source: DataSource,
}

#[derive(Debug, Clone)]
pub struct NormalizedChart {
    pub kind: ChartKind,
    pub categories: Vec<String>,
    /// Series para gráficos cartesianos (vacío en `pie`/`donut`).
    pub series: Vec<NormalizedSeries>,
    /// Sectores para `pie`/`donut` (vacío en gráficos cartesianos).
    pub slices: Vec<NormalizedSlice>,
}

impl NormalizedChart {
    /// Número de posiciones en el eje X.
    pub fn point_count(&self) -> usize {
        let longest = self.series.iter().map(|s| s.values.len()).max().unwrap_or(0);
        longest.max(self.categories.len())
    }

    /// Suma de los valores positivos de los sectores (base de los porcentajes).
    pub fn slice_total(&self) -> f64 {
        self.slices.iter().map(|s| positive(s.value)).sum()
    }

    /// `true` si no hay ningún dato dibujable.
    pub fn is_empty(&self) -> bool {
        if self.kind.is_circular() {
            self.slices.is_empty()
        } else {
            !self.series.iter().any(|s| s.values.iter().any(|v| v.is_finite()))
        }
    }
}

/// Serie intermedia, antes de resolver colores y del tipo de gráfico.
struct RawSeries {
    name: Option<String>,
    values: Vec<f64>,
    color: Option<String>,
    point_labels: Option<Vec<Option<String>>>,
    point_colors: Option<Vec<Option<String>>>,
    source: DataSource,
    /// Proviene de una lista plana (números u objetos): cada elemento es un punto/sector propio.
    flat: bool,
}

/// Especificación completa de un gráfico (lo que llega del AST).
pub struct ChartSpec<'a> {
    pub chart_type: &'a str,
    pub title: Option<&'a str>,
    pub categories: Option<&'a [String]>,
    pub values: Option<&'a ChartValuesAst>,
    pub series: &'a [ChartSeriesAst],
    pub colors: Option<&'a [String]>,
    pub donut: bool,
    pub show_legend: bool,
    pub show_grid: bool,
    pub show_values: bool,
    pub theme: &'a str,
}

impl<'a> ChartSpec<'a> {
    pub fn kind(&self) -> ChartKind {
        ChartKind::parse(self.chart_type, self.donut)
    }

    pub fn normalize(&self) -> NormalizedChart {
        normalize_chart_data(self.kind(), self.categories, self.values, self.series, self.colors)
    }
}

fn raw_series_from_values(values: &ChartValuesAst) -> Vec<RawSeries> {
    match values {
        ChartValuesAst::Numbers(nums) if nums.is_empty() => Vec::new(),
        ChartValuesAst::Numbers(nums) => vec![RawSeries {
            name: None,
            values: nums.clone(),
            color: None,
            point_labels: None,
            point_colors: None,
            source: DataSource::Values,
            flat: true,
        }],
        ChartValuesAst::NestedNumbers(rows) => rows
            .iter()
            .enumerate()
            .map(|(i, row)| RawSeries {
                name: Some(format!("Serie {}", i + 1)),
                values: row.clone(),
                color: None,
                point_labels: None,
                point_colors: None,
                source: DataSource::Values,
                flat: false,
            })
            .collect(),
        ChartValuesAst::Items(items) if items.is_empty() => Vec::new(),
        ChartValuesAst::Items(items) => vec![RawSeries {
            name: None,
            values: items.iter().map(|it| it.value).collect(),
            color: None,
            point_labels: Some(items.iter().map(|it| it.label.clone()).collect()),
            point_colors: Some(items.iter().map(|it| it.color.clone()).collect()),
            source: DataSource::Values,
            flat: true,
        }],
    }
}

/// Convierte cualquier combinación de `values`/`series` en la estructura interna común.
pub fn normalize_chart_data(
    kind: ChartKind,
    categories: Option<&[String]>,
    values: Option<&ChartValuesAst>,
    series: &[ChartSeriesAst],
    colors: Option<&[String]>,
) -> NormalizedChart {
    let colors = colors.unwrap_or(&[]);
    let palette = |index: usize, explicit: Option<&str>| -> Color {
        explicit
            .and_then(parse_color)
            .or_else(|| colors.get(index).and_then(|c| parse_color(c)))
            .unwrap_or_else(|| default_color(index))
    };

    // 1. Series intermedias: primero las de `values`, luego las de `series`.
    let mut raws: Vec<RawSeries> = values.map(raw_series_from_values).unwrap_or_default();
    raws.extend(series.iter().map(|s| RawSeries {
        name: if s.name.trim().is_empty() { None } else { Some(s.name.clone()) },
        values: s.values.clone(),
        color: s.color.clone(),
        point_labels: None,
        point_colors: None,
        source: DataSource::Series,
        flat: false,
    }));

    // 2. Categorías: explícitas, o las etiquetas de los elementos de `values`.
    let mut cats: Vec<String> = categories.map(|c| c.to_vec()).unwrap_or_default();
    if cats.is_empty() {
        if let Some(labels) = raws.iter().find_map(|r| r.point_labels.as_ref()) {
            cats = labels.iter().map(|l| l.clone().unwrap_or_default()).collect();
        }
    }

    let mut chart = NormalizedChart { kind, categories: cats, series: Vec::new(), slices: Vec::new() };

    if kind.is_circular() {
        chart.slices = build_slices(&raws, &chart.categories, &palette);
        return chart;
    }

    let total_series = raws.len();
    for (i, raw) in raws.into_iter().enumerate() {
        let color = palette(i, raw.color.as_deref());
        let point_colors = match &raw.point_colors {
            Some(pc) if pc.iter().any(|c| c.as_deref().and_then(parse_color).is_some()) => Some(
                pc.iter().map(|c| c.as_deref().and_then(parse_color).unwrap_or(color)).collect(),
            ),
            _ if kind == ChartKind::Bar && total_series == 1 && raw.flat && colors.len() > 1 => Some(
                (0..raw.values.len())
                    .map(|j| parse_color(&colors[j % colors.len()]).unwrap_or_else(|| default_color(j)))
                    .collect(),
            ),
            _ => None,
        };
        let auto_named = raw.name.is_none();
        let name = raw.name.unwrap_or_else(|| {
            if raw.source == DataSource::Values { "Valores".to_string() } else { format!("Serie {}", i + 1) }
        });
        chart.series.push(NormalizedSeries {
            name,
            values: raw.values,
            color,
            point_colors,
            source: raw.source,
            auto_named,
        });
    }
    chart
}

fn build_slices(
    raws: &[RawSeries],
    categories: &[String],
    palette: &dyn Fn(usize, Option<&str>) -> Color,
) -> Vec<NormalizedSlice> {
    // (etiqueta, valor, color explícito, origen) — el color final depende del índice global.
    let mut pending: Vec<(String, f64, Option<String>, DataSource)> = Vec::new();
    let category_label = |j: usize| -> String {
        categories
            .get(j)
            .filter(|c| !c.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| format!("Elemento {}", j + 1))
    };

    // Agrupa las series no planas por origen para aplicar la regla de "series → sectores".
    let mut group: Vec<&RawSeries> = Vec::new();
    let flush = |group: &mut Vec<&RawSeries>, pending: &mut Vec<(String, f64, Option<String>, DataSource)>| {
        if group.is_empty() {
            return;
        }
        if group.len() == 1 && group[0].values.len() > 1 {
            // Una serie con varios valores: un sector por valor (colores de la paleta).
            for (j, v) in group[0].values.iter().enumerate() {
                pending.push((category_label(j), *v, None, group[0].source));
            }
        } else {
            for (k, s) in group.iter().enumerate() {
                let sum: f64 = s.values.iter().filter(|v| v.is_finite()).sum();
                let label = s.name.clone().unwrap_or_else(|| format!("Serie {}", k + 1));
                pending.push((label, sum, s.color.clone(), s.source));
            }
        }
        group.clear();
    };

    for raw in raws {
        if raw.flat {
            flush(&mut group, &mut pending);
            for (j, v) in raw.values.iter().enumerate() {
                let label = raw
                    .point_labels
                    .as_ref()
                    .and_then(|l| l.get(j).cloned().flatten())
                    .filter(|l| !l.trim().is_empty())
                    .unwrap_or_else(|| category_label(j));
                let color = raw.point_colors.as_ref().and_then(|c| c.get(j).cloned().flatten());
                pending.push((label, *v, color, raw.source));
            }
        } else {
            if group.last().map_or(false, |g| g.source != raw.source) {
                flush(&mut group, &mut pending);
            }
            group.push(raw);
        }
    }
    flush(&mut group, &mut pending);

    pending
        .into_iter()
        .enumerate()
        .map(|(k, (label, value, color, source))| NormalizedSlice {
            label,
            value: if value.is_finite() { value } else { 0.0 },
            color: palette(k, color.as_deref()),
            source,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Utilidades numéricas y geométricas (públicas para poder probarlas)
// ---------------------------------------------------------------------------

fn positive(v: f64) -> f64 {
    if v.is_finite() && v > 0.0 { v } else { 0.0 }
}

/// Porcentajes con el método del resto mayor: suman exactamente 100 (con `decimals` decimales).
/// Valores negativos, cero o no finitos cuentan como 0 %.
pub fn slice_percentages(values: &[f64], decimals: u32) -> Vec<f64> {
    let total: f64 = values.iter().map(|v| positive(*v)).sum();
    if total <= 0.0 {
        return vec![0.0; values.len()];
    }
    let scale = 10f64.powi(decimals as i32);
    let target = (100.0 * scale).round() as i64;
    let raw: Vec<f64> = values.iter().map(|v| positive(*v) / total * 100.0 * scale).collect();
    let mut units: Vec<i64> = raw.iter().map(|r| r.floor() as i64).collect();
    let mut remaining = target - units.iter().sum::<i64>();
    let mut order: Vec<usize> = (0..raw.len()).filter(|&i| raw[i] > 0.0).collect();
    order.sort_by(|&a, &b| {
        let fa = raw[a] - raw[a].floor();
        let fb = raw[b] - raw[b].floor();
        fb.partial_cmp(&fa).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut idx = 0;
    while remaining > 0 && !order.is_empty() {
        units[order[idx % order.len()]] += 1;
        remaining -= 1;
        idx += 1;
    }
    units.into_iter().map(|u| u as f64 / scale).collect()
}

/// Escala "agradable" de un eje: siempre incluye el cero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NiceScale {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

impl NiceScale {
    pub fn new(min_value: f64, max_value: f64, target_ticks: usize) -> Self {
        let mut lo = min_value.min(0.0);
        let mut hi = max_value.max(0.0);
        if !lo.is_finite() || !hi.is_finite() {
            lo = 0.0;
            hi = 1.0;
        }
        if (hi - lo).abs() < 1e-12 {
            hi = lo + 1.0;
        }
        let step = nice_number((hi - lo) / target_ticks.max(1) as f64);
        let min = (lo / step).floor() * step;
        let max = (hi / step).ceil() * step;
        Self { min, max, step }
    }

    pub fn ticks(&self) -> Vec<f64> {
        let count = ((self.max - self.min) / self.step).round() as usize;
        (0..=count).map(|i| clean_zero(self.min + i as f64 * self.step)).collect()
    }

    /// Fracción (0 = abajo, 1 = arriba) de un valor dentro de la escala.
    pub fn fraction(&self, v: f64) -> f64 {
        ((v - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }
}

fn nice_number(x: f64) -> f64 {
    if x <= 0.0 || !x.is_finite() {
        return 1.0;
    }
    let exp = x.log10().floor();
    let f = x / 10f64.powf(exp);
    let nf = if f < 1.5 {
        1.0
    } else if f < 3.0 {
        2.0
    } else if f < 7.0 {
        5.0
    } else {
        10.0
    };
    nf * 10f64.powf(exp)
}

fn clean_zero(v: f64) -> f64 {
    if v.abs() < 1e-9 { 0.0 } else { v }
}

/// Puntos del contorno de un sector anular (o circular si `r_inner == 0`), en coordenadas de
/// diseño (y hacia abajo). Los ángulos están en radianes; `-PI/2` es la posición de las 12.
pub fn annular_sector(cx: f32, cy: f32, r_inner: f32, r_outer: f32, a0: f64, a1: f64) -> Vec<(f32, f32)> {
    let sweep = a1 - a0;
    let segments = ((sweep.abs() / (PI / 90.0)).ceil() as usize).max(2); // pasos de 2°
    let at = |r: f32, a: f64| (cx + r * a.cos() as f32, cy + r * a.sin() as f32);
    let mut points = Vec::with_capacity(segments * 2 + 2);
    for i in 0..=segments {
        points.push(at(r_outer, a0 + sweep * i as f64 / segments as f64));
    }
    if r_inner > 0.0 {
        for i in (0..=segments).rev() {
            points.push(at(r_inner, a0 + sweep * i as f64 / segments as f64));
        }
    } else {
        points.push((cx, cy));
    }
    points
}

fn trim_decimals(s: String) -> String {
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" { "0".to_string() } else { s }
}

fn group_thousands(int_part: &str) -> String {
    let (sign, digits) = int_part.strip_prefix('-').map_or(("", int_part), |d| ("-", d));
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    format!("{sign}{out}")
}

/// Formato compacto para ejes y etiquetas de barras: `950`, `1.25k`, `3.4M`.
pub fn format_compact(v: f64) -> String {
    let a = v.abs();
    if a >= 1e9 {
        format!("{}B", trim_decimals(format!("{:.2}", v / 1e9)))
    } else if a >= 1e6 {
        format!("{}M", trim_decimals(format!("{:.2}", v / 1e6)))
    } else if a >= 1e3 {
        format!("{}k", trim_decimals(format!("{:.2}", v / 1e3)))
    } else {
        trim_decimals(format!("{:.2}", v))
    }
}

/// Formato completo para leyendas: `1,250`, `12.5`, `-3,400.75`.
pub fn format_full(v: f64) -> String {
    let s = trim_decimals(format!("{:.2}", v));
    match s.split_once('.') {
        Some((int, dec)) => format!("{}.{}", group_thousands(int), dec),
        None => group_thousands(&s),
    }
}

fn format_tick(v: f64, max_abs: f64) -> String {
    if max_abs >= 1e3 { format_compact(v) } else { trim_decimals(format!("{:.4}", v)) }
}

fn format_pct(p: f64) -> String {
    format!("{:.1}%", p)
}

/// Recorta un texto (con "...") para que no supere `max_w`.
fn fit_text(text: &str, size: f32, bold: bool, max_w: f32) -> String {
    if helvetica_width(text, size, bold) <= max_w {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate: String = chars.iter().collect::<String>() + "...";
        if helvetica_width(&candidate, size, bold) <= max_w {
            return candidate;
        }
    }
    String::new()
}

fn blend(bg: Color, fg: Color, alpha: f32) -> Color {
    Color::rgb(
        bg.r * (1.0 - alpha) + fg.r * alpha,
        bg.g * (1.0 - alpha) + fg.g * alpha,
        bg.b * (1.0 - alpha) + fg.b * alpha,
    )
}

fn contrast_text(c: Color) -> Color {
    let luminance = 0.299 * c.r + 0.587 * c.g + 0.114 * c.b;
    if luminance > 0.62 { Color::rgb(0.08, 0.1, 0.15) } else { Color::white() }
}

fn text_op(text: String, bold: bool, size: f32, x: f32, y: f32, color: Color) -> PdfOp {
    PdfOp::Text {
        text,
        font_ref: if bold { FONT_BOLD } else { FONT_REGULAR }.to_string(),
        size,
        x,
        y,
        color,
    }
}

#[derive(Debug, Clone, Copy)]
struct Frame {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

// ---------------------------------------------------------------------------
// Renderizado
// ---------------------------------------------------------------------------

pub struct ChartRenderer;

impl ChartRenderer {
    /// API histórica (solo `series`). Se conserva por compatibilidad; delega en [`Self::render_spec`].
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        chart_type: &str,
        title: Option<&str>,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        categories: Option<&[String]>,
        series: &[ChartSeriesAst],
        show_legend: bool,
        show_grid: bool,
        show_values: bool,
        theme_name: &str,
    ) -> (Vec<PdfOp>, Size) {
        let spec = ChartSpec {
            chart_type,
            title,
            categories,
            values: None,
            series,
            colors: None,
            donut: false,
            show_legend,
            show_grid,
            show_values,
            theme: theme_name,
        };
        Self::render_spec(&spec, x, y, w, h)
    }

    /// Dibuja un gráfico completo dentro del rectángulo `(x, y, w, h)`; nunca se sale de él.
    pub fn render_spec(spec: &ChartSpec, x: f32, y: f32, w: f32, h: f32) -> (Vec<PdfOp>, Size) {
        let theme = ChartTheme::from_str(spec.theme);
        let mut ops = Vec::new();
        let w = w.max(40.0);
        let h = h.max(40.0);

        ops.push(PdfOp::RectFill { rect: Rect::new(x, y, w, h), color: theme.bg_color });
        ops.push(PdfOp::RectStroke { rect: Rect::new(x, y, w, h), thickness: 1.0, color: theme.border_color });

        let title_h = match spec.title.map(str::trim).filter(|t| !t.is_empty()) {
            Some(t) => {
                ops.push(text_op(fit_text(t, 11.0, true, w - 24.0), true, 11.0, x + 12.0, y + 10.0, theme.text_primary));
                28.0
            }
            None => 10.0,
        };
        let body = Frame { x, y: y + title_h, w, h: (h - title_h).max(10.0) };

        let data = spec.normalize();
        if data.is_empty() {
            Self::draw_no_data(&mut ops, &theme, body);
            return (ops, Size::new(w, h));
        }

        match data.kind {
            ChartKind::Pie | ChartKind::Donut => Self::render_circular(&mut ops, &theme, &data, spec, body),
            ChartKind::Bar | ChartKind::Line | ChartKind::Area => {
                Self::render_cartesian(&mut ops, &theme, &data, spec, body)
            }
        }
        (ops, Size::new(w, h))
    }

    fn draw_no_data(ops: &mut Vec<PdfOp>, theme: &ChartTheme, body: Frame) {
        let tw = helvetica_width(NO_DATA, 9.0, false);
        ops.push(text_op(
            NO_DATA.to_string(),
            false,
            9.0,
            body.x + (body.w - tw) / 2.0,
            body.y + body.h / 2.0 - 6.0,
            theme.text_secondary,
        ));
    }

    /// Leyenda vertical; si no caben todas las entradas, la última indica cuántas faltan.
    fn draw_legend(ops: &mut Vec<PdfOp>, theme: &ChartTheme, entries: &[(String, Color)], area: Frame, center: bool) {
        const ITEM_H: f32 = 13.0;
        let capacity = ((area.h / ITEM_H).floor() as usize).max(1);
        let (shown, hidden) = if entries.len() > capacity {
            (capacity.saturating_sub(1), entries.len() - capacity.saturating_sub(1))
        } else {
            (entries.len(), 0)
        };
        let rows = shown + usize::from(hidden > 0);
        let mut iy = if center { area.y + ((area.h - rows as f32 * ITEM_H) / 2.0).max(0.0) } else { area.y };
        let text_w = (area.w - 12.0).max(8.0);
        for (label, color) in entries.iter().take(shown) {
            ops.push(PdfOp::RectFill { rect: Rect::new(area.x, iy + 1.0, 7.0, 7.0), color: *color });
            ops.push(text_op(fit_text(label, LABEL_SIZE, false, text_w), false, LABEL_SIZE, area.x + 11.0, iy, theme.text_primary));
            iy += ITEM_H;
        }
        if hidden > 0 {
            ops.push(text_op(format!("+{hidden} más"), false, LABEL_SIZE, area.x + 11.0, iy, theme.text_secondary));
        }
    }

    fn legend_width(entries: &[(String, Color)], body_w: f32, max_fraction: f32) -> f32 {
        let widest = entries.iter().map(|(l, _)| helvetica_width(l, LABEL_SIZE, false)).fold(0.0f32, f32::max);
        (widest + 24.0).clamp(60.0, (body_w * max_fraction).max(60.0))
    }

    fn render_cartesian(ops: &mut Vec<PdfOp>, theme: &ChartTheme, data: &NormalizedChart, spec: &ChartSpec, body: Frame) {
        let n = data.point_count().max(1);
        let finite = data.series.iter().flat_map(|s| s.values.iter().copied()).filter(|v| v.is_finite());
        let (min_v, max_v) = finite.fold((0.0f64, 0.0f64), |(lo, hi), v| (lo.min(v), hi.max(v)));
        let scale = NiceScale::new(min_v, max_v, 4);
        let max_abs = scale.min.abs().max(scale.max.abs());
        let ticks = scale.ticks();
        let tick_labels: Vec<String> = ticks.iter().map(|t| format_tick(*t, max_abs)).collect();

        // Leyenda: por categoría si una única serie tiene colores por punto; por serie en otro caso.
        let single = data.series.len() == 1;
        let entries: Vec<(String, Color)> = match data.series.first() {
            Some(s) if single && s.point_colors.is_some() => {
                let pc = s.point_colors.as_ref().unwrap();
                (0..s.values.len())
                    .map(|j| {
                        let label = data.categories.get(j).cloned().unwrap_or_else(|| format!("Elemento {}", j + 1));
                        (label, pc.get(j).copied().unwrap_or(s.color))
                    })
                    .collect()
            }
            Some(s) if single && s.auto_named => Vec::new(), // "Valores" no aporta información
            _ => data.series.iter().map(|s| (s.name.clone(), s.color)).collect(),
        };
        let show_legend = spec.show_legend && !entries.is_empty();
        let legend_w = if show_legend { Self::legend_width(&entries, body.w, 0.35) } else { 0.0 };

        let left_pad = tick_labels.iter().map(|l| helvetica_width(l, LABEL_SIZE, false)).fold(0.0f32, f32::max) + 14.0;
        let has_cats = !data.categories.is_empty();
        let top_pad = 12.0;
        let bottom_pad = if has_cats { 20.0 } else { 8.0 };
        let plot = Frame {
            x: body.x + left_pad,
            y: body.y + top_pad,
            w: (body.w - left_pad - legend_w - 12.0).max(20.0),
            h: (body.h - top_pad - bottom_pad - 4.0).max(20.0),
        };
        let y_of = |v: f64| plot.y + plot.h - scale.fraction(v) as f32 * plot.h;
        let zero_y = y_of(0.0);

        // Cuadrícula y escala Y
        for (t, label) in ticks.iter().zip(&tick_labels) {
            let ly = y_of(*t);
            if spec.show_grid {
                ops.push(PdfOp::Line { x1: plot.x, y1: ly, x2: plot.x + plot.w, y2: ly, thickness: 0.5, color: theme.grid_color, style: None });
            }
            let tw = helvetica_width(label, LABEL_SIZE, false);
            ops.push(text_op(label.clone(), false, LABEL_SIZE, plot.x - 6.0 - tw, ly - 3.8, theme.text_secondary));
        }
        ops.push(PdfOp::Line { x1: plot.x, y1: zero_y, x2: plot.x + plot.w, y2: zero_y, thickness: 0.8, color: theme.text_secondary, style: None });

        let slot_w = plot.w / n as f32;
        match data.kind {
            ChartKind::Bar => Self::draw_bars(ops, theme, data, spec, plot, slot_w, &y_of, zero_y),
            _ => Self::draw_lines(ops, theme, data, spec, plot, slot_w, &y_of, zero_y, data.kind == ChartKind::Area),
        }

        // Etiquetas de categorías (se omiten algunas si no caben)
        if has_cats {
            let widest = data.categories.iter().map(|c| helvetica_width(c, LABEL_SIZE, false)).fold(0.0f32, f32::max);
            let every = (((widest + 4.0) / slot_w).ceil() as usize).max(1);
            let max_w = slot_w * every as f32 - 2.0;
            for (j, cat) in data.categories.iter().enumerate().take(n) {
                if j % every != 0 {
                    continue;
                }
                let label = fit_text(cat, LABEL_SIZE, false, max_w);
                let tw = helvetica_width(&label, LABEL_SIZE, false);
                let cx = plot.x + (j as f32 + 0.5) * slot_w;
                let lx = (cx - tw / 2.0).max(body.x + 2.0).min(body.x + body.w - tw - 2.0);
                ops.push(text_op(label, false, LABEL_SIZE, lx, plot.y + plot.h + 5.0, theme.text_secondary));
            }
        }

        if show_legend {
            let area = Frame { x: body.x + body.w - legend_w, y: plot.y, w: legend_w - 6.0, h: plot.h };
            Self::draw_legend(ops, theme, &entries, area, false);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_bars(
        ops: &mut Vec<PdfOp>,
        theme: &ChartTheme,
        data: &NormalizedChart,
        spec: &ChartSpec,
        plot: Frame,
        slot_w: f32,
        y_of: &dyn Fn(f64) -> f32,
        zero_y: f32,
    ) {
        let ns = data.series.len().max(1);
        let group_pad = slot_w * if ns == 1 { 0.2 } else { 0.12 };
        let bar_slot = (slot_w - group_pad * 2.0) / ns as f32;
        let bar_w = if bar_slot > 2.0 { bar_slot * 0.88 } else { bar_slot };
        for j in 0..data.point_count() {
            for (si, s) in data.series.iter().enumerate() {
                let Some(v) = s.values.get(j).copied().filter(|v| v.is_finite()) else { continue };
                let bx = plot.x + j as f32 * slot_w + group_pad + si as f32 * bar_slot + (bar_slot - bar_w) / 2.0;
                let vy = y_of(v);
                let top = vy.min(zero_y);
                let height = (vy - zero_y).abs();
                let color = s.point_colors.as_ref().and_then(|pc| pc.get(j).copied()).unwrap_or(s.color);
                if height > 0.0 {
                    ops.push(PdfOp::RectFill { rect: Rect::new(bx, top, bar_w, height), color });
                }
                if spec.show_values {
                    let label = format_compact(v);
                    let tw = helvetica_width(&label, VALUE_SIZE, false);
                    if tw <= bar_slot + 2.0 || (ns == 1 && tw <= slot_w - 2.0) {
                        let ly = if v >= 0.0 { top - VALUE_SIZE - 2.0 } else { top + height + 1.5 };
                        ops.push(text_op(label, false, VALUE_SIZE, bx + (bar_w - tw) / 2.0, ly.max(plot.y - 10.0), theme.text_primary));
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_lines(
        ops: &mut Vec<PdfOp>,
        theme: &ChartTheme,
        data: &NormalizedChart,
        spec: &ChartSpec,
        plot: Frame,
        slot_w: f32,
        y_of: &dyn Fn(f64) -> f32,
        zero_y: f32,
        is_area: bool,
    ) {
        let px = |j: usize| plot.x + (j as f32 + 0.5) * slot_w;
        // Tramos de puntos consecutivos válidos (los huecos cortan la línea).
        let runs = |s: &NormalizedSeries| -> Vec<Vec<(f32, f32, f64)>> {
            let mut out = Vec::new();
            let mut cur = Vec::new();
            for (j, v) in s.values.iter().enumerate() {
                if v.is_finite() {
                    cur.push((px(j), y_of(*v), *v));
                } else if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            if !cur.is_empty() {
                out.push(cur);
            }
            out
        };

        if is_area {
            for s in &data.series {
                let fill = blend(theme.bg_color, s.color, 0.25);
                for run in runs(s).into_iter().filter(|r| r.len() > 1) {
                    let mut poly = vec![(run[0].0, zero_y)];
                    poly.extend(run.iter().map(|p| (p.0, p.1)));
                    poly.push((run[run.len() - 1].0, zero_y));
                    ops.push(PdfOp::PolygonFill { points: poly, color: fill });
                }
            }
        }

        let marker_r = (slot_w / 4.0).clamp(1.2, 2.8);
        for s in &data.series {
            for run in runs(s) {
                for pair in run.windows(2) {
                    ops.push(PdfOp::Line { x1: pair[0].0, y1: pair[0].1, x2: pair[1].0, y2: pair[1].1, thickness: 1.8, color: s.color, style: None });
                }
                for &(x, y, v) in &run {
                    ops.push(PdfOp::CircleFill { cx: x, cy: y, r: marker_r, color: s.color });
                    ops.push(PdfOp::CircleFill { cx: x, cy: y, r: marker_r * 0.45, color: theme.bg_color });
                    if spec.show_values {
                        let label = format_compact(v);
                        let tw = helvetica_width(&label, VALUE_SIZE, false);
                        if tw <= slot_w + 2.0 {
                            let ly = if v >= 0.0 { y - VALUE_SIZE - 4.0 } else { y + 4.0 };
                            ops.push(text_op(label, false, VALUE_SIZE, x - tw / 2.0, ly.max(plot.y - 10.0), theme.text_primary));
                        }
                    }
                }
            }
        }
    }

    fn render_circular(ops: &mut Vec<PdfOp>, theme: &ChartTheme, data: &NormalizedChart, spec: &ChartSpec, body: Frame) {
        let values: Vec<f64> = data.slices.iter().map(|s| s.value).collect();
        let pcts = slice_percentages(&values, 1);
        let total = data.slice_total();

        let entries: Vec<(String, Color)> = data
            .slices
            .iter()
            .zip(&pcts)
            .map(|(s, p)| {
                let text = if spec.show_values {
                    format!("{}: {} ({})", s.label, format_full(s.value), format_pct(*p))
                } else {
                    format!("{} ({})", s.label, format_pct(*p))
                };
                (text, s.color)
            })
            .collect();
        let legend_w = if spec.show_legend { Self::legend_width(&entries, body.w, 0.5) } else { 0.0 };

        let plot = Frame { x: body.x + 8.0, y: body.y + 2.0, w: (body.w - legend_w - 16.0).max(16.0), h: (body.h - 10.0).max(16.0) };
        let r_out = (plot.w.min(plot.h) / 2.0).max(6.0);
        let r_in = if data.kind == ChartKind::Donut { r_out * DONUT_HOLE_RATIO } else { 0.0 };
        let cx = plot.x + plot.w / 2.0;
        let cy = plot.y + plot.h / 2.0;

        if total <= 0.0 {
            ops.push(PdfOp::CircleStroke { cx, cy, r: r_out, thickness: 1.0, color: theme.grid_color });
            if r_in > 0.0 {
                ops.push(PdfOp::CircleStroke { cx, cy, r: r_in, thickness: 1.0, color: theme.grid_color });
            }
            let tw = helvetica_width(NO_DATA, 8.0, false);
            ops.push(text_op(NO_DATA.to_string(), false, 8.0, cx - tw / 2.0, cy - 4.0, theme.text_secondary));
        } else {
            let visible = data.slices.iter().filter(|s| positive(s.value) > 0.0).count();
            let mut angle = -PI / 2.0;
            let mut boundaries = Vec::new();
            let mut labels = Vec::new();
            for (slice, pct) in data.slices.iter().zip(&pcts) {
                let v = positive(slice.value);
                if v <= 0.0 {
                    continue;
                }
                let sweep = if visible == 1 { 2.0 * PI } else { v / total * 2.0 * PI };
                ops.push(PdfOp::PolygonFill { points: annular_sector(cx, cy, r_in, r_out, angle, angle + sweep), color: slice.color });
                boundaries.push(angle);
                labels.push((angle + sweep / 2.0, sweep, *pct, slice.color));
                angle += sweep;
            }
            if visible > 1 {
                for a in boundaries {
                    let (c, s) = (a.cos() as f32, a.sin() as f32);
                    ops.push(PdfOp::Line {
                        x1: cx + r_in * c,
                        y1: cy + r_in * s,
                        x2: cx + (r_out + 0.5) * c,
                        y2: cy + (r_out + 0.5) * s,
                        thickness: 1.2,
                        color: theme.bg_color,
                        style: None,
                    });
                }
            }

            // Porcentaje dentro de cada sector con espacio suficiente.
            let ring = r_out - r_in;
            if spec.show_values && ring >= 14.0 {
                let label_r = if r_in > 0.0 { (r_in + r_out) / 2.0 } else { r_out * 0.62 };
                for (mid, sweep, pct, color) in labels {
                    let text = format_pct(pct);
                    let tw = helvetica_width(&text, 7.0, true);
                    let chord = 2.0 * label_r * (sweep / 2.0).sin().abs() as f32;
                    if sweep >= 0.35 && chord >= tw + 2.0 {
                        let lx = cx + label_r * mid.cos() as f32 - tw / 2.0;
                        let ly = cy + label_r * mid.sin() as f32 - 3.5;
                        ops.push(text_op(text, true, 7.0, lx, ly, contrast_text(color)));
                    }
                }
            }

            // Total en el centro de la dona.
            if data.kind == ChartKind::Donut && spec.show_values && r_in >= 18.0 {
                let size = (r_in * 0.42).clamp(8.0, 16.0);
                let text = fit_text(&format_compact(total), size, true, r_in * 1.6);
                let tw = helvetica_width(&text, size, true);
                ops.push(text_op(text, true, size, cx - tw / 2.0, cy - size * 0.75, theme.text_primary));
                let caption = "Total";
                let cw = helvetica_width(caption, 6.5, false);
                ops.push(text_op(caption.to_string(), false, 6.5, cx - cw / 2.0, cy + size * 0.45, theme.text_secondary));
            }
        }

        if spec.show_legend {
            let area = Frame { x: body.x + body.w - legend_w, y: body.y, w: legend_w - 6.0, h: body.h - 6.0 };
            Self::draw_legend(ops, theme, &entries, area, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::ChartValueItemAst;

    fn series(name: &str, values: &[f64]) -> ChartSeriesAst {
        ChartSeriesAst { name: name.into(), values: values.to_vec(), color: None }
    }

    #[test]
    fn porcentajes_suman_cien() {
        let p = slice_percentages(&[1.0, 1.0, 1.0], 1);
        let sum: f64 = p.iter().sum();
        assert!((sum - 100.0).abs() < 1e-9, "suma: {sum}");
        assert_eq!(p, vec![33.4, 33.3, 33.3]);
        assert_eq!(slice_percentages(&[0.0, 0.0], 1), vec![0.0, 0.0]);
        assert_eq!(slice_percentages(&[5.0, 0.0, -2.0], 1), vec![100.0, 0.0, 0.0]);
    }

    #[test]
    fn escala_incluye_negativos_y_cero() {
        let s = NiceScale::new(-35.0, 120.0, 4);
        assert!(s.min <= -35.0 && s.max >= 120.0);
        assert_eq!(s.fraction(s.min), 0.0);
        let s = NiceScale::new(0.0, 0.0, 4);
        assert!(s.max > s.min);
    }

    #[test]
    fn sector_anular_respeta_radios() {
        let pts = annular_sector(100.0, 100.0, 30.0, 60.0, -PI / 2.0, 0.0);
        for (x, y) in pts {
            let d = ((x - 100.0).powi(2) + (y - 100.0).powi(2)).sqrt();
            assert!((d - 30.0).abs() < 0.01 || (d - 60.0).abs() < 0.01, "distancia {d}");
        }
    }

    #[test]
    fn values_planos_en_dona_son_sectores() {
        let vals = ChartValuesAst::Numbers(vec![45.0, 30.0, 25.0]);
        let cats = vec!["A".to_string(), "B".to_string(), "C".to_string()];
        let n = normalize_chart_data(ChartKind::Donut, Some(&cats), Some(&vals), &[], None);
        assert_eq!(n.slices.len(), 3);
        assert_eq!(n.slices[1].label, "B");
        assert_eq!(n.slice_total(), 100.0);
    }

    #[test]
    fn ambas_propiedades_no_pierden_datos() {
        let vals = ChartValuesAst::Numbers(vec![1.0, 2.0]);
        let s = [series("Extra", &[3.0, 4.0])];
        let bar = normalize_chart_data(ChartKind::Bar, None, Some(&vals), &s, None);
        assert_eq!(bar.series.len(), 2);
        assert_eq!(bar.series[0].source, DataSource::Values);
        assert_eq!(bar.series[1].name, "Extra");
        let pie = normalize_chart_data(ChartKind::Pie, None, Some(&vals), &s, None);
        // 2 sectores de `values` + 1 sector (una serie con varios valores → un sector por valor)
        assert_eq!(pie.slices.len(), 4);
        assert_eq!(pie.slice_total(), 10.0);
    }

    #[test]
    fn items_aportan_etiquetas_y_colores() {
        let vals = ChartValuesAst::Items(vec![
            ChartValueItemAst { label: Some("Norte".into()), value: 10.0, color: Some("#FF0000".into()) },
            ChartValueItemAst { label: Some("Sur".into()), value: 20.0, color: None },
        ]);
        let n = normalize_chart_data(ChartKind::Bar, None, Some(&vals), &[], None);
        assert_eq!(n.categories, vec!["Norte", "Sur"]);
        let pc = n.series[0].point_colors.as_ref().unwrap();
        assert_eq!(pc[0], Color::from_hex("#FF0000"));
    }

    #[test]
    fn series_de_un_valor_en_pie() {
        let s = [series("Cloud", &[45.0]), series("Soporte", &[30.0])];
        let n = normalize_chart_data(ChartKind::Pie, None, None, &s, None);
        assert_eq!(n.slices.len(), 2);
        assert_eq!(n.slices[0].label, "Cloud");
    }

    #[test]
    fn formatos_numericos() {
        assert_eq!(format_compact(1250.0), "1.25k");
        assert_eq!(format_compact(950.0), "950");
        assert_eq!(format_full(1234567.5), "1,234,567.5");
        assert_eq!(format_full(-3400.0), "-3,400");
    }
}
