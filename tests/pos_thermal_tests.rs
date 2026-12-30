use flowpdf::ast::*;
use flowpdf::core::PageSize;
use flowpdf::pdf_engine::PdfEngine;
use lopdf::Document;
use std::collections::HashMap;

#[test]
fn test_page_size_dimensions_and_parsing() {
    // 80mm: 80 * 72 / 25.4 = 226.77165...
    let ps80 = PageSize::from_str("80mm");
    assert_eq!(ps80, PageSize::Roll80);
    assert!(ps80.is_roll());
    let (w80, _) = ps80.dimensions("portrait");
    assert!((w80 - 226.77).abs() < 0.1);

    // Aliases para 80mm
    assert_eq!(PageSize::from_str("POS-80"), PageSize::Roll80);
    assert_eq!(PageSize::from_str("ticket-80"), PageSize::Roll80);
    assert_eq!(PageSize::from_str("receipt"), PageSize::Roll80);
    assert_eq!(PageSize::from_str("TICKET"), PageSize::Roll80);
    assert_eq!(PageSize::from_str("thermal-80"), PageSize::Roll80);

    // 58mm: 58 * 72 / 25.4 = 164.4094...
    let ps58 = PageSize::from_str("58mm");
    assert_eq!(ps58, PageSize::Roll58);
    assert!(ps58.is_roll());
    let (w58, _) = ps58.dimensions("portrait");
    assert!((w58 - 164.41).abs() < 0.1);

    // Aliases para 58mm
    assert_eq!(PageSize::from_str("POS-58"), PageSize::Roll58);
    assert_eq!(PageSize::from_str("ticket-58"), PageSize::Roll58);
    assert_eq!(PageSize::from_str("roll58"), PageSize::Roll58);

    // Custom dimensions string
    let parsed_custom = PageSize::parse_custom_dimensions("80mm x 150mm");
    assert!(parsed_custom.is_some());
    let (cw, ch) = parsed_custom.unwrap();
    assert!((cw - 226.77).abs() < 0.1);
    assert!((ch - (150.0 * 72.0 / 25.4)).abs() < 0.1);
}

