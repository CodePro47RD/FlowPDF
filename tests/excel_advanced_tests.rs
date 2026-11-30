use flowpdf::excel::*;
use flowpdf::c_abi::*;
use rust_xlsxwriter::Format;
use std::ffi::CString;

#[test]
fn test_excel_fluent_workbook_multi_sheet() {
    let mut wb = Workbook::new();

    // Test unique sheet names
    let name1 = wb.unique_sheet_name("Ventas");
    assert_eq!(name1, "Ventas");
    wb.add_worksheet(Some(&name1)).unwrap();

    let name2 = wb.unique_sheet_name("Ventas");
    assert_eq!(name2, "Ventas (2)");
    wb.add_worksheet(Some(&name2)).unwrap();

    let name3 = wb.unique_sheet_name("Ventas");
    assert_eq!(name3, "Ventas (3)");
    wb.add_worksheet(Some(&name3)).unwrap();

    // Long name truncation (> 31 chars)
    let long_name = "Esta es una hoja con un nombre larguisimo que supera el limite de 31 caracteres";
    let trunc_name = wb.unique_sheet_name(long_name);
    assert!(trunc_name.len() <= 31);

    // Invalid character replacement
    let invalid_chars = "Ventas: 2026/01 [Final]?";
    let cleaned_name = wb.unique_sheet_name(invalid_chars);
    assert!(!cleaned_name.contains(':'));
    assert!(!cleaned_name.contains('/'));
    assert!(!cleaned_name.contains('['));
    assert!(!cleaned_name.contains(']'));
    assert!(!cleaned_name.contains('?'));
}

#[test]
fn test_excel_typed_cells_and_formats() {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet(Some("Datos Tipados")).unwrap();

    let num_fmt = Format::new().set_num_format("#,##0.00");
    let dop_fmt = Format::new().set_num_format("DOP #,##0.00");
    let pct_fmt = Format::new().set_num_format("0.0%");

    // Text cell
    write_typed_cell(ws, 0, 0, &CellValue::Text("Descripción".into()), None).unwrap();
    // Number cell
    write_typed_cell(ws, 0, 1, &CellValue::Number(1234.56), Some(&num_fmt)).unwrap();
    // Currency custom format
    write_typed_cell(ws, 0, 2, &CellValue::Number(9876.50), Some(&dop_fmt)).unwrap();
    // Integer cell
    write_typed_cell(ws, 0, 3, &CellValue::Integer(42), None).unwrap();
    // Boolean cell
    write_typed_cell(ws, 0, 4, &CellValue::Boolean(true), None).unwrap();
    // Percentage format
    write_typed_cell(ws, 0, 5, &CellValue::Number(0.18), Some(&pct_fmt)).unwrap();
    // Formula with cached result
    write_typed_cell(ws, 1, 1, &CellValue::Formula {
        formula: "SUM(B1:C1)".into(),
        cached_result: Some(Box::new(CellValue::Number(11111.06))),
    }, Some(&num_fmt)).unwrap();

    let bytes = wb.save_to_buffer().expect("Save workbook to buffer");
    assert!(bytes.len() > 100, "XLSX file must have substantial content");
    // XLSX is a ZIP archive starting with PK\x03\x04
    assert_eq!(&bytes[0..4], b"PK\x03\x04", "Valid XLSX must be a ZIP archive");
}

#[test]
fn test_excel_cell_address_parsing() {
    assert_eq!(parse_cell_address("A1"), Some((0, 0)));
    assert_eq!(parse_cell_address("B5"), Some((4, 1)));
    assert_eq!(parse_cell_address("Z100"), Some((99, 25)));
    assert_eq!(parse_cell_address("AA1"), Some((0, 26)));
    assert_eq!(parse_cell_address("invalid"), None);

    assert_eq!(row_col_to_cell(0, 0), "A1");
    assert_eq!(row_col_to_cell(4, 1), "B5");
    assert_eq!(row_col_to_cell(99, 25), "Z100");
    assert_eq!(row_col_to_cell(0, 26), "AA1");

    assert_eq!(parse_range_address("A1:C10"), Some((0, 0, 9, 2)));
    assert_eq!(parse_range_address("B2:D5"), Some((1, 1, 4, 3)));
}

