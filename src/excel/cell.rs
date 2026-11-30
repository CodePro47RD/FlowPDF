use serde::{Deserialize, Serialize};

/// Representa un valor de celda tipado fuertemente en Excel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CellValue {
    Text(String),
    Number(f64),
    Integer(i64),
    Boolean(bool),
    Date(String),
    Formula {
        formula: String,
        cached_result: Option<Box<CellValue>>,
    },
    Empty,
}

impl CellValue {
    pub fn is_empty(&self) -> bool {
        matches!(self, CellValue::Empty)
    }

    pub fn from_json(val: &serde_json::Value) -> Self {
        match val {
            serde_json::Value::Null => CellValue::Empty,
            serde_json::Value::Bool(b) => CellValue::Boolean(*b),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    CellValue::Integer(i)
                } else if let Some(f) = n.as_f64() {
                    CellValue::Number(f)
                } else {
                    CellValue::Text(n.to_string())
                }
            }
            serde_json::Value::String(s) => {
                let trimmed = s.trim();
                // Si parece una fórmula:
                if trimmed.starts_with('=') {
                    CellValue::Formula {
                        formula: trimmed.to_string(),
                        cached_result: None,
                    }
                } else {
                    CellValue::Text(s.clone())
                }
            }
            serde_json::Value::Array(_) | serde_json::Value::Object(_) => {
                CellValue::Text(val.to_string())
            }
        }
    }
}

impl From<&str> for CellValue {
    fn from(s: &str) -> Self {
        if s.starts_with('=') {
            CellValue::Formula {
                formula: s.to_string(),
                cached_result: None,
            }
        } else {
            CellValue::Text(s.to_string())
        }
    }
}

impl From<String> for CellValue {
    fn from(s: String) -> Self {
        CellValue::from(s.as_str())
    }
}

impl From<f64> for CellValue {
    fn from(n: f64) -> Self {
        CellValue::Number(n)
    }
}

impl From<f32> for CellValue {
    fn from(n: f32) -> Self {
        CellValue::Number(n as f64)
    }
}

impl From<i32> for CellValue {
    fn from(n: i32) -> Self {
        CellValue::Integer(n as i64)
    }
}

impl From<i64> for CellValue {
    fn from(n: i64) -> Self {
        CellValue::Integer(n)
    }
}

impl From<bool> for CellValue {
    fn from(b: bool) -> Self {
        CellValue::Boolean(b)
    }
}

/// Convierte una referencia alfanumérica tipo "A1" en coordenadas de índice base 0: `(row: u32, col: u16)`.
pub fn parse_cell_address(addr: &str) -> Option<(u32, u16)> {
    let clean = addr.trim().replace('$', "");
    let split_pos = clean.find(|c: char| c.is_ascii_digit())?;
    let col_str = &clean[..split_pos];
    let row_str = &clean[split_pos..];

    let row = row_str.parse::<u32>().ok()?.checked_sub(1)?;
    let col = col_str_to_index(col_str)?;

    Some((row, col))
}

/// Convierte un rango tipo "A1:D10" o "Sheet!A1:D10" en `(first_row, first_col, last_row, last_col)`.
pub fn parse_range_address(range_str: &str) -> Option<(u32, u16, u32, u16)> {
    let clean = if let Some(pos) = range_str.find('!') {
        &range_str[pos + 1..]
    } else {
        range_str
    };

    let mut parts = clean.split(':');
    let start_str = parts.next()?.trim();
    let end_str = parts.next()?.trim();

    let (r1, c1) = parse_cell_address(start_str)?;
    let (r2, c2) = parse_cell_address(end_str)?;

    Some((r1.min(r2), c1.min(c2), r1.max(r2), c1.max(c2)))
}

/// Convierte una coordenada `(row, col)` base 0 en una dirección tipo "A1".
pub fn row_col_to_cell(row: u32, col: u16) -> String {
    format!("{}{}", index_to_col_str(col), row + 1)
}

fn col_str_to_index(col_str: &str) -> Option<u16> {
    let mut index: u32 = 0;
    for c in col_str.chars() {
        if !c.is_ascii_alphabetic() {
            return None;
        }
        let val = c.to_ascii_uppercase() as u32 - 'A' as u32 + 1;
        index = index.checked_mul(26)?.checked_add(val)?;
    }
    let zero_based = index.checked_sub(1)?;
    if zero_based <= u16::MAX as u32 {
        Some(zero_based as u16)
    } else {
        None
    }
}

fn index_to_col_str(mut index: u16) -> String {
    let mut s = String::new();
    index += 1;
    while index > 0 {
        let rem = (index - 1) % 26;
        s.insert(0, (b'A' + rem as u8) as char);
        index = (index - 1) / 26;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cell_coordinates_parsing() {
        assert_eq!(parse_cell_address("A1"), Some((0, 0)));
        assert_eq!(parse_cell_address("B2"), Some((1, 1)));
        assert_eq!(parse_cell_address("Z1"), Some((0, 25)));
        assert_eq!(parse_cell_address("AA1"), Some((0, 26)));
        assert_eq!(parse_cell_address("$C$5"), Some((4, 2)));

        assert_eq!(row_col_to_cell(0, 0), "A1");
        assert_eq!(row_col_to_cell(1, 1), "B2");
        assert_eq!(row_col_to_cell(0, 25), "Z1");
        assert_eq!(row_col_to_cell(0, 26), "AA1");

        let (r1, c1, r2, c2) = parse_range_address("A1:D10").unwrap();
        assert_eq!((r1, c1, r2, c2), (0, 0, 9, 3));

        let (r1, c1, r2, c2) = parse_range_address("Datos!B2:F20").unwrap();
        assert_eq!((r1, c1, r2, c2), (1, 1, 19, 5));
    }
}
