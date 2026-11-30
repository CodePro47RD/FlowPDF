use std::path::Path;
use rust_xlsxwriter::{Workbook as XlsxWorkbook, Worksheet};

/// Wrapper fluido de alto nivel para libros de Excel en Rust.
pub struct Workbook {
    pub(crate) inner: XlsxWorkbook,
    pub(crate) sheet_names: Vec<String>,
}

impl Workbook {
    pub fn new() -> Self {
        Self {
            inner: XlsxWorkbook::new(),
            sheet_names: Vec::new(),
        }
    }

    /// Genera un nombre de hoja garantizado como único, válido para Excel (máx 31 caracteres, sin caracteres ilegales).
    pub fn unique_sheet_name(&self, base_name: &str) -> String {
        let clean = sanitize_sheet_name(base_name);
        if !self.has_sheet_name(&clean) {
            return clean;
        }

        let mut counter = 2usize;
        loop {
            let suffix = format!(" ({})", counter);
            let max_base_len = 31usize.saturating_sub(suffix.len());
            let truncated_base: String = clean.chars().take(max_base_len).collect();
            let candidate = format!("{}{}", truncated_base, suffix);

            if !self.has_sheet_name(&candidate) {
                return candidate;
            }
            counter += 1;
        }
    }

    fn has_sheet_name(&self, name: &str) -> bool {
        self.sheet_names
            .iter()
            .any(|n| n.eq_ignore_ascii_case(name))
    }

    /// Añade una nueva hoja de trabajo al libro, asegurando un nombre único si se especifica.
    pub fn add_worksheet(&mut self, name: Option<&str>) -> Result<&mut Worksheet, String> {
        let final_name = if let Some(n) = name {
            self.unique_sheet_name(n)
        } else {
            self.unique_sheet_name(&format!("Hoja{}", self.sheet_names.len() + 1))
        };

        let worksheet = self.inner.add_worksheet();
        worksheet
            .set_name(&final_name)
            .map_err(|e| format!("Error setting worksheet name '{}': {}", final_name, e))?;

        self.sheet_names.push(final_name);
        Ok(worksheet)
    }

    /// Método fluido estilo ExcelJS: `wb.sheet("Ventas", |ws| { ... })`.
    pub fn sheet<F>(&mut self, name: &str, configure: F) -> Result<&mut Self, String>
    where
        F: FnOnce(&mut Worksheet) -> Result<(), String>,
    {
        let worksheet = self.add_worksheet(Some(name))?;
        configure(worksheet)?;
        Ok(self)
    }

    /// Guarda el libro completo en un buffer en memoria (`Vec<u8>`).
    pub fn save_to_buffer(&mut self) -> Result<Vec<u8>, String> {
        self.inner
            .save_to_buffer()
            .map_err(|e| format!("Excel save error: {}", e))
    }

    /// Guarda el libro en el disco en la ruta especificada.
    pub fn save<P: AsRef<Path>>(&mut self, path: P) -> Result<(), String> {
        self.inner
            .save(path)
            .map_err(|e| format!("Excel save error: {}", e))
    }
}

impl Default for Workbook {
    fn default() -> Self {
        Self::new()
    }
}

/// Sanea el nombre de una hoja para cumplir con las especificaciones de Excel:
/// - Máx 31 caracteres.
/// - No contiene: \ / ? * [ ] :
/// - No puede estar vacío (por defecto: "Hoja").
pub fn sanitize_sheet_name(name: &str) -> String {
    let mut cleaned: String = name
        .trim()
        .chars()
        .filter(|c| !matches!(*c, '\\' | '/' | '?' | '*' | '[' | ']' | ':'))
        .take(31)
        .collect();

    if cleaned.is_empty() {
        cleaned = "Hoja".to_string();
    }
    cleaned
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sheet_name_sanitization_and_uniqueness() {
        let mut wb = Workbook::new();
        let name1 = wb.unique_sheet_name("Reporte/Ventas*2026?");
        assert_eq!(name1, "ReporteVentas2026");

        wb.sheet_names.push(name1.clone());
        let name2 = wb.unique_sheet_name("ReporteVentas2026");
        assert_eq!(name2, "ReporteVentas2026 (2)");

        wb.sheet_names.push(name2.clone());
        let name3 = wb.unique_sheet_name("ReporteVentas2026");
        assert_eq!(name3, "ReporteVentas2026 (3)");

        // Verificación de límite de 31 caracteres con sufijo
        let long_name = "Este es un nombre sumamente largo para una hoja";
        let u_long = wb.unique_sheet_name(long_name);
        assert!(u_long.len() <= 31);
    }
}