#[test]
fn test_excel_native_table() {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet(Some("Inventario")).unwrap();

    // Headers
    ws.write(0, 0, "Producto").unwrap();
    ws.write(0, 1, "Categoría").unwrap();
    ws.write(0, 2, "Cantidad").unwrap();
    ws.write(0, 3, "Precio").unwrap();

    // Rows
    ws.write(1, 0, "Laptop Dell").unwrap();
    ws.write(1, 1, "Tecnología").unwrap();
    ws.write(1, 2, 5).unwrap();
    ws.write(1, 3, 1200.0).unwrap();

    ws.write(2, 0, "Mouse Logitech").unwrap();
    ws.write(2, 1, "Tecnología").unwrap();
    ws.write(2, 2, 25).unwrap();
    ws.write(2, 3, 35.0).unwrap();

    // Table definition
    let table_ast = ExcelTableAst {
        name: Some("TablaInventario".into()),
        range: "A1:D3".into(),
        style: "Medium9".into(),
        autofilter: true,
        totals_row: true,
        columns: vec![
            ExcelTableColumnAst { name: "Producto".into(), total_function: None, formula: None },
            ExcelTableColumnAst { name: "Categoría".into(), total_function: None, formula: None },
            ExcelTableColumnAst { name: "Cantidad".into(), total_function: Some("sum".into()), formula: None },
            ExcelTableColumnAst { name: "Precio".into(), total_function: Some("average".into()), formula: None },
        ],
    };

    let table = build_table_from_ast(&table_ast);
    ws.add_table(0, 0, 3, 3, &table).expect("Add table to worksheet");

    let bytes = wb.save_to_buffer().expect("Save buffer");
    assert_eq!(&bytes[0..4], b"PK\x03\x04");
}

#[test]
fn test_excel_native_chart_cross_sheet() {
    let mut wb = Workbook::new();
    let ws_data = wb.add_worksheet(Some("Datos")).unwrap();

    // Write category labels and values
    ws_data.write(0, 0, "Mes").unwrap();
    ws_data.write(0, 1, "Ventas").unwrap();
    ws_data.write(1, 0, "Ene").unwrap();
    ws_data.write(1, 1, 100.0).unwrap();
    ws_data.write(2, 0, "Feb").unwrap();
    ws_data.write(2, 1, 150.0).unwrap();
    ws_data.write(3, 0, "Mar").unwrap();
    ws_data.write(3, 1, 200.0).unwrap();

    let ws_report = wb.add_worksheet(Some("Resumen")).unwrap();
    ws_report.write(0, 0, "Reporte Ejecutivo").unwrap();

    let chart_ast = ExcelChartAst {
        chart_type: "column".into(),
        title: Some("Ventas Primer Trimestre".into()),
        position: ExcelChartPositionAst { row: 2, col: 1, row_offset: 0, col_offset: 0 },
        size: ExcelChartSizeAst { width: 480, height: 280 },
        categories: Some(ExcelRangeRefAst { sheet: Some("Datos".into()), range: "A2:A4".into() }),
        series: vec![
            ExcelChartSeriesAst {
                name: Some("Ventas 2026".into()),
                name_range: None,
                sheet: Some("Datos".into()),
                range: "B2:B4".into(),
                secondary_axis: None,
            }
        ],
        x_axis: None,
        y_axis: None,
        show_legend: Some(true),
        style: None,
    };

    let chart = build_chart_from_ast(&chart_ast, "Resumen");
    ws_report.insert_chart(2, 1, &chart).expect("Insert chart into report sheet");

    let bytes = wb.save_to_buffer().expect("Save buffer");
    assert_eq!(&bytes[0..4], b"PK\x03\x04");
}

