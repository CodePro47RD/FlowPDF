use rust_xlsxwriter::{DocProperties, Format};
use crate::excel::ast::{ExcelSheetAst, ExcelWorkbookAst};
use crate::excel::cell::parse_range_address;
use crate::excel::chart::build_chart_from_ast;
use crate::excel::style::{build_format_from_ast, parse_color_to_xlsx};
use crate::excel::table::build_table_from_ast;
use crate::excel::workbook::Workbook;
use crate::excel::worksheet::{apply_cell_ast, apply_row_ast, apply_sheet_protection};

pub struct ExcelWorkbookEngine;

impl ExcelWorkbookEngine {
    pub fn new() -> Self {
        Self
    }

    /// Renderiza un `ExcelWorkbookAst` completo en un buffer de bytes XLSX.
    pub fn render(&self, ast: &ExcelWorkbookAst) -> Result<Vec<u8>, String> {
        let mut wb = Workbook::new();

        // Configuración de metadatos globales del libro
        let mut props = DocProperties::new();
        let mut has_props = false;
        if let Some(author) = &ast.author {
            props = props.set_author(author);
            has_props = true;
        }
        if let Some(title) = &ast.title {
            props = props.set_title(title);
            has_props = true;
        }
        if let Some(company) = &ast.company {
            props = props.set_company(company);
            has_props = true;
        }
        if has_props {
            wb.inner.set_properties(&props);
        }

        // Si no se proporcionaron hojas, crear una por defecto
        if ast.sheets.is_empty() {
            wb.add_worksheet(Some("Hoja1"))?;
        } else {
            for sheet_ast in &ast.sheets {
                self.render_sheet(&mut wb, sheet_ast)?;
            }
        }

        wb.save_to_buffer()
    }

    fn render_sheet(&self, wb: &mut Workbook, sheet: &ExcelSheetAst) -> Result<(), String> {
        let ws = wb.add_worksheet(Some(&sheet.name))?;
        let sheet_name = ws.name();

        // 1. Color de pestaña
        if let Some(tc) = &sheet.tab_color {
            if let Some(color) = parse_color_to_xlsx(tc) {
                ws.set_tab_color(color);
            }
        }

        // 2. Cuadrícula visible
        if let Some(show) = sheet.show_gridlines {
            ws.set_screen_gridlines(show);
        }

        // 3. Paneles congelados (Freeze Panes)
        if let Some(freeze) = &sheet.freeze {
            if freeze.rows > 0 || freeze.cols > 0 {
                ws.set_freeze_panes(freeze.rows, freeze.cols)
                    .map_err(|e| format!("Freeze panes error: {}", e))?;
            }
        }

        // 4. Configuración de columnas
        for (i, col_ast) in sheet.columns.iter().enumerate() {
            let col_idx = col_ast.index.unwrap_or(i as u16);
            if let Some(w) = col_ast.width {
                ws.set_column_width(col_idx, w)
                    .map_err(|e| format!("Column width error: {}", e))?;
            }
            if let Some(fmt_ast) = &col_ast.style {
                let fmt = build_format_from_ast(fmt_ast);
                ws.set_column_format(col_idx, &fmt)
                    .map_err(|e| format!("Column format error: {}", e))?;
            } else if let Some(num_fmt) = &col_ast.num_fmt {
                let fmt = Format::new().set_num_format(num_fmt);
                ws.set_column_format(col_idx, &fmt)
                    .map_err(|e| format!("Column num_fmt error: {}", e))?;
            }
            if col_ast.hidden.unwrap_or(false) {
                ws.set_column_hidden(col_idx)
                    .map_err(|e| format!("Column hidden error: {}", e))?;
            }
        }

        // 5. Filas
        for row_ast in &sheet.rows {
            apply_row_ast(ws, row_ast).map_err(|e| format!("Row apply error: {}", e))?;
        }

        // 6. Celdas individuales sueltas
        for cell_ast in &sheet.cells {
            apply_cell_ast(ws, cell_ast, None, None)
                .map_err(|e| format!("Cell apply error: {}", e))?;
        }

        // 7. Celdas combinadas (Merges)
        for merge_ref in &sheet.merges {
            if let Some((r1, c1, r2, c2)) = parse_range_address(merge_ref) {
                let _ = ws.merge_range(r1, c1, r2, c2, "", &Format::new());
            }
        }

        // 8. Tablas nativas de Excel
        for tbl_ast in &sheet.tables {
            if let Some((r1, c1, r2, c2)) = parse_range_address(&tbl_ast.range) {
                let table = build_table_from_ast(tbl_ast);
                ws.add_table(r1, c1, r2, c2, &table)
                    .map_err(|e| format!("Add table error: {}", e))?;
            }
        }

        // 9. Gráficos nativos de Excel
        for chart_ast in &sheet.charts {
            let chart = build_chart_from_ast(chart_ast, &sheet_name);
            let pos = &chart_ast.position;
            ws.insert_chart_with_offset(pos.row, pos.col, &chart, pos.col_offset, pos.row_offset)
                .map_err(|e| format!("Insert chart error: {}", e))?;
        }

        // 10. Auto-ajuste de columnas si fue solicitado
        if sheet.autofit {
            ws.autofit();
        }

        // 11. Protección de hoja
        if let Some(prot) = &sheet.protection {
            apply_sheet_protection(ws, prot);
        }

        Ok(())
    }
}

impl Default for ExcelWorkbookEngine {
    fn default() -> Self {
        Self::new()
    }
}
