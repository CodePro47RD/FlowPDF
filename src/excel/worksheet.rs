use rust_xlsxwriter::{Format, Worksheet, XlsxError};
use crate::excel::ast::{ExcelCellAst, ExcelProtectionAst, ExcelRowAst};
use crate::excel::cell::{parse_cell_address, CellValue};
use crate::excel::style::build_format_from_ast;

/// Escribe una celda fuertemente tipada en la hoja de Excel.
pub fn write_typed_cell(
    worksheet: &mut Worksheet,
    row: u32,
    col: u16,
    value: &CellValue,
    format: Option<&Format>,
) -> Result<(), XlsxError> {
    match value {
        CellValue::Text(text) => {
            if let Some(fmt) = format {
                worksheet.write_string_with_format(row, col, text, fmt)?;
            } else {
                worksheet.write_string(row, col, text)?;
            }
        }
        CellValue::Number(num) => {
            if let Some(fmt) = format {
                worksheet.write_number_with_format(row, col, *num, fmt)?;
            } else {
                worksheet.write_number(row, col, *num)?;
            }
        }
        CellValue::Integer(int_val) => {
            let num = *int_val as f64;
            if let Some(fmt) = format {
                worksheet.write_number_with_format(row, col, num, fmt)?;
            } else {
                worksheet.write_number(row, col, num)?;
            }
        }
        CellValue::Boolean(b) => {
            if let Some(fmt) = format {
                worksheet.write_boolean_with_format(row, col, *b, fmt)?;
            } else {
                worksheet.write_boolean(row, col, *b)?;
            }
        }
        CellValue::Date(date_str) => {
            // Si tiene formato de texto de fecha, lo escribe con formato de fecha si se proveyó
            if let Some(fmt) = format {
                worksheet.write_string_with_format(row, col, date_str, fmt)?;
            } else {
                worksheet.write_string(row, col, date_str)?;
            }
        }
        CellValue::Formula { formula, cached_result } => {
            let clean_formula = formula.trim().trim_start_matches('=');
            if let Some(fmt) = format {
                worksheet.write_formula_with_format(row, col, clean_formula, fmt)?;
            } else {
                worksheet.write_formula(row, col, clean_formula)?;
            }
            if let Some(res) = cached_result {
                let res_str = match res.as_ref() {
                    CellValue::Text(s) => s.clone(),
                    CellValue::Number(n) => n.to_string(),
                    CellValue::Integer(i) => i.to_string(),
                    CellValue::Boolean(b) => b.to_string(),
                    _ => String::new(),
                };
                if !res_str.is_empty() {
                    worksheet.set_formula_result(row, col, &res_str);
                }
            }
        }
        CellValue::Empty => {
            if let Some(fmt) = format {
                worksheet.write_blank(row, col, fmt)?;
            }
        }
    }
    Ok(())
}

/// Aplica la configuración de una celda del AST a la hoja.
pub fn apply_cell_ast(
    worksheet: &mut Worksheet,
    cell: &ExcelCellAst,
    default_row: Option<u32>,
    default_col: Option<u16>,
) -> Result<(), XlsxError> {
    let (row, col) = if let Some(addr) = &cell.address {
        parse_cell_address(addr).unwrap_or((default_row.unwrap_or(0), default_col.unwrap_or(0)))
    } else {
        (cell.row.or(default_row).unwrap_or(0), cell.col.or(default_col).unwrap_or(0))
    };

    let fmt = cell.style.as_ref().map(build_format_from_ast);

    if let Some(formula_str) = &cell.formula {
        let clean_formula = formula_str.trim().trim_start_matches('=');
        if let Some(f) = &fmt {
            worksheet.write_formula_with_format(row, col, clean_formula, f)?;
        } else {
            worksheet.write_formula(row, col, clean_formula)?;
        }
        if let Some(cache_val) = &cell.cached_result {
            let res_str = match cache_val {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Number(n) => n.to_string(),
                serde_json::Value::Bool(b) => b.to_string(),
                _ => cache_val.to_string(),
            };
            worksheet.set_formula_result(row, col, &res_str);
        }
    } else if let Some(val) = &cell.value {
        let typed = CellValue::from_json(val);
        write_typed_cell(worksheet, row, col, &typed, fmt.as_ref())?;
    } else if let Some(f) = &fmt {
        worksheet.write_blank(row, col, f)?;
    }

    Ok(())
}

/// Aplica una fila del AST a la hoja.
pub fn apply_row_ast(worksheet: &mut Worksheet, row_ast: &ExcelRowAst) -> Result<(), XlsxError> {
    let row_idx = row_ast.index;

    if let Some(h) = row_ast.height {
        worksheet.set_row_height(row_idx, h)?;
    }
    if row_ast.hidden.unwrap_or(false) {
        worksheet.set_row_hidden(row_idx)?;
    }

    for (c_idx, cell) in row_ast.cells.iter().enumerate() {
        apply_cell_ast(worksheet, cell, Some(row_idx), Some(c_idx as u16))?;
    }

    Ok(())
}

/// Aplica la protección de hoja si está configurada.
pub fn apply_sheet_protection(worksheet: &mut Worksheet, protection: &ExcelProtectionAst) {
    if !protection.enabled {
        return;
    }
    if let Some(pass) = &protection.password {
        worksheet.protect_with_password(pass);
    } else {
        worksheet.protect();
    }
}
