import io.github.codepro47rd.flowpdf.ReportDocument;
import io.github.codepro47rd.flowpdf.builders.PageConfigBuilder;
import io.github.codepro47rd.flowpdf.builders.ColumnBuilder;
import io.github.codepro47rd.flowpdf.builders.TableBuilder;

import java.io.FileOutputStream;
import java.io.IOException;
import java.util.List;
import java.util.Map;

/**
 * FlowPDF - Ejemplo de generación de ticket POS térmico en Java nativo.
 */
public class GenerarTicketTermico {

    public static void main(String[] args) throws IOException {
        System.out.println("Generando ticket térmico POS 80mm desde Java...");

        ReportDocument doc = ReportDocument.create(page -> {
            // Rollo continuo térmico estándar 80mm con margen de 10pt y altura automática
            page.roll80mm(10.0);
        })
        .content(c -> {
            c.text("FARMACIA CENTRAL", t -> t.style("h2").bold(true).align("center").fontSize(12.0f));
            c.text("RNC: 1-01-98765-4 | Tel: (809) 555-0199", t -> t.align("center").fontSize(7.5f));

            c.divider(0.8, "#000000", 4.0, "dashed");

            c.text("Ticket #09912  |  Fecha: 30/11/2026\nCajero: Maria Gomez  |  Caja: 02", t -> t.fontSize(7.5f));

            c.divider(0.8, "#000000", 4.0, "dashed");

            c.table(tbl -> {
                tbl.column("cant", "Cant").width(22.0).align("left");
                tbl.column("desc", "Descripción").flex(1.0).align("left");
                tbl.column("total", "Total").width(45.0).align("right");

                tbl.data(List.of(
                    Map.of("cant", "1", "desc", "Acetaminofén 500mg 20 Tab", "total", "$120.00"),
                    Map.of("cant", "2", "desc", "Alcohol Isopropílico 70% 500ml", "total", "$190.00"),
                    Map.of("cant", "1", "desc", "Gasa Estéril 10x10cm (Caja)", "total", "$85.00")
                ));

                tbl.zebra(false).borderWidth(0.0).fontSize(7.5).paddingY(2.0);
            });

            c.divider(0.8, "#000000", 4.0, "dashed");

            c.row(r -> {
                r.text("TOTAL RD$:", t -> t.bold(true).fontSize(10.0f).align("right"), null, 1.0);
                r.text("$395.00", t -> t.bold(true).fontSize(10.0f).align("right"), 55.0);
            });

            c.spacer(4.0);

            // QR fiscal centrado
            c.qr("https://dgii.gov.do/ecf?rnc=101987654&encf=E3100004521", 65.0, "center");

            c.spacer(3.0);

            // Código de barra centrado
            c.barcode("TK-2026-09912", 130.0, 25.0, "center");

            c.spacer(3.0);

            c.text("¡Gracias por su preferencia!\nConserve este ticket.", t -> t.align("center").fontSize(7.5f));
        });

        byte[] pdfBytes = doc.renderPdf();
        try (FileOutputStream fos = new FileOutputStream("ticket_java_80mm.pdf")) {
            fos.write(pdfBytes);
        }

        System.out.println(" [OK] Ticket térmico Java 80mm generado con éxito: ticket_java_80mm.pdf (" + pdfBytes.length + " bytes)");
    }
}
