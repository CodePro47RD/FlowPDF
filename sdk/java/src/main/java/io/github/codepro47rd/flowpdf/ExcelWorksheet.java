package io.github.codepro47rd.flowpdf;

import java.util.*;

/**
 * Representa una hoja individual de cálculo en ExcelWorkbook.
 */
public class ExcelWorksheet {
    private final Map<String, Object> definition;
    private final ExcelWorkbook workbook;
    private int currentRowIndex = 0;

    public ExcelWorksheet(Map<String, Object> definition, ExcelWorkbook workbook) {
        this.definition = definition;
        this.workbook = workbook;
    }

    public String getName() {
        return (String) definition.get("name");
    }

    public ExcelWorksheet tabColor(String hexColor) {
        definition.put("tab_color", hexColor);
        return this;
    }

    public ExcelWorksheet freeze(int rows, int cols) {
        Map<String, Object> freeze = new LinkedHashMap<>();
        freeze.put("rows", rows);
        freeze.put("cols", cols);
        definition.put("freeze", freeze);
        return this;
    }

    public ExcelWorksheet freeze(int rows) {
        return freeze(rows, 0);
    }

    public ExcelWorksheet autofit(boolean enabled) {
        definition.put("autofit", enabled);
        return this;
    }

    public ExcelWorksheet autofit() {
        return autofit(true);
    }

    public ExcelWorksheet showGridlines(boolean show) {
        definition.put("show_gridlines", show);
        return this;
    }

    @SuppressWarnings("unchecked")
    public ExcelWorksheet mergeCells(String cellRange) {
        List<String> merges = (List<String>) definition.computeIfAbsent("merges", k -> new ArrayList<String>());
        merges.add(cellRange);
        return this;
    }

    public ExcelWorksheet setColumns(List<Map<String, Object>> columns) {
        for (int i = 0; i < columns.size(); i++) {
            columns.get(i).putIfAbsent("index", i);
        }
        definition.put("columns", columns);
        return this;
    }

    @SuppressWarnings("unchecked")
    public ExcelWorksheet addRow(List<?> values, Double height, Map<String, Object> style) {
        int rowIdx = currentRowIndex++;
        List<Map<String, Object>> cells = new ArrayList<>();

        for (int colIdx = 0; colIdx < values.size(); colIdx++) {
            Object item = values.get(colIdx);
            if (item instanceof Map && (((Map<?, ?>) item).containsKey("value") || ((Map<?, ?>) item).containsKey("formula"))) {
                Map<String, Object> cell = new LinkedHashMap<>((Map<String, Object>) item);
                cell.putIfAbsent("col", colIdx);
                if (style != null) cell.putIfAbsent("style", style);
                cells.add(cell);
            } else {
                Map<String, Object> cell = new LinkedHashMap<>();
                cell.put("col", colIdx);
                cell.put("value", item);
                if (style != null) cell.put("style", style);
                cells.add(cell);
            }
        }

        Map<String, Object> row = new LinkedHashMap<>();
        row.put("index", rowIdx);
        if (height != null) row.put("height", height);
        row.put("cells", cells);

        List<Map<String, Object>> rows = (List<Map<String, Object>>) definition.computeIfAbsent("rows", k -> new ArrayList<Map<String, Object>>());
        rows.add(row);
        return this;
    }

    public ExcelWorksheet addRow(Object... values) {
        return addRow(Arrays.asList(values), null, null);
    }

    public ExcelWorksheet addRow(List<?> values) {
        return addRow(values, null, null);
    }

    @SuppressWarnings("unchecked")
    public ExcelWorksheet setCell(String address, Object value, Map<String, Object> style) {
        Map<String, Object> cell = new LinkedHashMap<>();
        cell.put("address", address);
        cell.put("value", value);
        if (style != null) cell.put("style", style);

        List<Map<String, Object>> cells = (List<Map<String, Object>>) definition.computeIfAbsent("cells", k -> new ArrayList<Map<String, Object>>());
        cells.add(cell);
        return this;
    }

    public ExcelWorksheet setCell(String address, Object value) {
        return setCell(address, value, null);
    }

    @SuppressWarnings("unchecked")
    public ExcelWorksheet setFormula(String address, String formula, Object cachedResult, Map<String, Object> style) {
        Map<String, Object> cell = new LinkedHashMap<>();
        cell.put("address", address);
        cell.put("formula", formula);
        if (cachedResult != null) cell.put("cached_result", cachedResult);
        if (style != null) cell.put("style", style);

        List<Map<String, Object>> cells = (List<Map<String, Object>>) definition.computeIfAbsent("cells", k -> new ArrayList<Map<String, Object>>());
        cells.add(cell);
        return this;
    }

    public ExcelWorksheet setFormula(String address, String formula, Object cachedResult) {
        return setFormula(address, formula, cachedResult, null);
    }

    public ExcelWorksheet setFormula(String address, String formula) {
        return setFormula(address, formula, null, null);
    }

    @SuppressWarnings("unchecked")
    public ExcelWorksheet addTable(Map<String, Object> tableDef) {
        List<Map<String, Object>> tables = (List<Map<String, Object>>) definition.computeIfAbsent("tables", k -> new ArrayList<Map<String, Object>>());
        tables.add(tableDef);
        return this;
    }

    @SuppressWarnings("unchecked")
    public ExcelWorksheet addChart(Map<String, Object> chartDef) {
        List<Map<String, Object>> charts = (List<Map<String, Object>>) definition.computeIfAbsent("charts", k -> new ArrayList<Map<String, Object>>());
        charts.add(chartDef);
        return this;
    }
}
