use rust_xlsxwriter::{Chart, ChartLegendPosition, ChartType};
use crate::excel::ast::ExcelChartAst;
use crate::excel::cell::parse_range_address;

/// Mapea el tipo de gráfico textual a `ChartType` de `rust_xlsxwriter`.
pub fn parse_chart_type(type_str: &str) -> ChartType {
    match type_str.to_lowercase().as_str() {
        "area" => ChartType::Area,
        "area_stacked" => ChartType::AreaStacked,
        "area_percent_stacked" => ChartType::AreaPercentStacked,
        "bar" => ChartType::Bar,
        "bar_stacked" => ChartType::BarStacked,
        "bar_percent_stacked" => ChartType::BarPercentStacked,
        "column" => ChartType::Column,
        "column_stacked" => ChartType::ColumnStacked,
        "column_percent_stacked" => ChartType::ColumnPercentStacked,
        "doughnut" | "donut" => ChartType::Doughnut,
        "line" => ChartType::Line,
        "line_stacked" => ChartType::LineStacked,
        "line_percent_stacked" => ChartType::LinePercentStacked,
        "pie" => ChartType::Pie,
        "radar" => ChartType::Radar,
        "scatter" => ChartType::Scatter,
        _ => ChartType::Column,
    }
}

/// Construye un `Chart` nativo de `rust_xlsxwriter` a partir del AST.
pub fn build_chart_from_ast(ast: &ExcelChartAst, default_sheet_name: &str) -> Chart {
    let mut chart = Chart::new(parse_chart_type(&ast.chart_type));

    if let Some(t) = &ast.title {
        chart.title().set_name(t);
    }
    if let Some(x_title) = &ast.x_axis {
        chart.x_axis().set_name(x_title);
    }
    if let Some(y_title) = &ast.y_axis {
        chart.y_axis().set_name(y_title);
    }

    chart.set_width(ast.size.width);
    chart.set_height(ast.size.height);

    if let Some(st) = ast.style {
        chart.set_style(st);
    }

    if let Some(show_leg) = ast.show_legend {
        if !show_leg {
            chart.legend().set_hidden();
        } else {
            chart.legend().set_position(ChartLegendPosition::Right);
        }
    }

    // Configurar cada serie de datos
    for s_ast in &ast.series {
        let series = chart.add_series();
        let target_sheet = s_ast.sheet.as_deref().unwrap_or(default_sheet_name);

        // Nombre de la serie (explícito o tomado de una celda)
        if let Some(name) = &s_ast.name {
            series.set_name(name);
        } else if let Some(nr) = &s_ast.name_range {
            let n_sheet = nr.sheet.as_deref().unwrap_or(default_sheet_name);
            if let Some((r1, c1, _, _)) = parse_range_address(&nr.range) {
                series.set_name((n_sheet, r1, c1));
            } else {
                let full_ref = if nr.range.contains('!') {
                    nr.range.clone()
                } else {
                    format!("{}!{}", n_sheet, nr.range)
                };
                series.set_name(&full_ref);
            }
        }

        // Categorías (eje X o etiquetas del pastel/dona)
        if let Some(cats) = &ast.categories {
            let c_sheet = cats.sheet.as_deref().unwrap_or(default_sheet_name);
            if let Some((r1, c1, r2, c2)) = parse_range_address(&cats.range) {
                series.set_categories((c_sheet, r1, c1, r2, c2));
            } else {
                let full_ref = if cats.range.contains('!') {
                    cats.range.clone()
                } else {
                    format!("{}!{}", c_sheet, cats.range)
                };
                series.set_categories(&full_ref);
            }
        }

        // Valores de la serie (eje Y o porciones)
        if let Some((r1, c1, r2, c2)) = parse_range_address(&s_ast.range) {
            series.set_values((target_sheet, r1, c1, r2, c2));
        } else {
            let full_ref = if s_ast.range.contains('!') {
                s_ast.range.clone()
            } else {
                format!("{}!{}", target_sheet, s_ast.range)
            };
            series.set_values(&full_ref);
        }

        if s_ast.secondary_axis.unwrap_or(false) {
            series.set_secondary_axis(true);
        }
    }

    chart
}