#[test]
fn test_excel_workbook_engine_from_json() {
    let json_input = r##"{
        "author": "FlowPDF Enterprise",
        "sheets": [
            {
                "name": "Resumen Ejecutivo",
                "tab_color": "#1565C0",
                "freeze": { "rows": 1, "cols": 0 },
                "columns": [
                    { "width": 25.0 },
                    { "width": 15.0 },
                    { "width": 15.0 }
                ],
                "rows": [
                    {
                        "index": 0,
                        "cells": [
                            { "value": "Indicador Clave", "style": { "bold": true, "font_color": "#FFFFFF", "background": "#1565C0" } },
                            { "value": "Monto DOP", "style": { "bold": true, "font_color": "#FFFFFF", "background": "#1565C0", "align_h": "right" } },
                            { "value": "Estado", "style": { "bold": true, "font_color": "#FFFFFF", "background": "#1565C0", "align_h": "center" } }
                        ]
                    },
                    {
                        "index": 1,
                        "cells": [
                            { "value": "Ingresos Brutos" },
                            { "value": 1500000.50, "style": { "num_fmt": "DOP #,##0.00" } },
                            { "value": "Alcanzado" }
                        ]
                    },
                    {
                        "index": 2,
                        "cells": [
                            { "value": "Costos Directos" },
                            { "value": 620000.00, "style": { "num_fmt": "DOP #,##0.00" } },
                            { "value": "Controlado" }
                        ]
                    },
                    {
                        "index": 3,
                        "cells": [
                            { "value": "Margen Operativo" },
                            { "formula": "B2-B3", "cached_result": 880000.50, "style": { "num_fmt": "DOP #,##0.00", "bold": true } },
                            { "value": true }
                        ]
                    }
                ]
            },
            {
                "name": "Tablas y Filtros",
                "tab_color": "#2E7D32",
                "tables": [
                    {
                        "name": "TablaDatos",
                        "range": "A1:C4",
                        "style": "Medium2",
                        "totals_row": true,
                        "columns": [
                            { "name": "Item" },
                            { "name": "Unidades", "total_function": "sum" },
                            { "name": "Total", "total_function": "sum" }
                        ]
                    }
                ],
                "rows": [
                    {
                        "index": 0,
                        "cells": [
                            { "value": "Item" },
                            { "value": "Unidades" },
                            { "value": "Total" }
                        ]
                    },
                    {
                        "index": 1,
                        "cells": [
                            { "value": "Producto Alfa" },
                            { "value": 100 },
                            { "value": 25000.00, "style": { "num_fmt": "#,##0.00" } }
                        ]
                    },
                    {
                        "index": 2,
                        "cells": [
                            { "value": "Producto Beta" },
                            { "value": 200 },
                            { "value": 45000.00, "style": { "num_fmt": "#,##0.00" } }
                        ]
                    },
                    {
                        "index": 3,
                        "cells": [
                            { "value": "Producto Gamma" },
                            { "value": 50 },
                            { "value": 12500.00, "style": { "num_fmt": "#,##0.00" } }
                        ]
                    }
                ]
            }
        ]
    }"##;

    let wb_ast: ExcelWorkbookAst = serde_json::from_str(json_input).expect("Valid ExcelWorkbookAst JSON");
    let engine = ExcelWorkbookEngine::new();
    let bytes = engine.render(&wb_ast).expect("Render Excel workbook");
    assert_eq!(&bytes[0..4], b"PK\x03\x04");
    assert!(bytes.len() > 1000);
}

#[test]
fn test_excel_c_abi_auto_detect() {
    let json_input = r##"{
        "sheets": [
            {
                "name": "Ventas C ABI",
                "rows": [
                    {
                        "index": 0,
                        "cells": [
                            { "value": "Mes", "style": { "bold": true } },
                            { "value": "Total", "style": { "bold": true } }
                        ]
                    },
                    {
                        "index": 1,
                        "cells": [
                            { "value": "Enero" },
                            { "value": 54321.0, "style": { "num_fmt": "#,##0.00" } }
                        ]
                    }
                ]
            }
        ]
    }"##;

    let c_json = CString::new(json_input).unwrap();
    // flowpdf_render_xlsx auto-detects ExcelWorkbookAst
    let res = unsafe { flowpdf_render_xlsx(c_json.as_ptr(), std::ptr::null()) };

    assert!(res.success, "Render xlsx should succeed");
    assert!(!res.data.is_null());
    assert!(res.length > 100);

    let slice = unsafe { std::slice::from_raw_parts(res.data, res.length) };
    assert_eq!(&slice[0..4], b"PK\x03\x04");

    unsafe { flowpdf_free_result(res) };

    // Also test flowpdf_render_excel_workbook explicitly
    let res2 = unsafe { flowpdf_render_excel_workbook(c_json.as_ptr()) };
    assert!(res2.success, "Render excel workbook should succeed");
    assert!(!res2.data.is_null());
    assert!(res2.length > 100);
    let slice2 = unsafe { std::slice::from_raw_parts(res2.data, res2.length) };
    assert_eq!(&slice2[0..4], b"PK\x03\x04");
    unsafe { flowpdf_free_result(res2) };
}
