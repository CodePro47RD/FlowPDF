//! Texto con varios estilos en un mismo párrafo (`spans`) y texto justificado.

use flowpdf::ast::DocumentDefinitionAst;
use flowpdf::encoding::unicode_to_winansi_hex;
use flowpdf::excel_engine::ExcelEngine;
use flowpdf::metrics::helvetica_width;
use flowpdf::pdf_engine::PdfEngine;
use flowpdf::word_engine::WordEngine;
use lopdf::Document;
use serde_json::{json, Value};
use std::io::{Cursor, Read};

const MARGEN: f32 = 40.0;
const ANCHO: f32 = 612.0 - 2.0 * MARGEN; // Letter

fn ast(content: Value) -> DocumentDefinitionAst {
    serde_json::from_value(json!({ "page": { "size": "Letter", "margin": MARGEN }, "content": content })).expect("AST válido")
}

/// Contenido de la primera página y su texto extraído.
fn pdf(content: Value, data: Option<&Value>) -> (String, String) {
    let bytes = PdfEngine::new().render(&ast(content), data).expect("render");
    let doc = Document::load_mem(&bytes).unwrap();
    let id = doc.get_pages()[&1];
    let contenido = String::from_utf8_lossy(&doc.get_page_content(id).unwrap()).into_owned();
    (contenido, doc.extract_text(&[1]).unwrap())
}

fn parte_del_zip(bytes: Vec<u8>, nombre: &str) -> String {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    zip.by_name(nombre).unwrap().read_to_string(&mut s).unwrap();
    s
}

fn lineas(contenido: &str) -> Vec<&str> {
    contenido.lines().filter(|l| l.starts_with("BT")).collect()
}

/// Ancho con que el visor dibuja una línea: el de sus textos más `Tw` por cada espacio.
fn ancho_dibujado(linea: &str, size: f32) -> f32 {
    let t: Vec<&str> = linea.split_whitespace().collect();
    let tw: f32 = t.iter().position(|x| *x == "Tw").map(|i| t[i - 1].parse().unwrap()).unwrap_or(0.0);
    let mut bold = false;
    let mut total = 0.0;
    for (i, tok) in t.iter().enumerate() {
        match *tok {
            "Tf" => bold = t[i - 2] == "/F2",
            "Tj" => {
                let hex = t[i - 1].trim_matches(|c| c == '<' || c == '>');
                let texto: String = (0..hex.len()).step_by(2).map(|k| u8::from_str_radix(&hex[k..k + 2], 16).unwrap() as char).collect();
                total += helvetica_width(&texto, size, bold) + tw * texto.matches(' ').count() as f32;
            }
            _ => {}
        }
    }
    total
}

#[test]
fn cada_tramo_lleva_su_estilo_y_la_linea_se_extrae_completa() {
    let datos = json!({ "numero": "A-1042" });
    let (c, texto) = pdf(
        json!({
            "type": "text", "value": "El pedido ",
            "spans": [
                { "value": "{{ numero }}", "bold": true },
                { "value": " se entrega el " },
                { "value": "lunes", "bold": true, "color": "#FF0000" },
                { "value": "." }
            ]
        }),
        Some(&datos),
    );

    assert_eq!(lineas(&c).len(), 1, "un solo bloque de texto por línea");
    let negrita = |t: &str, rgb: &str| format!("/F2 10 Tf {rgb} rg {} Tj", unicode_to_winansi_hex(t));
    assert!(c.contains(&negrita("A-1042", "0.150 0.150 0.150")), "{c}");
    assert!(c.contains(&negrita("lunes", "1.000 0.000 0.000")), "{c}");
    assert!(c.contains(&format!("/F1 10 Tf 0.150 0.150 0.150 rg {} Tj", unicode_to_winansi_hex(" se entrega el "))), "{c}");
    assert_eq!(texto.trim(), "El pedido A-1042 se entrega el lunes.");
}

