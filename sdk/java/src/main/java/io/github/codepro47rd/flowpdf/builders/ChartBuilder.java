package io.github.codepro47rd.flowpdf.builders;

import java.util.*;

public class ChartBuilder {
    private final Map<String, Object> chart = new LinkedHashMap<>();

    public ChartBuilder(String chartType) {
        chart.put("type", "chart");
        chart.put("chart_type", chartType);
        chart.put("width", 400.0);
        chart.put("height", 200.0);
        chart.put("theme", "light");
        chart.put("donut", false);
    }

    public ChartBuilder title(String title) {
        chart.put("title", title);
        return this;
    }

    public ChartBuilder labels(String... labels) {
        chart.put("labels", Arrays.asList(labels));
        return this;
    }

    public ChartBuilder categories(String... categories) {
        chart.put("categories", Arrays.asList(categories));
        return this;
    }

    public ChartBuilder values(Double... values) {
        chart.put("values", Arrays.asList(values));
        return this;
    }

    public ChartBuilder values(List<?> values) {
        chart.put("values", values);
        return this;
    }

    public ChartBuilder series(List<Map<String, Object>> series) {
        chart.put("series", series);
        return this;
    }

    public ChartBuilder addSeries(String name, List<Double> values, String color) {
        @SuppressWarnings("unchecked")
        List<Map<String, Object>> list = (List<Map<String, Object>>) chart.computeIfAbsent("series", k -> new ArrayList<>());
        Map<String, Object> s = new LinkedHashMap<>();
        s.put("name", name);
        s.put("values", values);
        if (color != null) s.put("color", color);
        list.add(s);
        return this;
    }

    public ChartBuilder size(double width, double height) {
        chart.put("width", width);
        chart.put("height", height);
        return this;
    }

    public ChartBuilder colors(String... colors) {
        chart.put("colors", Arrays.asList(colors));
        return this;
    }

    public ChartBuilder theme(String theme) {
        chart.put("theme", theme);
        return this;
    }

    public ChartBuilder donut(boolean donut) {
        chart.put("donut", donut);
        return this;
    }

    public ChartBuilder showLegend(boolean show) {
        chart.put("show_legend", show);
        return this;
    }

    public ChartBuilder showGrid(boolean show) {
        chart.put("show_grid", show);
        return this;
    }

    public ChartBuilder showValues(boolean show) {
        chart.put("show_values", show);
        return this;
    }

    public Map<String, Object> build() {
        return chart;
    }
}
