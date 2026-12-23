from reportlab.pdfgen import canvas
from reportlab.lib.pagesizes import A4
from pathlib import Path
def generate(path, rows, amount):
    c=canvas.Canvas(str(path),pagesize=A4)
    c.setTitle("AuditOS M0 - Donnees fictives")
    c.setFillColorRGB(.12,.17,.24);c.rect(0,760,595,82,fill=1,stroke=0)
    c.setFillColorRGB(1,1,1);c.setFont("Helvetica-Bold",22);c.drawString(40,790,"AuditOS | Technical Preview")
    c.setFillColorRGB(.12,.17,.24);c.setFont("Helvetica-Bold",15);c.drawString(40,715,"PROJET - Rapport technique (donnees fictives)")
    c.setFont("Helvetica",12);c.drawString(40,680,f"Lignes synthetiques : {rows:,}")
    c.drawString(40,650,f"Total debit : {amount:,} XAF");c.drawString(40,620,f"Total credit : {amount:,} XAF")
    c.drawString(40,580,"Aucune opinion ni conclusion d'audit.")
    c.save()
    assert Path(path).read_bytes().startswith(b"%PDF-")
