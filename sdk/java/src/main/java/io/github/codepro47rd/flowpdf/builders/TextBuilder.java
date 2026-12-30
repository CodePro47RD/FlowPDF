package io.github.codepro47rd.flowpdf.builders;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;

public class TextBuilder {
    private final Map<String, Object> text = new LinkedHashMap<>();
    private final List<Map<String, Object>> spans = new ArrayList<>();

    public TextBuilder(String value) {
        text.put("type", "text");
        text.put("value", value != null ? value : "");
    }

    public TextBuilder style(String style) { text.put("style", style); return this; }
    public TextBuilder h1() { return style("h1"); }
    public TextBuilder h2() { return style("h2"); }
    public TextBuilder h3() { return style("h3"); }
    public TextBuilder body() { return style("body"); }
    public TextBuilder caption() { return style("caption"); }

    public TextBuilder align(String align) { text.put("alignment", align); return this; }
    public TextBuilder left() { return align("left"); }
    public TextBuilder center() { return align("center"); }
    public TextBuilder right() { return align("right"); }
    public TextBuilder justify() { return align("justify"); }

    public TextBuilder color(String hexOrName) { text.put("color", hexOrName); return this; }
    public TextBuilder fontSize(double size) { text.put("font_size", size); return this; }
    public TextBuilder bold(boolean bold) { text.put("bold", bold); return this; }
    public TextBuilder bold() { return bold(true); }
    public TextBuilder italic(boolean italic) { text.put("italic", italic); return this; }
    public TextBuilder italic() { return italic(true); }
    public TextBuilder underline(boolean underline) { text.put("underline", underline); return this; }
    public TextBuilder underline() { return underline(true); }

    public TextBuilder span(String value) { return span(value, s -> { }); }

    /** Agrega a continuación un tramo con su propio estilo, en el mismo párrafo. */
    public TextBuilder span(String value, Consumer<SpanBuilder> configure) {
        SpanBuilder b = new SpanBuilder(value);
        configure.accept(b);
        spans.add(b.span);
        return this;
    }

    public Map<String, Object> build() {
        Map<String, Object> result = new LinkedHashMap<>(text);
        if (!spans.isEmpty()) {
            result.put("spans", new ArrayList<>(spans));
        }
        return result;
    }

    /** Estilo de un tramo; lo que no se indica se hereda del texto. */
    public static class SpanBuilder {
        private final Map<String, Object> span = new LinkedHashMap<>();

        private SpanBuilder(String value) { span.put("value", value != null ? value : ""); }

        public SpanBuilder bold(boolean bold) { span.put("bold", bold); return this; }
        public SpanBuilder bold() { return bold(true); }
        public SpanBuilder italic(boolean italic) { span.put("italic", italic); return this; }
        public SpanBuilder italic() { return italic(true); }
        public SpanBuilder color(String hexOrName) { span.put("color", hexOrName); return this; }
        public SpanBuilder font(String fontName) { span.put("font", fontName); return this; }
    }
}
