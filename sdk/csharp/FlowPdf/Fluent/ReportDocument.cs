using System;
using System.Collections.Generic;
using System.IO;
using System.Threading;
using System.Threading.Tasks;
using FlowPdf.Models;
using FlowPdf.Native;
using FlowPdf.Client;

namespace FlowPdf.Fluent
{
    public class ReportDocument
    {
        private readonly DocumentDefinition _document = new();

        public static ReportDocument Create(Action<PageSettingsBuilder>? configure = null)
        {
            var doc = new ReportDocument();
            if (configure != null)
            {
                var builder = new PageSettingsBuilder();
                configure(builder);
                doc._document.Page = builder.Build();
            }
            return doc;
        }

        public ReportDocument Page(Action<PageSettingsBuilder> configure)
        {
            var builder = new PageSettingsBuilder();
            configure(builder);
            _document.Page = builder.Build();
            return this;
        }

        public ReportDocument Header(Action<SingleContainerBuilder> configure)
        {
            var builder = new SingleContainerBuilder();
            configure(builder);
            _document.Header = builder.Build();
            return this;
        }

        public ReportDocument Header(ComponentDefinition component)
        {
            _document.Header = component;
            return this;
        }

        public ReportDocument Content(Action<ColumnBuilder> configure)
        {
            var builder = new ColumnBuilder();
            configure(builder);
            _document.Content = builder.Build();
            return this;
        }

        public ReportDocument Content(ComponentDefinition component)
        {
            _document.Content = component;
            return this;
        }

        public ReportDocument Footer(Action<SingleContainerBuilder> configure)
        {
            var builder = new SingleContainerBuilder();
            configure(builder);
            _document.Footer = builder.Build();
            return this;
        }

        public ReportDocument Footer(ComponentDefinition component)
        {
            _document.Footer = component;
            return this;
        }

        public ReportDocument AddFont(string name, string? path = null, string? base64Data = null)
        {
            _document.Fonts ??= new List<CustomFontDefinition>();
            _document.Fonts.Add(new CustomFontDefinition { Name = name, Path = path, Data = base64Data });
            return this;
        }

        public ReportDocument Watermark(
            string text,
            float? x = null,
            float? y = null,
            string? position = null,
            float rotation = -45.0f,
            float opacity = 0.15f,
            float fontSize = 54.0f,
            string? color = null,
            bool background = true)
        {
            _document.Watermark = new WatermarkDefinition
            {
                Text = text,
                X = x,
                Y = y,
                Position = position,
                Rotation = rotation,
                Opacity = opacity,
                FontSize = fontSize,
                Color = color,
                Background = background,
            };
            return this;
        }

        public static bool RegisterFont(string name, byte[] fontBytes)
        {
            return FlowPdfEngine.RegisterFont(name, fontBytes);
        }

        public DocumentDefinition Build() => _document;

        /// <summary>
        /// Renders the document to a PDF byte array in-process using the native Rust Core engine.
        /// Ultra-fast execution (~5ms) with zero network overhead.
        /// </summary>
        public byte[] GeneratePdf(object? data = null)
        {
            return FlowPdfEngine.RenderPdf(_document, data);
        }

        /// <summary>
        /// Renders the document to an Excel (.xlsx) byte array in-process using the native Rust Core engine.
        /// </summary>
        public byte[] GenerateXlsx(object? data = null)
        {
            return FlowPdfEngine.RenderXlsx(_document, data);
        }

        /// <summary>
        /// Renders the document to a Word (.docx) byte array in-process using the native Rust Core engine.
        /// </summary>
        public byte[] GenerateDocx(object? data = null)
        {
            return FlowPdfEngine.RenderDocx(_document, data);
        }

        /// <summary>
        /// Renders the document to the specified format ("pdf", "xlsx", "docx").
        /// </summary>
        public byte[] Generate(string format, object? data = null)
        {
            return FlowPdfEngine.Render(_document, data, format);
        }

        /// <summary>
        /// Renders the document to a PDF file on disk using the native Rust Core engine.
        /// </summary>
        public void GeneratePdf(string filePath, object? data = null)
        {
            var pdfBytes = GeneratePdf(data);
            File.WriteAllBytes(filePath, pdfBytes);
        }

        /// <summary>
        /// Renders the document remotely via the FlowPDF HTTP/REST server cluster.
        /// </summary>
        public Task<byte[]> GeneratePdfRemoteAsync(FlowPdfClient client, object? data = null, CancellationToken cancellationToken = default)
        {
            return client.GeneratePdfAsync(_document, data, cancellationToken);
        }

        /// <summary>
        /// Extracts text from a PDF byte array using the native Rust Core engine.
        /// </summary>
        public static string ExtractText(byte[] pdfBytes) => FlowPdfEngine.ExtractText(pdfBytes);

        /// <summary>
        /// Extracts structured document data (pages, metadata) from a PDF byte array as JSON.
        /// </summary>
        public static string ExtractJson(byte[] pdfBytes, string? optionsJson = null) => FlowPdfEngine.ExtractJson(pdfBytes, optionsJson);
    }

    public class PageSettingsBuilder
    {
        private readonly PageSettings _settings = new();

        public PageSettingsBuilder Size(string size)
        {
            _settings.Size = size;
            return this;
        }

        public PageSettingsBuilder A4() => Size("A4");
        public PageSettingsBuilder Letter() => Size("Letter");
        public PageSettingsBuilder Legal() => Size("Legal");
        public PageSettingsBuilder A3() => Size("A3");
        public PageSettingsBuilder A5() => Size("A5");
        public PageSettingsBuilder Roll80mm(double margin = 10.0) { Size("80mm"); Margin(margin); _settings.Roll = true; return this; }
        public PageSettingsBuilder Roll58mm(double margin = 8.0) { Size("58mm"); Margin(margin); _settings.Roll = true; return this; }
        public PageSettingsBuilder ThermalPos(string size = "80mm", double margin = 10.0) { Size(size); Margin(margin); _settings.Roll = true; return this; }
        public PageSettingsBuilder AutoHeight(bool enabled = true) { _settings.AutoHeight = enabled; return this; }
        public PageSettingsBuilder Roll(bool enabled = true) { _settings.Roll = enabled; return this; }
        public PageSettingsBuilder Width(double width) { _settings.Width = width; return this; }
        public PageSettingsBuilder Height(double height) { _settings.Height = height; return this; }

        public PageSettingsBuilder Orientation(string orientation)
        {
            _settings.Orientation = orientation;
            return this;
        }

        public PageSettingsBuilder Portrait() => Orientation("portrait");
        public PageSettingsBuilder Landscape() => Orientation("landscape");

        public PageSettingsBuilder Margin(double margin)
        {
            _settings.Margin = margin;
            return this;
        }

        public PageSettingsBuilder Margins(double top, double right, double bottom, double left)
        {
            _settings.MarginTop = top;
            _settings.MarginRight = right;
            _settings.MarginBottom = bottom;
            _settings.MarginLeft = left;
            return this;
        }

        public PageSettings Build() => _settings;
    }
}
