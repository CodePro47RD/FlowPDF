import * as fs from 'fs';
import {
    ExcelWorkbookDefinition,
    ExcelSheetDefinition,
    ExcelRowDefinition,
    ExcelCellDefinition,
    ExcelColumnDefinition,
    ExcelTableDefinition,
    ExcelChartDefinition,
    ExcelStyleDefinition,
    ExcelFreezeDefinition,
    ExcelProtectionDefinition
} from './types';

/**
 * Representa un libro de trabajo de Excel (XLSX) con soporte multi-hoja,
 * tablas nativas con filtros, gráficos editables DrawingML, fórmulas y estilos.
 */
export class ExcelWorkbook {
    private definition: ExcelWorkbookDefinition = {
        sheets: []
    };
    private sheetMap = new Map<string, ExcelWorksheet>();

    constructor(options?: { title?: string; author?: string; company?: string }) {
        if (options) {
            this.definition.title = options.title;
            this.definition.author = options.author;
            this.definition.company = options.company;
        }
    }

    public static create(options?: { title?: string; author?: string; company?: string }): ExcelWorkbook {
        return new ExcelWorkbook(options);
    }

    public author(author: string): this {
        this.definition.author = author;
        return this;
    }

    public title(title: string): this {
        this.definition.title = title;
        return this;
    }

    public company(company: string): this {
        this.definition.company = company;
        return this;
    }

    /**
     * Genera un nombre de hoja único y válido (máx 31 caracteres, sin caracteres prohibidos).
     */
    public uniqueSheetName(candidate?: string): string {
        let base = (candidate || 'Sheet1').trim();
        // Eliminar caracteres prohibidos por Excel: : \ / ? * [ ]
        base = base.replace(/[:\\/?*\[\]]/g, ' ');
        if (base.length === 0) base = 'Sheet1';
        if (base.length > 31) base = base.substring(0, 31).trim();

        if (!this.sheetMap.has(base.toLowerCase())) {
            return base;
        }

        let counter = 2;
        while (true) {
            const suffix = ` (${counter})`;
            const maxBaseLen = 31 - suffix.length;
            const prefix = base.length > maxBaseLen ? base.substring(0, maxBaseLen).trim() : base;
            const candidateName = `${prefix}${suffix}`;
            if (!this.sheetMap.has(candidateName.toLowerCase())) {
                return candidateName;
            }
            counter++;
        }
    }

    /**
     * Agrega una nueva hoja de trabajo al libro.
     */
    public addWorksheet(name?: string, options?: Partial<ExcelSheetDefinition>): ExcelWorksheet {
        const safeName = this.uniqueSheetName(name);
        const wsDef: ExcelSheetDefinition = {
            name: safeName,
            columns: options?.columns || [],
            rows: options?.rows || [],
            cells: options?.cells || [],
            tables: options?.tables || [],
            charts: options?.charts || [],
            merges: options?.merges || [],
            tab_color: options?.tab_color,
            freeze: options?.freeze,
            autofit: options?.autofit,
            show_gridlines: options?.show_gridlines,
            protection: options?.protection
        };

        this.definition.sheets.push(wsDef);
        const worksheet = new ExcelWorksheet(wsDef, this);
        this.sheetMap.set(safeName.toLowerCase(), worksheet);
        return worksheet;
    }

    /**
     * Accede o crea una hoja con el nombre especificado, permitiendo configuración fluida.
     */
    public sheet(name: string, fn?: (sheet: ExcelWorksheet) => void): ExcelWorksheet {
        let ws = this.sheetMap.get(name.trim().toLowerCase());
        if (!ws) {
            ws = this.addWorksheet(name);
        }
        if (fn) {
            fn(ws);
        }
        return ws;
    }

    /**
     * Retorna la definición completa del libro como objeto AST.
     */
    public toJSON(): ExcelWorkbookDefinition {
        return this.definition;
    }

    /**
     * Renderiza el archivo Excel binario XLSX nativamente.
     */
    public render(): Uint8Array {
        const { FlowPdfEngine } = require('./native');
        return FlowPdfEngine.renderXlsx(this.toJSON());
    }