#[test]
fn test_pos_80mm_thermal_ticket_auto_height() {
    let engine = PdfEngine::new();

    let doc_ast = DocumentDefinitionAst {
        page: PageConfigAst {
            size: "80mm".to_string(),
            margin: 10.0,
            ..Default::default()
        },
        fonts: vec![],
        header: None,
        content: ContentAst::Multiple(vec![
            ComponentAst::Text {
                value: "SUPERMERCADO CENTRAL".to_string(),
                style: None,
                font: None,
                alignment: Some("center".to_string()),
                color: Some("#000000".to_string()),
                font_size: Some(12.0),
                bold: Some(true),
                italic: None,
                underline: None,
                spans: None,
            },
            ComponentAst::Text {
                value: "RNC: 1-01-98765-4 | Tel: 809-555-0199".to_string(),
                style: None,
                font: None,
                alignment: Some("center".to_string()),
                color: Some("#333333".to_string()),
                font_size: Some(7.5),
                bold: None,
                italic: None,
                underline: None,
                spans: None,
            },
            ComponentAst::Divider {
                thickness: 1.0,
                color: Some("#000000".to_string()),
                margin: 4.0,
                style: Some("dashed".to_string()),
            },
            ComponentAst::Table {
                columns: vec![
                    TableColumnAst { title: "Cant".to_string(), field: Some("qty".to_string()), width: Some(25.0), flex: None, format: None, align: Some("left".to_string()), auto: false },
                    TableColumnAst { title: "Descripción".to_string(), field: Some("desc".to_string()), width: None, flex: Some(1.0), format: None, align: Some("left".to_string()), auto: false },
                    TableColumnAst { title: "Total".to_string(), field: Some("total".to_string()), width: Some(45.0), flex: None, format: None, align: Some("right".to_string()), auto: false },
                ],
                source: None,
                data: Some(vec![
                    HashMap::from([
                        ("qty".to_string(), serde_json::json!("1")),
                        ("desc".to_string(), serde_json::json!("Agua Dasani 500ml")),
                        ("total".to_string(), serde_json::json!("$35.00")),
                    ]),
                    HashMap::from([
                        ("qty".to_string(), serde_json::json!("2")),
                        ("desc".to_string(), serde_json::json!("Pan de Agua")),
                        ("total".to_string(), serde_json::json!("$50.00")),
                    ]),
                ]),
                header_background: None,
                zebra: false,
                border_color: None,
                border_width: Some(0.0),
                repeat_header: false,
                font_size: Some(8.0),
                padding_x: Some(1.0),
                padding_y: Some(2.0),
                header_color: None,
                text_color: None,
                zebra_color: None,
                group_by: None,
                group_background: None,
                group_color: None,
            },
            ComponentAst::Divider {
                thickness: 1.0,
                color: Some("#000000".to_string()),
                margin: 4.0,
                style: Some("dashed".to_string()),
            },
            ComponentAst::Row {
                items: vec![
                    RowItemAst::Detailed {
                        width: None,
                        flex: Some(1.0),
                        item: ComponentAst::Text {
                            value: "TOTAL A PAGAR:".to_string(),
                            style: None,
                            font: None,
                            alignment: Some("left".to_string()),
                            color: Some("#000000".to_string()),
                            font_size: Some(10.0),
                            bold: Some(true),
                            italic: None,
                            underline: None,
                            spans: None,
                        },
                    },
                    RowItemAst::Detailed {
                        width: Some(60.0),
                        flex: None,
                        item: ComponentAst::Text {
                            value: "$85.00".to_string(),
                            style: None,
                            font: None,
                            alignment: Some("right".to_string()),
                            color: Some("#000000".to_string()),
                            font_size: Some(10.0),
                            bold: Some(true),
                            italic: None,
                            underline: None,
                            spans: None,
                        },
                    },
                ],
                spacing: 0.0,
                vertical_alignment: None,
            },
            ComponentAst::Spacer { height: 6.0 },
            ComponentAst::Qr {
                value: "https://dgii.gov.do/ecf?rnc=101987654&encf=E3100000001".to_string(),
                size: 65.0,
                fill_color: Some("#000000".to_string()),
                back_color: None,
                alignment: Some("center".to_string()),
            },
            ComponentAst::Spacer { height: 4.0 },
            ComponentAst::Barcode {
                value: "TK-2026-99881".to_string(),
                barcode_type: "code128".to_string(),
                width: 130.0,
                height: 25.0,
                include_text: true,
                alignment: Some("center".to_string()),
            },
            ComponentAst::Spacer { height: 4.0 },
            ComponentAst::Text {
                value: "¡Gracias por su preferencia!".to_string(),
                style: None,
                font: None,
                alignment: Some("center".to_string()),
                color: Some("#000000".to_string()),
                font_size: Some(8.0),
                bold: None,
                italic: None,
                underline: None,
                spans: None,
            },
        ]),
        footer: None,
        watermark: None,
        watermarks: vec![],
    };

    let pdf_bytes = engine.render(&doc_ast, None).expect("Debe renderizar el ticket térmico correctamente");
    assert!(!pdf_bytes.is_empty());

    // Cargar con lopdf para inspeccionar la página y sus dimensiones exactas
    let doc = Document::load_mem(&pdf_bytes).expect("Debe cargar el PDF generado");
    let pages = doc.get_pages();
    assert_eq!(pages.len(), 1, "Un ticket térmico continuo debe tener exactamente 1 página");

    let first_page_id = *pages.values().next().unwrap();
    let page_obj = doc.get_object(first_page_id).unwrap().as_dict().unwrap();
    let media_box = page_obj.get(b"MediaBox").unwrap().as_array().unwrap();

    let width = media_box[2].as_float().or_else(|_| media_box[2].as_i64().map(|v| v as f32)).unwrap();
    let height = media_box[3].as_float().or_else(|_| media_box[3].as_i64().map(|v| v as f32)).unwrap();

    // El ancho debe ser 80mm en puntos (226.77 pt)
    assert!((width - 226.77).abs() < 0.1, "El ancho debe ser 226.77 pt (80mm), obtenido: {}", width);

    // La altura debe estar ajustada al contenido y ser significativamente menor que una página A4 (841.89 pt)
    assert!(height > 150.0 && height < 500.0, "La altura calculada debe ajustarse al ticket, obtenida: {}", height);
}

