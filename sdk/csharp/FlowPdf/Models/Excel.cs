using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace FlowPdf.Models
{
    public class ExcelStyleDefinition
    {
        [JsonPropertyName("bold")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public bool? Bold { get; set; }

        [JsonPropertyName("italic")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public bool? Italic { get; set; }

        [JsonPropertyName("underline")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public bool? Underline { get; set; }

        [JsonPropertyName("font_name")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? FontName { get; set; }

        [JsonPropertyName("font_size")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public double? FontSize { get; set; }

        [JsonPropertyName("font_color")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? FontColor { get; set; }

        [JsonPropertyName("background")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Background { get; set; }

        [JsonPropertyName("num_fmt")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? NumFmt { get; set; }

        [JsonPropertyName("align_h")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? AlignH { get; set; }

        [JsonPropertyName("align_v")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? AlignV { get; set; }

        [JsonPropertyName("wrap_text")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public bool? WrapText { get; set; }

        [JsonPropertyName("border")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Border { get; set; }

        [JsonPropertyName("border_color")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? BorderColor { get; set; }
    }

    public class ExcelCellDefinition
    {
        [JsonPropertyName("row")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public uint? Row { get; set; }

        [JsonPropertyName("col")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public ushort? Col { get; set; }

        [JsonPropertyName("address")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Address { get; set; }

        [JsonPropertyName("value")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public object? Value { get; set; }

        [JsonPropertyName("formula")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Formula { get; set; }

        [JsonPropertyName("cached_result")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public object? CachedResult { get; set; }

        [JsonPropertyName("style")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public ExcelStyleDefinition? Style { get; set; }
    }

    public class ExcelRowDefinition
    {
        [JsonPropertyName("index")]
        public uint Index { get; set; }

        [JsonPropertyName("height")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public double? Height { get; set; }

        [JsonPropertyName("hidden")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public bool? Hidden { get; set; }

        [JsonPropertyName("cells")]
        public List<ExcelCellDefinition> Cells { get; set; } = new();
    }

    public class ExcelColumnDefinition
    {
        [JsonPropertyName("index")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public ushort? Index { get; set; }

        [JsonPropertyName("width")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public double? Width { get; set; }

        [JsonPropertyName("num_fmt")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? NumFmt { get; set; }

        [JsonPropertyName("hidden")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public bool? Hidden { get; set; }

        [JsonPropertyName("style")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public ExcelStyleDefinition? Style { get; set; }
    }

    public class ExcelFreezeDefinition
    {
        [JsonPropertyName("rows")]
        public uint Rows { get; set; }

        [JsonPropertyName("cols")]
        public ushort Cols { get; set; }
    }

    public class ExcelTableColumnDefinition
    {
        [JsonPropertyName("name")]
        public string Name { get; set; } = string.Empty;

        [JsonPropertyName("total_function")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? TotalFunction { get; set; }

        [JsonPropertyName("formula")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Formula { get; set; }
    }

    public class ExcelTableDefinition
    {
        [JsonPropertyName("range")]
        public string Range { get; set; } = string.Empty;

        [JsonPropertyName("name")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Name { get; set; }

        [JsonPropertyName("style")]
        public string Style { get; set; } = "Medium9";

        [JsonPropertyName("autofilter")]
        public bool Autofilter { get; set; } = true;

        [JsonPropertyName("totals_row")]
        public bool TotalsRow { get; set; }

        [JsonPropertyName("columns")]
        public List<ExcelTableColumnDefinition> Columns { get; set; } = new();
    }

    public class ExcelRangeRefDefinition
    {
        [JsonPropertyName("sheet")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Sheet { get; set; }

        [JsonPropertyName("range")]
        public string Range { get; set; } = string.Empty;
    }

    public class ExcelChartSeriesDefinition
    {
        [JsonPropertyName("name")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Name { get; set; }

        [JsonPropertyName("name_range")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public ExcelRangeRefDefinition? NameRange { get; set; }

        [JsonPropertyName("sheet")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Sheet { get; set; }

        [JsonPropertyName("range")]
        public string Range { get; set; } = string.Empty;

        [JsonPropertyName("secondary_axis")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public bool? SecondaryAxis { get; set; }
    }

    public class ExcelChartPositionDefinition
    {
        [JsonPropertyName("row")]
        public uint Row { get; set; } = 1;

        [JsonPropertyName("col")]
        public ushort Col { get; set; } = 5;

        [JsonPropertyName("row_offset")]
        public uint RowOffset { get; set; }

        [JsonPropertyName("col_offset")]
        public uint ColOffset { get; set; }
    }

    public class ExcelChartSizeDefinition
    {
        [JsonPropertyName("width")]
        public uint Width { get; set; } = 480;

        [JsonPropertyName("height")]
        public uint Height { get; set; } = 288;
    }

    public class ExcelChartDefinition
    {
        [JsonPropertyName("type")]
        public string Type { get; set; } = "column";

        [JsonPropertyName("title")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Title { get; set; }

        [JsonPropertyName("position")]
        public ExcelChartPositionDefinition Position { get; set; } = new();

        [JsonPropertyName("size")]
        public ExcelChartSizeDefinition Size { get; set; } = new();

        [JsonPropertyName("categories")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public ExcelRangeRefDefinition? Categories { get; set; }

        [JsonPropertyName("series")]
        public List<ExcelChartSeriesDefinition> Series { get; set; } = new();

        [JsonPropertyName("x_axis")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? XAxis { get; set; }

        [JsonPropertyName("y_axis")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? YAxis { get; set; }

        [JsonPropertyName("show_legend")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public bool? ShowLegend { get; set; }

        [JsonPropertyName("style")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public byte? Style { get; set; }
    }

    public class ExcelSheetDefinition
    {
        [JsonPropertyName("name")]
        public string Name { get; set; } = string.Empty;

        [JsonPropertyName("tab_color")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? TabColor { get; set; }

        [JsonPropertyName("freeze")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public ExcelFreezeDefinition? Freeze { get; set; }

        [JsonPropertyName("columns")]
        public List<ExcelColumnDefinition> Columns { get; set; } = new();

        [JsonPropertyName("rows")]
        public List<ExcelRowDefinition> Rows { get; set; } = new();

        [JsonPropertyName("cells")]
        public List<ExcelCellDefinition> Cells { get; set; } = new();

        [JsonPropertyName("tables")]
        public List<ExcelTableDefinition> Tables { get; set; } = new();

        [JsonPropertyName("charts")]
        public List<ExcelChartDefinition> Charts { get; set; } = new();

        [JsonPropertyName("merges")]
        public List<string> Merges { get; set; } = new();

        [JsonPropertyName("autofit")]
        public bool Autofit { get; set; }

        [JsonPropertyName("show_gridlines")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public bool? ShowGridlines { get; set; }
    }

    public class ExcelWorkbookDefinition
    {
        [JsonPropertyName("title")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Title { get; set; }

        [JsonPropertyName("author")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Author { get; set; }

        [JsonPropertyName("company")]
        [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
        public string? Company { get; set; }

        [JsonPropertyName("sheets")]
        public List<ExcelSheetDefinition> Sheets { get; set; } = new();
    }
}
