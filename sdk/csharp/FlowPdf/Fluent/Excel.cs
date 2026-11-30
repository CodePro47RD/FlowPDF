using System;
using System.Collections.Generic;
using System.IO;
using System.Text.Json;
using System.Text.RegularExpressions;
using FlowPdf.Models;
using FlowPdf.Native;

namespace FlowPdf.Fluent
{
    public class ExcelWorkbook
    {
        public ExcelWorkbookDefinition Definition { get; } = new();
        private readonly Dictionary<string, ExcelWorksheet> _sheetMap = new(StringComparer.OrdinalIgnoreCase);

        public ExcelWorkbook() { }

        public static ExcelWorkbook Create() => new();

        public ExcelWorkbook Author(string author)
        {
            Definition.Author = author;
            return this;
        }

        public ExcelWorkbook Title(string title)
        {
            Definition.Title = title;
            return this;
        }

        public ExcelWorkbook Company(string company)
        {
            Definition.Company = company;
            return this;
        }

        public string UniqueSheetName(string? candidate = null)
        {
            string b = string.IsNullOrWhiteSpace(candidate) ? "Sheet1" : candidate.Trim();
            b = Regex.Replace(b, @"[:\\/?*\[\]]", " ");
            if (string.IsNullOrWhiteSpace(b)) b = "Sheet1";
            if (b.Length > 31) b = b.Substring(0, 31).Trim();

            if (!_sheetMap.ContainsKey(b))
                return b;

            int counter = 2;
            while (true)
            {
                string suffix = $" ({counter})";
                int maxBaseLen = 31 - suffix.Length;
                string prefix = b.Length > maxBaseLen ? b.Substring(0, maxBaseLen).Trim() : b;
                string candidateName = $"{prefix}{suffix}";
                if (!_sheetMap.ContainsKey(candidateName))
                    return candidateName;
                counter++;
            }
        }

        public ExcelWorksheet AddWorksheet(string? name = null)
        {
            string safeName = UniqueSheetName(name);
            var sheetDef = new ExcelSheetDefinition { Name = safeName };
            Definition.Sheets.Add(sheetDef);
            var ws = new ExcelWorksheet(sheetDef, this);
            _sheetMap[safeName] = ws;
            return ws;
        }

        public ExcelWorksheet Sheet(string name, Action<ExcelWorksheet>? configure = null)
        {
            if (!_sheetMap.TryGetValue(name.Trim(), out var ws))
            {
                ws = AddWorksheet(name);
            }
            configure?.Invoke(ws);
            return ws;
        }

        public byte[] Render()
        {
            string json = JsonSerializer.Serialize(Definition, new JsonSerializerOptions
            {
                DefaultIgnoreCondition = System.Text.Json.Serialization.JsonIgnoreCondition.WhenWritingNull
            });
            return FlowPdfEngine.RenderXlsx(json);
        }

        public void Save(string path)
        {
            byte[] bytes = Render();
            File.WriteAllBytes(path, bytes);
        }
    }

    public class ExcelWorksheet
    {
        public ExcelSheetDefinition Definition { get; }
        private readonly ExcelWorkbook _workbook;
        private uint _currentRowIndex = 0;

        public ExcelWorksheet(ExcelSheetDefinition definition, ExcelWorkbook workbook)
        {
            Definition = definition;
            _workbook = workbook;
        }

        public string Name => Definition.Name;

        public ExcelWorksheet TabColor(string hexColor)
        {
            Definition.TabColor = hexColor;
            return this;
        }

        public ExcelWorksheet Freeze(uint rows = 0, ushort cols = 0)
        {
            Definition.Freeze = new ExcelFreezeDefinition { Rows = rows, Cols = cols };
            return this;
        }

        public ExcelWorksheet Autofit(bool enabled = true)
        {
            Definition.Autofit = enabled;
            return this;
        }

        public ExcelWorksheet ShowGridlines(bool show = true)
        {
            Definition.ShowGridlines = show;
            return this;
        }

        public ExcelWorksheet MergeCells(string range)
        {
            Definition.Merges.Add(range);
            return this;
        }

        public ExcelWorksheet SetColumns(params ExcelColumnDefinition[] columns)
        {
            Definition.Columns = new List<ExcelColumnDefinition>(columns);
            for (ushort i = 0; i < Definition.Columns.Count; i++)
            {
                if (Definition.Columns[i].Index == null)
                    Definition.Columns[i].Index = i;
            }
            return this;
        }

        public ExcelWorksheet AddRow(params object?[] values)
        {
            return AddRowWithOptions(values, null, null);
        }

        public ExcelWorksheet AddRowWithOptions(object?[] values, double? height = null, ExcelStyleDefinition? style = null)
        {
            var row = new ExcelRowDefinition
            {
                Index = _currentRowIndex++,
                Height = height
            };

            for (ushort colIdx = 0; colIdx < values.Length; colIdx++)
            {
                var val = values[colIdx];
                if (val is ExcelCellDefinition cellDef)
                {
                    cellDef.Col ??= colIdx;
                    cellDef.Style ??= style;
                    row.Cells.Add(cellDef);
                }
                else
                {
                    row.Cells.Add(new ExcelCellDefinition
                    {
                        Col = colIdx,
                        Value = val,
                        Style = style
                    });
                }
            }

            Definition.Rows.Add(row);
            return this;
        }

        public ExcelWorksheet SetCell(string address, object? value, ExcelStyleDefinition? style = null)
        {
            Definition.Cells.Add(new ExcelCellDefinition
            {
                Address = address,
                Value = value,
                Style = style
            });
            return this;
        }

        public ExcelWorksheet SetFormula(string address, string formula, object? cachedResult = null, ExcelStyleDefinition? style = null)
        {
            Definition.Cells.Add(new ExcelCellDefinition
            {
                Address = address,
                Formula = formula,
                CachedResult = cachedResult,
                Style = style
            });
            return this;
        }

        public ExcelWorksheet AddTable(ExcelTableDefinition table)
        {
            Definition.Tables.Add(table);
            return this;
        }

        public ExcelWorksheet AddChart(ExcelChartDefinition chart)
        {
            Definition.Charts.Add(chart);
            return this;
        }
    }
}
