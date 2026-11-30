use flowpdf::ast::DocumentDefinitionAst;
use flowpdf::pdf_engine::PdfEngine;
use flowpdf::c_abi::*;
use std::ffi::CString;

#[test]
fn test_chart_values_only_donut() {
    let json_input = r##"{
        "page": {
            "size": "A4",
            "margin": 30.0
        },
        "content": [
            {
                "type": "text",
                "value": "Reporte de Distribución de Ventas",
                "font_size": 18.0,
                "bold": true
            },
            {
                "type": "chart",
                "chart_type": "donut",
                "title": "Participación por Zona",
                "labels": ["Zona Norte", "Zona Sur", "Zona Este"],
                "values": [45.0, 25.0, 30.0],
                "colors": ["#1E88E5", "#43A047", "#FB8C00"],
                "height": 220.0
            }
        ]
    }"##;

    let doc_ast: DocumentDefinitionAst = serde_json::from_str(json_input).expect("Valid JSON AST");
    let engine = PdfEngine::new();
    let result = engine.render(&doc_ast, None);
    assert!(result.is_ok(), "Donut chart with values should render successfully: {:?}", result.err());

    let pdf_bytes = result.unwrap();
    assert!(pdf_bytes.starts_with(b"%PDF-"), "Output must start with PDF header bytes");
    assert!(pdf_bytes.len() > 500, "PDF should have substantial length");

    let doc = lopdf::Document::load_mem(&pdf_bytes).expect("Load PDF from memory");
    let text = doc.extract_text(&[1]).expect("Extract text from page 1");
    assert!(text.contains("Participación por Zona"), "Should contain chart title");
    assert!(text.contains("Zona Norte"), "Should contain label Zona Norte");
    assert!(text.contains("Zona Sur"), "Should contain label Zona Sur");
    assert!(text.contains("45.0%"), "Should contain calculated percentage for Norte");
    assert!(text.contains("Total"), "Should display center total in donut");
}

#[test]
fn test_chart_values_item_objects() {
    let json_input = r##"{
        "page": { "size": "A4", "margin": 30.0 },
        "content": [
            {
                "type": "chart",
                "chart_type": "pie",
                "title": "Gastos Operativos",
                "values": [
                    { "label": "Nómina", "value": 50000.0, "color": "#2E7D32" },
                    { "label": "Alquiler", "value": 20000.0, "color": "#C62828" },
                    { "label": "Servicios", "value": 10000.0, "color": "#F57F17" }
                ],
                "height": 200.0
            }
        ]
    }"##;

    let doc_ast: DocumentDefinitionAst = serde_json::from_str(json_input).expect("Valid JSON AST");
    let engine = PdfEngine::new();
    let result = engine.render(&doc_ast, None);
    assert!(result.is_ok(), "Pie chart with item objects should render successfully: {:?}", result.err());

    let pdf_bytes = result.unwrap();
    let doc = lopdf::Document::load_mem(&pdf_bytes).expect("Load PDF");
    let text = doc.extract_text(&[1]).expect("Extract text");
    assert!(text.contains("Gastos Operativos"), "Title should be present");
    assert!(text.contains("Nómina"), "Label Nómina should be present");
    assert!(text.contains("62.5%"), "Calculated percentage 50000/80000 = 62.5% should be present");
}

#[test]
fn test_chart_series_only_bar() {
    let json_input = r##"{
        "page": { "size": "A4", "margin": 30.0 },
        "content": [
            {
                "type": "chart",
                "chart_type": "bar",
                "title": "Comparativa Trimestral",
                "categories": ["Q1", "Q2", "Q3", "Q4"],
                "series": [
                    { "name": "2025", "values": [120.0, 150.0, 180.0, 220.0], "color": "#1565C0" },
                    { "name": "2026", "values": [140.0, 170.0, 210.0, 260.0], "color": "#2E7D32" }
                ],
                "show_legend": true,
                "show_grid": true,
                "height": 200.0
            }
        ]
    }"##;

    let doc_ast: DocumentDefinitionAst = serde_json::from_str(json_input).expect("Valid JSON AST");
    let engine = PdfEngine::new();
    let result = engine.render(&doc_ast, None);
    assert!(result.is_ok(), "Bar chart with series should render successfully: {:?}", result.err());

    let pdf_bytes = result.unwrap();
    let doc = lopdf::Document::load_mem(&pdf_bytes).expect("Load PDF");
    let text = doc.extract_text(&[1]).expect("Extract text");
    assert!(text.contains("Comparativa Trimestral"), "Title should be present");
    assert!(text.contains("2025"), "Series 1 name should be in legend");
    assert!(text.contains("2026"), "Series 2 name should be in legend");
}

