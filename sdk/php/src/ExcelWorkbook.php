<?php

namespace FlowPdf;

/**
 * Representa un libro de trabajo de Excel (XLSX) avanzado con soporte multi-hoja,
 * tablas nativas con filtros, gráficos editables DrawingML, fórmulas y formato de celdas.
 */
class ExcelWorkbook
{
    private array $definition = ['sheets' => []];
    private array $sheetMap = [];

    public function __construct(?string $title = null, ?string $author = null, ?string $company = null)
    {
        if ($title !== null) $this->definition['title'] = $title;
        if ($author !== null) $this->definition['author'] = $author;
        if ($company !== null) $this->definition['company'] = $company;
    }

    public static function create(?string $title = null, ?string $author = null, ?string $company = null): self
    {
        return new self($title, $author, $company);
    }

    public function author(string $author): self
    {
        $this->definition['author'] = $author;
        return $this;
    }

    public function title(string $title): self
    {
        $this->definition['title'] = $title;
        return $this;
    }

    public function company(string $company): self
    {
        $this->definition['company'] = $company;
        return $this;
    }

    public function uniqueSheetName(?string $candidate = null): string
    {
        $base = trim($candidate ?? 'Sheet1');
        $base = trim(preg_replace('/[:\\\\\\/?*\\[\\]]/', ' ', $base));
        if ($base === '') $base = 'Sheet1';
        if (mb_strlen($base) > 31) $base = trim(mb_substr($base, 0, 31));

        $lower = mb_strtolower($base);
        if (!isset($this->sheetMap[$lower])) {
            return $base;
        }

        $counter = 2;
        while (true) {
            $suffix = " ({$counter})";
            $maxBase = 31 - mb_strlen($suffix);
            $prefix = mb_strlen($base) > $maxBase ? trim(mb_substr($base, 0, $maxBase)) : $base;
            $candidateName = $prefix . $suffix;
            if (!isset($this->sheetMap[mb_strtolower($candidateName)])) {
                return $candidateName;
            }
            $counter++;
        }
    }

    public function addWorksheet(?string $name = null): ExcelWorksheet
    {
        $safeName = $this->uniqueSheetName($name);
        $sheetDef = [
            'name' => $safeName,
            'columns' => [],
            'rows' => [],
            'cells' => [],
            'tables' => [],
            'charts' => [],
            'merges' => [],
            'autofit' => false,
        ];

        $this->definition['sheets'][] = &$sheetDef;
        $ws = new ExcelWorksheet($sheetDef, $this);
        $this->sheetMap[mb_strtolower($safeName)] = $ws;
        return $ws;
    }

    public function sheet(string $name, ?callable $configure = null): ExcelWorksheet
    {
        $lower = mb_strtolower(trim($name));
        if (!isset($this->sheetMap[$lower])) {
            $ws = $this->addWorksheet($name);
        } else {
            $ws = $this->sheetMap[$lower];
        }

        if ($configure !== null) {
            $configure($ws);
        }
        return $ws;
    }

    public function toArray(): array
    {
        return $this->definition;
    }

    public function toJson(): string
    {
        return json_encode($this->definition, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES);
    }

    public function render(): string
    {
        return FlowPdfEngine::renderXlsx($this->toJson());
    }

    public function save(string $filePath): void
    {
        $bytes = $this->render();
        file_put_contents($filePath, $bytes);
    }
}