#[test]
fn una_palabra_repartida_entre_tramos_no_se_separa_al_partir_la_linea() {
    // "(ABC)" cabe solo en la línea siguiente: sus tres tramos bajan juntos
    let (c, texto) = pdf(
        json!({
            "type": "container", "width": 60.0,
            "child": {
                "type": "text", "value": "Referencia (",
                "spans": [{ "value": "ABC", "bold": true }, { "value": ")" }]
            }
        }),
        None,
    );
    assert_eq!(lineas(&c).len(), 2, "{c}");
    assert_eq!(texto.trim().lines().collect::<Vec<_>>(), ["Referencia", "(ABC)"]);
}

#[test]
fn un_texto_sin_tramos_se_dibuja_como_antes() {
    let (c, _) = pdf(json!({ "type": "text", "value": "Hola  mundo" }), None);
    assert_eq!(
        lineas(&c),
        [format!("BT /F1 10 Tf 0.150 0.150 0.150 rg 1 0 0 1 40.00 742.00 Tm {} Tj ET", unicode_to_winansi_hex("Hola mundo"))]
    );
}

#[test]
fn el_texto_justificado_llega_al_margen_salvo_la_ultima_linea() {
    let relleno = "Texto de ejemplo con palabras de distinto largo para llenar varias líneas del párrafo. ".repeat(4);
    for spans in [json!([]), json!([{ "value": "Un tramo en negrita que también se reparte. ", "bold": true }, { "value": relleno }])] {
        let (c, texto) = pdf(json!({ "type": "text", "value": relleno, "alignment": "justify", "spans": spans }), None);
        let l = lineas(&c);
        assert!(l.len() >= 3);
        for linea in &l[..l.len() - 1] {
            let w = ancho_dibujado(linea, 10.0);
            assert!((w - ANCHO).abs() < 0.05, "mide {w} de {ANCHO}");
            assert!(linea.ends_with("0 Tw ET"), "el espaciado no pasa al texto siguiente");
        }
        assert!(!l[l.len() - 1].contains("Tw"));
        assert_eq!(texto.trim().lines().count(), l.len(), "las palabras no se separan al extraer");
    }
}

#[test]
fn word_conserva_el_estilo_de_cada_tramo_y_justifica() {
    let doc = ast(json!({
        "type": "text", "value": "El pedido ", "alignment": "justify",
        "spans": [{ "value": "A-1042", "bold": true }, { "value": " va incluido.", "italic": true }]
    }));
    let xml = parte_del_zip(WordEngine::new().render(&doc, None).unwrap(), "word/document.xml");
    let run = |t: &str| {
        let fin = xml.find(&format!(">{t}</w:t>")).unwrap_or_else(|| panic!("falta {t} en {xml}"));
        &xml[xml[..fin].rfind("<w:r>").unwrap()..fin]
    };
    assert!(xml.contains("<w:jc w:val=\"both\""), "{xml}");
    assert!(!run("El pedido ").contains("<w:b "));
    assert!(run("A-1042").contains("<w:b "));
    assert!(run(" va incluido.").contains("<w:i ") && !run(" va incluido.").contains("<w:b "));
}

#[test]
fn excel_conserva_el_estilo_de_cada_tramo_en_la_celda() {
    let texto = json!({ "type": "text", "value": "El pedido ", "spans": [{ "value": "A-1042", "bold": true }] });
    let tabla = json!({ "type": "table", "columns": [{ "title": "A", "field": "a" }, { "title": "B", "field": "b" }], "data": [{ "a": "1", "b": "2" }] });
    // Celda simple y celda combinada sobre las columnas de una tabla
    for contenido in [texto.clone(), json!([texto, tabla])] {
        let bytes = ExcelEngine::new().render(&ast(contenido), None).unwrap();
        let xml = parte_del_zip(bytes, "xl/sharedStrings.xml");
        let i = xml.find("El pedido ").unwrap_or_else(|| panic!("{xml}"));
        let f = xml.find("A-1042").unwrap();
        assert!(!xml[..i].contains("<b/>") && xml[i..f].contains("<b/>"), "{xml}");
    }
}