#[test]
fn test_chart_both_values_and_series() {
    let json_input = r##"{
        "page": { "size": "A4", "margin": 30.0 },
        "content": [
            {
                "type": "chart",
                "chart_type": "column",
                "title": "Métricas Combinadas",
                "categories": ["Ene", "Feb", "Mar"],
                "values": [10.0, 20.0, 30.0],
                "series": [
                    { "name": "Objetivo", "values": [15.0, 25.0, 35.0], "color": "#FF8F00" }
                ],
                "show_legend": true,
                "height": 200.0
            }
        ]
    }"##;

    let doc_ast: DocumentDefinitionAst = serde_json::from_str(json_input).expect("Valid JSON AST");
    let engine = PdfEngine::new();
    let result = engine.render(&doc_ast, None);
    assert!(result.is_ok(), "Chart with both values and series should render: {:?}", result.err());

    let pdf_bytes = result.unwrap();
    let doc = lopdf::Document::load_mem(&pdf_bytes).expect("Load PDF");
    let text = doc.extract_text(&[1]).expect("Extract text");
    assert!(text.contains("Métricas Combinadas"), "Title should be present");
    assert!(text.contains("Valores"), "Default name for values series should appear");
    assert!(text.contains("Objetivo"), "Explicit series name should appear");
}

#[test]
fn test_chart_donut_edge_cases() {
    // 1. Single slice (100%)
    let json_single = r##"{
        "page": { "size": "A4", "margin": 30.0 },
        "content": [
            {
                "type": "chart",
                "chart_type": "donut",
                "title": "Monopolio",
                "labels": ["Único"],
                "values": [100.0],
                "height": 180.0
            }
        ]
    }"##;
    let doc_single: DocumentDefinitionAst = serde_json::from_str(json_single).unwrap();
    let engine = PdfEngine::new();
    let res_single = engine.render(&doc_single, None);
    assert!(res_single.is_ok(), "Single slice donut should succeed");

    // 2. Zero-value items
    let json_zero = r##"{
        "page": { "size": "A4", "margin": 30.0 },
        "content": [
            {
                "type": "chart",
                "chart_type": "donut",
                "title": "Ceros",
                "labels": ["A", "B", "C"],
                "values": [0.0, 0.0, 0.0],
                "height": 180.0
            }
        ]
    }"##;
    let doc_zero: DocumentDefinitionAst = serde_json::from_str(json_zero).unwrap();
    let res_zero = engine.render(&doc_zero, None);
    assert!(res_zero.is_ok(), "All-zero values donut should not crash or divide by zero");

    // 3. Empty data
    let json_empty = r##"{
        "page": { "size": "A4", "margin": 30.0 },
        "content": [
            {
                "type": "chart",
                "chart_type": "donut",
                "title": "Vacío",
                "values": [],
                "height": 180.0
            }
        ]
    }"##;
    let doc_empty: DocumentDefinitionAst = serde_json::from_str(json_empty).unwrap();
    let res_empty = engine.render(&doc_empty, None);
    assert!(res_empty.is_ok(), "Empty values donut should not crash");
}

#[test]
fn test_chart_line_and_area() {
    let json_input = r##"{
        "page": { "size": "A4", "margin": 30.0 },
        "content": [
            {
                "type": "chart",
                "chart_type": "line",
                "title": "Tendencia Mensual",
                "categories": ["Ene", "Feb", "Mar", "Abr"],
                "series": [
                    { "name": "Ventas", "values": [10.0, 40.0, 35.0, 60.0], "color": "#1E88E5" }
                ],
                "show_legend": true,
                "show_values": true,
                "height": 180.0
            },
            {
                "type": "chart",
                "chart_type": "area",
                "title": "Volumen Acumulado",
                "categories": ["Ene", "Feb", "Mar", "Abr"],
                "series": [
                    { "name": "Capacidad", "values": [20.0, 50.0, 45.0, 80.0], "color": "#43A047" }
                ],
                "height": 180.0
            }
        ]
    }"##;

    let doc_ast: DocumentDefinitionAst = serde_json::from_str(json_input).expect("Valid JSON AST");
    let engine = PdfEngine::new();
    let result = engine.render(&doc_ast, None);
    assert!(result.is_ok(), "Line and Area charts should render: {:?}", result.err());

    let pdf_bytes = result.unwrap();
    let doc = lopdf::Document::load_mem(&pdf_bytes).expect("Load PDF");
    let text = doc.extract_text(&[1]).expect("Extract text");
    assert!(text.contains("Tendencia Mensual"));
    assert!(text.contains("Volumen Acumulado"));
}

#[test]
fn test_chart_c_abi() {
    let json_input = r##"{
        "page": { "size": "A4", "margin": 20.0 },
        "content": [
            {
                "type": "chart",
                "chart_type": "donut",
                "title": "C ABI Donut",
                "labels": ["X", "Y"],
                "values": [60.0, 40.0],
                "height": 160.0
            }
        ]
    }"##;

    let c_json = CString::new(json_input).unwrap();
    let res = unsafe { flowpdf_render_pdf(c_json.as_ptr(), std::ptr::null()) };

    assert!(res.success, "Render should succeed");
    assert!(!res.data.is_null(), "Pointer should not be null");
    assert!(res.length > 100, "Length should be substantial");

    let slice = unsafe { std::slice::from_raw_parts(res.data, res.length) };
    assert!(slice.starts_with(b"%PDF-"));

    unsafe { flowpdf_free_result(res) };
}
