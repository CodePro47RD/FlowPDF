use rust_xlsxwriter::{Table, TableColumn, TableFunction, TableStyle};
use crate::excel::ast::ExcelTableAst;

/// Mapea el nombre de estilo textual (ej. "Medium9", "Light1", "Dark11") a `TableStyle`.
pub fn parse_table_style(style_str: &str) -> TableStyle {
    match style_str.to_lowercase().as_str() {
        "none" => TableStyle::None,
        "light1" => TableStyle::Light1,
        "light2" => TableStyle::Light2,
        "light3" => TableStyle::Light3,
        "light4" => TableStyle::Light4,
        "light5" => TableStyle::Light5,
        "light6" => TableStyle::Light6,
        "light7" => TableStyle::Light7,
        "light8" => TableStyle::Light8,
        "light9" => TableStyle::Light9,
        "light10" => TableStyle::Light10,
        "light11" => TableStyle::Light11,
        "light12" => TableStyle::Light12,
        "light13" => TableStyle::Light13,
        "light14" => TableStyle::Light14,
        "light15" => TableStyle::Light15,
        "light16" => TableStyle::Light16,
        "light17" => TableStyle::Light17,
        "light18" => TableStyle::Light18,
        "light19" => TableStyle::Light19,
        "light20" => TableStyle::Light20,
        "light21" => TableStyle::Light21,

        "medium1" => TableStyle::Medium1,
        "medium2" => TableStyle::Medium2,
        "medium3" => TableStyle::Medium3,
        "medium4" => TableStyle::Medium4,
        "medium5" => TableStyle::Medium5,
        "medium6" => TableStyle::Medium6,
        "medium7" => TableStyle::Medium7,
        "medium8" => TableStyle::Medium8,
        "medium9" => TableStyle::Medium9,
        "medium10" => TableStyle::Medium10,
        "medium11" => TableStyle::Medium11,
        "medium12" => TableStyle::Medium12,
        "medium13" => TableStyle::Medium13,
        "medium14" => TableStyle::Medium14,
        "medium15" => TableStyle::Medium15,
        "medium16" => TableStyle::Medium16,
        "medium17" => TableStyle::Medium17,
        "medium18" => TableStyle::Medium18,
        "medium19" => TableStyle::Medium19,
        "medium20" => TableStyle::Medium20,
        "medium21" => TableStyle::Medium21,
        "medium22" => TableStyle::Medium22,
        "medium23" => TableStyle::Medium23,
        "medium24" => TableStyle::Medium24,
        "medium25" => TableStyle::Medium25,
        "medium26" => TableStyle::Medium26,
        "medium27" => TableStyle::Medium27,
        "medium28" => TableStyle::Medium28,

        "dark1" => TableStyle::Dark1,
        "dark2" => TableStyle::Dark2,
        "dark3" => TableStyle::Dark3,
        "dark4" => TableStyle::Dark4,
        "dark5" => TableStyle::Dark5,
        "dark6" => TableStyle::Dark6,
        "dark7" => TableStyle::Dark7,
        "dark8" => TableStyle::Dark8,
        "dark9" => TableStyle::Dark9,
        "dark10" => TableStyle::Dark10,
        "dark11" => TableStyle::Dark11,

        // Alias comunes amigables
        "blue" | "default" => TableStyle::Medium9,
        "emerald" | "green" => TableStyle::Medium10,
        "amber" | "orange" => TableStyle::Medium11,
        "purple" => TableStyle::Medium12,
        "red" => TableStyle::Medium13,
        "dark" => TableStyle::Dark1,
        "light" => TableStyle::Light1,

        _ => TableStyle::Medium9,
    }
}

pub fn parse_table_function(func_str: &str) -> TableFunction {
    match func_str.to_lowercase().as_str() {
        "average" | "avg" => TableFunction::Average,
        "count" => TableFunction::Count,
        "countnums" | "countnumbers" => TableFunction::CountNumbers,
        "max" => TableFunction::Max,
        "min" => TableFunction::Min,
        "sum" => TableFunction::Sum,
        "stddev" => TableFunction::StdDev,
        "var" => TableFunction::Var,
        _ => TableFunction::None,
    }
}

/// Construye una `Table` nativa de `rust_xlsxwriter` a partir del AST.
pub fn build_table_from_ast(ast: &ExcelTableAst) -> Table {
    let mut table = Table::new();

    if let Some(name) = &ast.name {
        table = table.set_name(name);
    }

    table = table.set_style(parse_table_style(&ast.style));
    table = table.set_autofilter(ast.autofilter);
    table = table.set_total_row(ast.totals_row);

    if !ast.columns.is_empty() {
        let cols: Vec<TableColumn> = ast
            .columns
            .iter()
            .map(|c| {
                let mut col = TableColumn::new().set_header(&c.name);
                if let Some(tf) = &c.total_function {
                    col = col.set_total_function(parse_table_function(tf));
                }
                col
            })
            .collect();
        table = table.set_columns(&cols);
    }

    table
}
