from __future__ import annotations

import json
import re
from typing import Any, Callable, Dict, List, Optional, Union


class ExcelWorkbook:
    """
    Representa un libro de trabajo de Excel (XLSX) avanzado con soporte multi-hoja,
    tablas nativas con filtros, gráficos editables DrawingML, fórmulas y formato de celdas.
    """

    def __init__(
        self,
        title: Optional[str] = None,
        author: Optional[str] = None,
        company: Optional[str] = None,
    ):
        self._definition: Dict[str, Any] = {"sheets": []}
        if title:
            self._definition["title"] = title
        if author:
            self._definition["author"] = author
        if company:
            self._definition["company"] = company
        self._sheet_map: Dict[str, ExcelWorksheet] = {}

    @classmethod
    def create(cls, **kwargs) -> ExcelWorkbook:
        return cls(**kwargs)

    def author(self, author: str) -> ExcelWorkbook:
        self._definition["author"] = author
        return self

    def title(self, title: str) -> ExcelWorkbook:
        self._definition["title"] = title
        return self

    def company(self, company: str) -> ExcelWorkbook:
        self._definition["company"] = company
        return self

    def unique_sheet_name(self, candidate: Optional[str] = None) -> str:
        """
        Genera un nombre de hoja único y válido (máx 31 caracteres, sin caracteres prohibidos).
        """
        b = (candidate or "Sheet1").strip()
        b = re.sub(r"[:\\/?*\[\]]", " ", b).strip()
        if not b:
            b = "Sheet1"
        if len(b) > 31:
            b = b[:31].strip()

        if b.lower() not in self._sheet_map:
            return b

        counter = 2
        while True:
            suffix = f" ({counter})"
            max_base = 31 - len(suffix)
            prefix = b[:max_base].strip() if len(b) > max_base else b
            candidate_name = f"{prefix}{suffix}"
            if candidate_name.lower() not in self._sheet_map:
                return candidate_name
            counter += 1

    def add_worksheet(
        self,
        name: Optional[str] = None,
        tab_color: Optional[str] = None,
        freeze_rows: int = 0,
        freeze_cols: int = 0,
        autofit: bool = False,
    ) -> ExcelWorksheet:
        safe_name = self.unique_sheet_name(name)
        sheet_def: Dict[str, Any] = {
            "name": safe_name,
            "columns": [],
            "rows": [],
            "cells": [],
            "tables": [],
            "charts": [],
            "merges": [],
            "autofit": autofit,
        }
        if tab_color:
            sheet_def["tab_color"] = tab_color
        if freeze_rows > 0 or freeze_cols > 0:
            sheet_def["freeze"] = {"rows": freeze_rows, "cols": freeze_cols}

        self._definition["sheets"].append(sheet_def)
        ws = ExcelWorksheet(sheet_def, self)
        self._sheet_map[safe_name.lower()] = ws
        return ws

    def sheet(
        self,
        name: str,
        configure: Optional[Callable[[ExcelWorksheet], None]] = None,
    ) -> ExcelWorksheet:
        key = name.strip().lower()
        ws = self._sheet_map.get(key)
        if ws is None:
            ws = self.add_worksheet(name)
        if configure:
            configure(ws)
        return ws

    def to_dict(self) -> Dict[str, Any]:
        return self._definition

    def to_json(self) -> str:
        return json.dumps(self.to_dict(), ensure_ascii=False)

    def render(self) -> bytes:
        from .native import FlowPdfEngine
        return FlowPdfEngine.render_xlsx(self.to_json())

    def save(self, file_path: str) -> None:
        data = self.render()
        with open(file_path, "wb") as f:
            f.write(data)


class ExcelWorksheet:
    """
    Representa una hoja individual dentro de un ExcelWorkbook.
    """

    def __init__(self, definition: Dict[str, Any], workbook: ExcelWorkbook):
        self._definition = definition
        self._workbook = workbook
        self._current_row_idx = 0

    @property
    def name(self) -> str:
        return self._definition["name"]

    def tab_color(self, hex_color: str) -> ExcelWorksheet:
        self._definition["tab_color"] = hex_color
        return self

    def freeze(self, rows: int = 0, cols: int = 0) -> ExcelWorksheet:
        self._definition["freeze"] = {"rows": rows, "cols": cols}
        return self

    def autofit(self, enabled: bool = True) -> ExcelWorksheet:
        self._definition["autofit"] = enabled
        return self

    def show_gridlines(self, show: bool = True) -> ExcelWorksheet:
        self._definition["show_gridlines"] = show
        return self

    def merge_cells(self, cell_range: str) -> ExcelWorksheet:
        self._definition["merges"].append(cell_range)
        return self

    def set_columns(self, columns: List[Dict[str, Any]]) -> ExcelWorksheet:
        for idx, col in enumerate(columns):
            if "index" not in col:
                col["index"] = idx
        self._definition["columns"] = columns
        return self

    def add_row(
        self,
        values: List[Any],
        height: Optional[float] = None,
        style: Optional[Dict[str, Any]] = None,
    ) -> ExcelWorksheet:
        row_idx = self._current_row_idx
        self._current_row_idx += 1

        cells = []
        for col_idx, item in enumerate(values):
            if isinstance(item, dict) and ("value" in item or "formula" in item):
                c = dict(item)
                c.setdefault("col", col_idx)
                if style and "style" not in c:
                    c["style"] = style
                cells.append(c)
            else:
                c = {"col": col_idx, "value": item}
                if style:
                    c["style"] = style
                cells.append(c)

        row_def: Dict[str, Any] = {"index": row_idx, "cells": cells}
        if height is not None:
            row_def["height"] = float(height)
        self._definition["rows"].append(row_def)
        return self

    def set_cell(
        self,
        address: str,
        value: Any,
        style: Optional[Dict[str, Any]] = None,
    ) -> ExcelWorksheet:
        cell_def: Dict[str, Any] = {"address": address, "value": value}
        if style:
            cell_def["style"] = style
        self._definition["cells"].append(cell_def)
        return self

    def set_formula(
        self,
        address: str,
        formula: str,
        cached_result: Optional[Any] = None,
        style: Optional[Dict[str, Any]] = None,
    ) -> ExcelWorksheet:
        cell_def: Dict[str, Any] = {"address": address, "formula": formula}
        if cached_result is not None:
            cell_def["cached_result"] = cached_result
        if style:
            cell_def["style"] = style
        self._definition["cells"].append(cell_def)
        return self

    def add_table(self, table_def: Dict[str, Any]) -> ExcelWorksheet:
        self._definition["tables"].append(table_def)
        return self

    def add_chart(self, chart_def: Dict[str, Any]) -> ExcelWorksheet:
        self._definition["charts"].append(chart_def)
        return self
