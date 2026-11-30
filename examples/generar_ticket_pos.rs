use flowpdf::ast::DocumentDefinitionAst;
use flowpdf::pdf_engine::PdfEngine;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("============================================================");
    println!("  FlowPDF - Generación de Tickets POS para Impresoras Térmicas ");
    println!("============================================================");

    let engine = PdfEngine::new();

    // 1. Ticket POS Térmico estándar de 80mm con altura automática continua
    let json_ticket_80mm = r###"{
        "page": {
            "size": "80mm",
            "margin": 10.0
        },
        "content": [
            {
                "type": "text",
                "value": "SUPERMERCADO NACIONAL",
                "alignment": "center",
                "bold": true,
                "font_size": 13.0,
                "color": "#000000"
            },
            {
                "type": "text",
                "value": "SUCURSAL 27 DE FEBRERO\nAv. 27 de Febrero esq. Lincoln, D.N.\nRNC: 1-01-00234-5 | Tel: (809) 555-0150",
                "alignment": "center",
                "font_size": 7.5,
                "color": "#333333"
            },
            {
                "type": "divider",
                "style": "dashed",
                "thickness": 0.8,
                "color": "#000000",
                "margin": 5.0
            },
            {
                "type": "text",
                "value": "FACTURA DE CONSUMO (e-CF: E31000001594)\nFecha: 30/11/2026  10:25 AM   Caja: 04\nCajero: Juan Perez   Turno: Matutino",
                "alignment": "left",
                "font_size": 7.5,
                "color": "#000000"
            },
            {
                "type": "divider",
                "style": "dashed",
                "thickness": 0.8,
                "color": "#000000",
                "margin": 5.0
            },
            {
                "type": "table",
                "columns": [
                    { "title": "CANT", "field": "cant", "width": 25.0, "align": "left" },
                    { "title": "DESCRIPCIÓN", "field": "desc", "flex": 1.0, "align": "left" },
                    { "title": "PRECIO", "field": "precio", "width": 38.0, "align": "right" },
                    { "title": "TOTAL", "field": "total", "width": 42.0, "align": "right" }
                ],
                "data": [
                    { "cant": "1", "desc": "Arroz Campo 5 Lbs", "precio": "240.00", "total": "240.00" },
                    { "cant": "2", "desc": "Aceite Crisol 1L", "precio": "185.00", "total": "370.00" },
                    { "cant": "1", "desc": "Habichuelas Rojas 800g", "precio": "85.00", "total": "85.00" },
                    { "cant": "3", "desc": "Leche Rica Entera 1L", "precio": "78.00", "total": "234.00" },
                    { "cant": "1", "desc": "Plátanos Verdes (Mano)", "precio": "120.00", "total": "120.00" }
                ],
                "header_background": null,
                "zebra": false,
                "border_width": 0.0,
                "repeat_header": false,
                "font_size": 7.5,
                "padding_x": 1.0,
                "padding_y": 2.0
            },
            {
                "type": "divider",
                "style": "dashed",
                "thickness": 0.8,
                "color": "#000000",
                "margin": 5.0
            },
            {
                "type": "row",
                "items": [
                    { "flex": 1.0, "item": { "type": "text", "value": "SUBTOTAL:", "font_size": 8.0, "alignment": "right" } },
                    { "width": 55.0, "item": { "type": "text", "value": "$1,049.00", "font_size": 8.0, "alignment": "right" } }
                ]
            },
            {
                "type": "row",
                "items": [
                    { "flex": 1.0, "item": { "type": "text", "value": "ITBIS (18%):", "font_size": 8.0, "alignment": "right" } },
                    { "width": 55.0, "item": { "type": "text", "value": "$188.82", "font_size": 8.0, "alignment": "right" } }
                ]
            },
            {
                "type": "row",
                "items": [
                    { "flex": 1.0, "item": { "type": "text", "value": "TOTAL RD$:", "font_size": 11.0, "bold": true, "alignment": "right" } },
                    { "width": 65.0, "item": { "type": "text", "value": "$1,237.82", "font_size": 11.0, "bold": true, "alignment": "right" } }
                ]
            },
            {
                "type": "spacer",
                "height": 3.0
            },
            {
                "type": "row",
                "items": [
                    { "flex": 1.0, "item": { "type": "text", "value": "Efectivo Recibido:", "font_size": 7.5, "alignment": "right" } },
                    { "width": 55.0, "item": { "type": "text", "value": "$1,500.00", "font_size": 7.5, "alignment": "right" } }
                ]
            },
            {
                "type": "row",
                "items": [
                    { "flex": 1.0, "item": { "type": "text", "value": "Cambio Devuelto:", "font_size": 7.5, "bold": true, "alignment": "right" } },
                    { "width": 55.0, "item": { "type": "text", "value": "$262.18", "font_size": 7.5, "bold": true, "alignment": "right" } }
                ]
            },
            {
                "type": "divider",
                "style": "dashed",
                "thickness": 0.8,
                "color": "#000000",
                "margin": 5.0
            },
            {
                "type": "qr",
                "value": "https://dgii.gov.do/ecf?rnc=101002345&encf=E31000001594&monto=1237.82",
                "size": 70.0,
                "alignment": "center"
            },
            {
                "type": "spacer",
                "height": 4.0
            },
            {
                "type": "barcode",
                "value": "FAC-20261130-1594",
                "barcode_type": "code128",
                "width": 140.0,
                "height": 26.0,
                "include_text": true,
                "alignment": "center"
            },
            {
                "type": "spacer",
                "height": 4.0
            },
            {
                "type": "text",
                "value": "¡GRACIAS POR SU COMPRA!\nConserve este comprobante para cambios o devoluciones.",
                "alignment": "center",
                "font_size": 7.5,
                "color": "#000000"
            }
        ]
    }"###;

    let doc_80mm: DocumentDefinitionAst = serde_json::from_str(json_ticket_80mm)?;
    let pdf_80mm_bytes = engine.render(&doc_80mm, None)?;
    let out_80mm_path = "ticket_pos_80mm.pdf";
    fs::write(out_80mm_path, &pdf_80mm_bytes)?;
    println!(" [OK] Ticket térmico 80mm generado con éxito: {}", out_80mm_path);
    println!("      Tamaño: {} bytes", pdf_80mm_bytes.len());

    // 2. Ticket POS Térmico compacto de 58mm
    let json_ticket_58mm = r###"{
        "page": {
            "size": "58mm",
            "margin": 6.0
        },
        "content": [
            {
                "type": "text",
                "value": "CAFETERÍA EXPRESS",
                "alignment": "center",
                "bold": true,
                "font_size": 11.0
            },
            {
                "type": "text",
                "value": "Ticket #00452  |  10:30 AM",
                "alignment": "center",
                "font_size": 7.0
            },
            {
                "type": "divider",
                "style": "dashed",
                "thickness": 0.8,
                "margin": 3.0
            },
            {
                "type": "table",
                "columns": [
                    { "title": "CANT", "field": "cant", "width": 20.0, "align": "left" },
                    { "title": "ITEM", "field": "desc", "flex": 1.0, "align": "left" },
                    { "title": "VALOR", "field": "total", "width": 38.0, "align": "right" }
                ],
                "data": [
                    { "cant": "1", "desc": "Café Americano", "total": "90.00" },
                    { "cant": "1", "desc": "Croissant Jamón", "total": "150.00" }
                ],
                "zebra": false,
                "border_width": 0.0,
                "font_size": 7.0,
                "padding_x": 0.5,
                "padding_y": 1.5
            },
            {
                "type": "divider",
                "style": "dashed",
                "thickness": 0.8,
                "margin": 3.0
            },
            {
                "type": "row",
                "items": [
                    { "flex": 1.0, "item": { "type": "text", "value": "TOTAL RD$:", "font_size": 9.0, "bold": true, "alignment": "right" } },
                    { "width": 45.0, "item": { "type": "text", "value": "$240.00", "font_size": 9.0, "bold": true, "alignment": "right" } }
                ]
            },
            {
                "type": "spacer",
                "height": 4.0
            },
            {
                "type": "qr",
                "value": "https://cafeteria.com/t/452",
                "size": 55.0,
                "alignment": "center"
            },
            {
                "type": "spacer",
                "height": 3.0
            },
            {
                "type": "text",
                "value": "¡Vuelva pronto!",
                "alignment": "center",
                "font_size": 7.0
            }
        ]
    }"###;

    let doc_58mm: DocumentDefinitionAst = serde_json::from_str(json_ticket_58mm)?;
    let pdf_58mm_bytes = engine.render(&doc_58mm, None)?;
    let out_58mm_path = "ticket_pos_58mm.pdf";
    fs::write(out_58mm_path, &pdf_58mm_bytes)?;
    println!(" [OK] Ticket térmico 58mm generado con éxito: {}", out_58mm_path);
    println!("      Tamaño: {} bytes", pdf_58mm_bytes.len());

    println!("============================================================");
    println!("  Ambos tickets POS generados exitosamente en rollo continuo.");
    println!("============================================================");

    Ok(())
}