    /**
     * Guarda el archivo Excel generado directamente en disco.
     */
    public save(filePath: string): void {
        const bytes = this.render();
        fs.writeFileSync(filePath, Buffer.from(bytes));
    }
}

/**
 * Representa una hoja individual dentro del libro de Excel.
 */
export class ExcelWorksheet {
    private currentRowIndex = 0;

    constructor(
        public readonly definition: ExcelSheetDefinition,
        private readonly workbook: ExcelWorkbook
    ) {}

    public get name(): string {
        return this.definition.name;
    }

    public tabColor(colorHex: string): this {
        this.definition.tab_color = colorHex;
        return this;
    }

    public freeze(rows = 0, cols = 0): this {
        this.definition.freeze = { rows, cols };
        return this;
    }

    public autofit(enabled = true): this {
        this.definition.autofit = enabled;
        return this;
    }

    public showGridlines(show = true): this {
        this.definition.show_gridlines = show;
        return this;
    }

    public setColumns(columns: Array<{ width?: number; num_fmt?: string; hidden?: boolean; style?: ExcelStyleDefinition }>): this {
        this.definition.columns = columns.map((col, idx) => ({
            index: idx,
            ...col
        }));
        return this;
    }

    public mergeCells(range: string): this {
        if (!this.definition.merges) {
            this.definition.merges = [];
        }
        this.definition.merges.push(range);
        return this;
    }

    /**
     * Agrega una fila de datos a la hoja. Los valores pueden ser primitivos o celdas configuradas.
     */
    public addRow(
        values: Array<string | number | boolean | ExcelCellDefinition | null>,
        options?: { height?: number; style?: ExcelStyleDefinition }
    ): this {
        const rowIdx = this.currentRowIndex++;
        const cells: ExcelCellDefinition[] = [];

        for (let colIdx = 0; colIdx < values.length; colIdx++) {
            const item = values[colIdx];
            if (item === null || item === undefined) {
                cells.push({ col: colIdx, value: null, style: options?.style });
            } else if (typeof item === 'object') {
                cells.push({
                    col: colIdx,
                    ...item,
                    style: item.style || options?.style
                });
            } else {
                cells.push({
                    col: colIdx,
                    value: item,
                    style: options?.style
                });
            }
        }

        if (!this.definition.rows) {
            this.definition.rows = [];
        }

        this.definition.rows.push({
            index: rowIdx,
            height: options?.height,
            cells
        });

        return this;
    }

    /**
     * Establece el contenido y formato de una celda específica por dirección ("A1") o coordenadas.
     */
    public setCell(
        addressOrRow: string | number,
        colOrValue?: number | string | number | boolean | ExcelCellDefinition,
        cellDef?: ExcelCellDefinition
    ): this {
        if (!this.definition.cells) {
            this.definition.cells = [];
        }

        if (typeof addressOrRow === 'string') {
            const val = colOrValue;
            if (typeof val === 'object' && val !== null) {
                this.definition.cells.push({ address: addressOrRow, ...(val as ExcelCellDefinition) });
            } else {
                this.definition.cells.push({ address: addressOrRow, value: (val ?? null) as any, ...cellDef });
            }
        } else if (typeof addressOrRow === 'number' && typeof colOrValue === 'number') {
            this.definition.cells.push({
                row: addressOrRow,
                col: colOrValue,
                ...cellDef
            });
        }

        return this;
    }

    /**
     * Agrega una tabla nativa de Excel con autofiltros y estilos profesionales.
     */
    public addTable(table: ExcelTableDefinition): this {
        if (!this.definition.tables) {
            this.definition.tables = [];
        }
        this.definition.tables.push(table);
        return this;
    }

    /**
     * Agrega un gráfico interactivo editable de Excel (DrawingML).
     */
    public addChart(chart: ExcelChartDefinition): this {
        if (!this.definition.charts) {
            this.definition.charts = [];
        }
        this.definition.charts.push(chart);
        return this;
    }
}