#[test]
fn test_pos_58mm_thermal_ticket() {
    let engine = PdfEngine::new();

    let doc_ast = DocumentDefinitionAst {
        page: PageConfigAst {
            size: "58mm".to_string(),
            margin: 6.0,
            ..Default::default()
        },
        fonts: vec![],
        header: None,
        content: ContentAst::Multiple(vec![
            ComponentAst::Text {
                value: "CAFE BISTRO 58".to_string(),
                style: None,
                font: None,
                alignment: Some("center".to_string()),
                color: Some("#000000".to_string()),
                font_size: Some(10.0),
                bold: Some(true),
                italic: None,
                underline: None,
                spans: None,
            },
            ComponentAst::Divider {
                thickness: 0.8,
                color: Some("#000000".to_string()),
                margin: 3.0,
                style: Some("dotted".to_string()),
            },
            ComponentAst::Text {
                value: "1x Espresso Doble   $120.00".to_string(),
                style: None,
                font: None,
                alignment: Some("left".to_string()),
                color: Some("#000000".to_string()),
                font_size: Some(7.5),
                bold: None,
                italic: None,
                underline: None,
                spans: None,
            },
            ComponentAst::Divider {
                thickness: 0.8,
                color: Some("#000000".to_string()),
                margin: 3.0,
                style: Some("dotted".to_string()),
            },
            ComponentAst::Text {
                value: "TOTAL: $120.00".to_string(),
                style: None,
                font: None,
                alignment: Some("right".to_string()),
                color: Some("#000000".to_string()),
                font_size: Some(9.0),
                bold: Some(true),
                italic: None,
                underline: None,
                spans: None,
            },
        ]),
        footer: None,
        watermark: None,
        watermarks: vec![],
    };

    let pdf_bytes = engine.render(&doc_ast, None).expect("Debe renderizar ticket 58mm");
    let doc = Document::load_mem(&pdf_bytes).unwrap();
    let pages = doc.get_pages();
    assert_eq!(pages.len(), 1);

    let first_page_id = *pages.values().next().unwrap();
    let page_obj = doc.get_object(first_page_id).unwrap().as_dict().unwrap();
    let media_box = page_obj.get(b"MediaBox").unwrap().as_array().unwrap();

    let width = media_box[2].as_float().or_else(|_| media_box[2].as_i64().map(|v| v as f32)).unwrap();
    let height = media_box[3].as_float().or_else(|_| media_box[3].as_i64().map(|v| v as f32)).unwrap();

    // Ancho 58mm = 164.41 pt
    assert!((width - 164.41).abs() < 0.1, "El ancho debe ser 164.41 pt (58mm), obtenido: {}", width);
    assert!(height > 50.0 && height < 300.0, "La altura calculada debe ser compacta: {}", height);
}

#[test]
fn test_pos_ticket_via_c_abi() {
    let json_doc = r#"{
        "page": { "size": "80mm", "margin": 8 },
        "content": [
            { "type": "text", "value": "FARMACIA SAN RAFAEL", "alignment": "center", "bold": true, "font_size": 11 },
            { "type": "divider", "style": "dashed", "margin": 3 },
            { "type": "text", "value": "1x Paracetamol 500mg - $75.00", "font_size": 8 },
            { "type": "divider", "style": "dashed", "margin": 3 },
            { "type": "text", "value": "TOTAL: $75.00", "alignment": "right", "bold": true, "font_size": 9 },
            { "type": "qr", "value": "https://farmacia.com/ticket/12345", "size": 60, "alignment": "center" }
        ]
    }"#;

    let doc_ast: DocumentDefinitionAst = serde_json::from_str(json_doc).expect("JSON debe ser válido");
    let engine = PdfEngine::new();
    let bytes = engine.render(&doc_ast, None).expect("Debe renderizar correctamente");

    assert!(bytes.len() > 100);
    assert_eq!(&bytes[0..5], b"%PDF-");

    let doc = Document::load_mem(&bytes).expect("PDF debe ser válido");
    let pages = doc.get_pages();
    assert_eq!(pages.len(), 1);
}
