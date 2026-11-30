<?php
/**
 * FlowPDF - Ejemplo de generación de ticket POS térmico en PHP
 */
require_once __DIR__ . '/../../sdk/php/src/ReportDocument.php';
require_once __DIR__ . '/../../sdk/php/src/FlowPdfEngine.php';
require_once __DIR__ . '/../../sdk/php/src/Builders/PageConfigBuilder.php';
require_once __DIR__ . '/../../sdk/php/src/Builders/ColumnBuilder.php';
require_once __DIR__ . '/../../sdk/php/src/Builders/TableBuilder.php';
require_once __DIR__ . '/../../sdk/php/src/Builders/TableColumnBuilder.php';
require_once __DIR__ . '/../../sdk/php/src/Builders/RowBuilder.php';
require_once __DIR__ . '/../../sdk/php/src/Builders/TextBuilder.php';

use FlowPdf\ReportDocument;
use FlowPdf\Builders\PageConfigBuilder;
use FlowPdf\Builders\ColumnBuilder;
use FlowPdf\Builders\TableBuilder;
use FlowPdf\Builders\RowBuilder;

$doc = ReportDocument::create(function (PageConfigBuilder $page) {
    // Configuración para rollo continuo térmico de 80mm (altura automática)
    $page->roll80mm(10.0);
})
->content(function (ColumnBuilder $c) {
    $c->text("PIZZERÍA BELLA ITALIA", function ($t) {
        $t->style("h2")->bold(true)->align("center")->fontSize(12.0);
    });
    $c->text("Av. Winston Churchill #45, D.N.\nRNC: 1-30-45678-9 | Tel: 809-555-4321", function ($t) {
        $t->align("center")->fontSize(7.5);
    });

    $c->divider(0.8, "#000000", 4.0, "dashed");

    $c->text("Ticket #08491  -  30/11/2026 01:15 PM\nMesa: 06  |  Mesero: Carlos M.", function ($t) {
        $t->fontSize(7.5);
    });

    $c->divider(0.8, "#000000", 4.0, "dashed");

    $c->table(function (TableBuilder $tbl) {
        $tbl->column("cant", "Cant")->width(22.0)->align("left");
        $tbl->column("desc", "Descripción")->flex(1.0)->align("left");
        $tbl->column("total", "Total")->width(45.0)->align("right");

        $tbl->data([
            ["cant" => "1", "desc" => "Pizza Margherita Familiar", "total" => "750.00"],
            ["cant" => "2", "desc" => "Cerveza Presidente 650ml", "total" => "440.00"],
            ["cant" => "1", "desc" => "Tiramisú Casero", "total" => "220.00"]
        ]);

        $tbl->zebra(false)->borderWidth(0.0)->fontSize(7.5)->paddingY(2.0);
    });

    $c->divider(0.8, "#000000", 4.0, "dashed");

    $c->row(function (RowBuilder $r) {
        $r->text("TOTAL A PAGAR:", function ($t) {
            $t->bold(true)->fontSize(10.0)->align("right");
        }, null, 1.0);
        $r->text("$1,410.00", function ($t) {
            $t->bold(true)->fontSize(10.0)->align("right");
        }, 55.0);
    });

    $c->spacer(4.0);

    // QR fiscal centrado
    $c->qr("https://dgii.gov.do/ecf?rnc=130456789&encf=E3100004521", 65.0, null, null, "center");

    $c->spacer(3.0);

    // Código de barra centrado
    $c->barcode("TKT-2026-08491", "code128", 130.0, 25.0, true, "center");

    $c->spacer(3.0);

    $c->text("¡Grazie e arrivederci!\nPropina no incluida.", function ($t) {
        $t->align("center")->fontSize(7.5);
    });
});

$pdfBytes = $doc->renderPdf();
file_put_contents(__DIR__ . '/ticket_php_80mm.pdf', $pdfBytes);
echo " [OK] Ticket térmico PHP 80mm generado con éxito.\n";
