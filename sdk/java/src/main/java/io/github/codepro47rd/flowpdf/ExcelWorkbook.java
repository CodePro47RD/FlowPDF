package io.github.codepro47rd.flowpdf;

import java.io.FileOutputStream;
import java.io.IOException;
import java.util.*;
import java.util.function.Consumer;

/**
 * Representa un libro de trabajo de Excel (XLSX) con soporte multi-hoja,
 * tablas nativas con filtros, gráficos editables DrawingML, fórmulas y formato de celdas.
 */
public class ExcelWorkbook {
    private final Map<String, Object> definition = new LinkedHashMap<>();
    private final List<Map<String, Object>> sheets = new ArrayList<>();
    private final Map<String, ExcelWorksheet> sheetMap = new HashMap<>();

    public ExcelWorkbook() {
        definition.put("sheets", sheets);
    }

    public static ExcelWorkbook create() {
        return new ExcelWorkbook();
    }

    public ExcelWorkbook author(String author) {
        definition.put("author", author);
        return this;
    }

    public ExcelWorkbook title(String title) {
        definition.put("title", title);
        return this;
    }

    public ExcelWorkbook company(String company) {
        definition.put("company", company);
        return this;
    }

    public String uniqueSheetName(String candidate) {
        String base = (candidate == null || candidate.trim().isEmpty()) ? "Sheet1" : candidate.trim();
        base = base.replaceAll("[:\\\\/?*\\[\\]]", " ").trim();
        if (base.isEmpty()) base = "Sheet1";
        if (base.length() > 31) base = base.substring(0, 31).trim();

        if (!sheetMap.containsKey(base.toLowerCase())) {
            return base;
        }

        int counter = 2;
        while (true) {
            String suffix = " (" + counter + ")";
            int maxBase = 31 - suffix.length();
            String prefix = base.length() > maxBase ? base.substring(0, maxBase).trim() : base;
            String candidateName = prefix + suffix;
            if (!sheetMap.containsKey(candidateName.toLowerCase())) {
                return candidateName;
            }
            counter++;
        }
    }

    public ExcelWorksheet addWorksheet(String name) {
        String safeName = uniqueSheetName(name);
        Map<String, Object> sheetDef = new LinkedHashMap<>();
        sheetDef.put("name", safeName);
        sheetDef.put("columns", new ArrayList<Map<String, Object>>());
        sheetDef.put("rows", new ArrayList<Map<String, Object>>());
        sheetDef.put("cells", new ArrayList<Map<String, Object>>());
        sheetDef.put("tables", new ArrayList<Map<String, Object>>());
        sheetDef.put("charts", new ArrayList<Map<String, Object>>());
        sheetDef.put("merges", new ArrayList<String>());
        sheetDef.put("autofit", false);

        sheets.add(sheetDef);
        ExcelWorksheet ws = new ExcelWorksheet(sheetDef, this);
        sheetMap.put(safeName.toLowerCase(), ws);
        return ws;
    }

    public ExcelWorksheet addWorksheet() {
        return addWorksheet(null);
    }

    public ExcelWorksheet sheet(String name, Consumer<ExcelWorksheet> configure) {
        String key = (name == null ? "" : name.trim()).toLowerCase();
        ExcelWorksheet ws = sheetMap.get(key);
        if (ws == null) {
            ws = addWorksheet(name);
        }
        if (configure != null) {
            configure.accept(ws);
        }
        return ws;
    }

    public ExcelWorksheet sheet(String name) {
        return sheet(name, null);
    }

    public Map<String, Object> build() {
        return new LinkedHashMap<>(definition);
    }

    public String toJson() {
        return ReportDocument.toJson(this.build());
    }

    public byte[] render() {
        return FlowPdfEngine.renderXlsx(toJson(), null);
    }

    public void save(String filePath) throws IOException {
        byte[] bytes = render();
        try (FileOutputStream fos = new FileOutputStream(filePath)) {
            fos.write(bytes);
        }
    }
}
