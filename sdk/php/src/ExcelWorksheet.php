<?php

namespace FlowPdf;

/**
 * Representa una hoja de trabajo en ExcelWorkbook.
 */
class ExcelWorksheet
{
    private array $definition;
    private ExcelWorkbook $workbook;
    private int $currentRowIndex = 0;

    public function __construct(array &$definition, ExcelWorkbook $workbook)
    {
        $this->definition = &$definition;
        $this->workbook = $workbook;
    }

    public function getName(): string
    {
        return $this->definition['name'];
    }

    public function tabColor(string $hexColor): self
    {
        $this->definition['tab_color'] = $hexColor;
        return $this;
    }

    public function freeze(int $rows = 0, int $cols = 0): self
    {
        $this->definition['freeze'] = ['rows' => $rows, 'cols' => $cols];
        return $this;
    }

    public function autofit(bool $enabled = true): self
    {
        $this->definition['autofit'] = $enabled;
        return $this;
    }

    public function showGridlines(bool $show = true): self
    {
        $this->definition['show_gridlines'] = $show;
        return $this;
    }

    public function mergeCells(string $cellRange): self
    {
        $this->definition['merges'][] = $cellRange;
        return $this;
    }

    public function setColumns(array $columns): self
    {
        foreach ($columns as $idx => &$col) {
            if (!isset($col['index'])) {
                $col['index'] = $idx;
            }
        }
        $this->definition['columns'] = $columns;
        return $this;
    }

    public function addRow(array $values, ?float $height = null, ?array $style = null): self
    {
        $rowIdx = $this->currentRowIndex++;
        $cells = [];

        foreach ($values as $colIdx => $item) {
            if (is_array($item) && (isset($item['value']) || isset($item['formula']))) {
                $cell = $item;
                if (!isset($cell['col'])) $cell['col'] = $colIdx;
                if ($style !== null && !isset($cell['style'])) $cell['style'] = $style;
                $cells[] = $cell;
            } else {
                $cell = ['col' => $colIdx, 'value' => $item];
                if ($style !== null) $cell['style'] = $style;
                $cells[] = $cell;
            }
        }

        $rowDef = ['index' => $rowIdx, 'cells' => $cells];
        if ($height !== null) {
            $rowDef['height'] = $height;
        }
        $this->definition['rows'][] = $rowDef;
        return $this;
    }

    public function setCell(string $address, mixed $value, ?array $style = null): self
    {
        $cell = ['address' => $address, 'value' => $value];
        if ($style !== null) {
            $cell['style'] = $style;
        }
        $this->definition['cells'][] = $cell;
        return $this;
    }

    public function setFormula(string $address, string $formula, mixed $cachedResult = null, ?array $style = null): self
    {
        $cell = ['address' => $address, 'formula' => $formula];
        if ($cachedResult !== null) {
            $cell['cached_result'] = $cachedResult;
        }
        if ($style !== null) {
            $cell['style'] = $style;
        }
        $this->definition['cells'][] = $cell;
        return $this;
    }

    public function addTable(array $tableDef): self
    {
        $this->definition['tables'][] = $tableDef;
        return $this;
    }

    public function addChart(array $chartDef): self
    {
        $this->definition['charts'][] = $chartDef;
        return $this;
    }
}
