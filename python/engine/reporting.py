"""Render the same authorized letter content to PDF, DOCX and PDF page images in memory."""
from io import BytesIO
from pathlib import Path
from xml.sax.saxutils import escape
import base64
import hashlib
import unicodedata

MAX_PAGES = 16
MAX_BYTES = 6 * 1024 * 1024
FONT_DIR = Path(__file__).resolve().parent / "fonts"


def encode(data):
    if len(data) > MAX_BYTES:
        raise ValueError("document too large")
    return base64.b64encode(data).decode("ascii")


def render(paragraphs, cabinet):
    from reportlab.lib import colors
    from reportlab.lib.enums import TA_LEFT
    from reportlab.lib.pagesizes import A4
    from reportlab.lib.styles import ParagraphStyle
    from reportlab.pdfbase import pdfmetrics
    from reportlab.pdfbase.ttfonts import TTFont
    from reportlab.platypus import SimpleDocTemplate, Paragraph, Spacer
    from docx import Document
    from docx.shared import Mm, Pt, RGBColor
    import pypdfium2 as pdfium

    if not isinstance(paragraphs, list) or not 4 <= len(paragraphs) <= 20:
        raise ValueError("paragraphs")
    if not isinstance(cabinet, dict) or set(cabinet) != {"name", "address", "registration"}:
        raise ValueError("cabinet")
    values = paragraphs + list(cabinet.values())
    if any(not isinstance(v, str) for v in values) or sum(map(len, values)) > 32000:
        raise ValueError("content size")
    # Do not silently replace unsupported glyphs or accept hidden controls.
    pdfmetrics.registerFont(TTFont("AuditSans", str(FONT_DIR / "DejaVuSans.ttf")))
    pdfmetrics.registerFont(TTFont("AuditSansBold", str(FONT_DIR / "DejaVuSans-Bold.ttf")))
    glyphs = pdfmetrics.getFont("AuditSans").face.charToGlyph
    bold_glyphs = pdfmetrics.getFont("AuditSansBold").face.charToGlyph
    for value in values:
        for char in value:
            if char in "\n\r\t":
                continue
            if unicodedata.category(char) in {"Cc", "Cf", "Cs"} or not glyphs.get(ord(char)) or not bold_glyphs.get(ord(char)):
                raise ValueError("unsupported character")
    def clean(value):
        return value.replace("\r\n", "\n").replace("\r", "\n").replace("\t", "    ")
    paragraphs = [clean(p) for p in paragraphs]
    cabinet = {k: clean(v) for k, v in cabinet.items()}
    color = colors.HexColor("#192436")
    normal = ParagraphStyle("body", fontName="AuditSans", fontSize=10.5, leading=15,
                            textColor=color, spaceAfter=10, alignment=TA_LEFT, splitLongWords=True)
    title = ParagraphStyle("title", parent=normal, fontName="AuditSansBold",
                           fontSize=14, leading=19, spaceBefore=8, spaceAfter=16)
    heading = ParagraphStyle("head", parent=normal, fontName="AuditSansBold", fontSize=15, leading=20)
    draft = ParagraphStyle("draft", parent=normal, fontName="AuditSansBold", fontSize=9, leading=12,
                           textColor=colors.HexColor("#6D341B"))
    small = ParagraphStyle("small", parent=normal, fontSize=8.5, leading=12)
    def para(text, style):
        return Paragraph(escape(text).replace("\n", "<br/>"), style)
    story = [para(cabinet["name"], heading)]
    for key in ("address", "registration"):
        if cabinet[key].strip():
            story.append(para(cabinet[key], small))
    story.append(Spacer(1, 9))
    for index, value in enumerate(paragraphs):
        style = draft if index == 0 else title if index == 1 else small if index == len(paragraphs)-1 else normal
        story.append(para(value, style))
    pdf_buffer = BytesIO()
    doc = SimpleDocTemplate(pdf_buffer, pagesize=A4, leftMargin=56, rightMargin=56,
                            topMargin=48, bottomMargin=60, title="Projet de lettre AuditOS",
                            author="", subject="Projet non signé", allowSplitting=True)
    def footer(canvas, _):
        canvas.saveState()
        canvas.setStrokeColor(colors.HexColor("#E0E4EB"))
        canvas.line(56, 46, A4[0]-56, 46)
        canvas.setFont("AuditSans", 8)
        canvas.setFillColor(color)
        canvas.drawString(56, 32, "PROJET NON SIGNÉ")
        canvas.drawRightString(A4[0]-56, 32, f"Page {canvas.getPageNumber()}")
        canvas.restoreState()
    doc.build(story, onFirstPage=footer, onLaterPages=footer)
    pdf = pdf_buffer.getvalue()

    word = Document()
    section = word.sections[0]
    section.page_width, section.page_height = Mm(210), Mm(297)
    section.left_margin = section.right_margin = Mm(20)
    section.top_margin, section.bottom_margin = Mm(17), Mm(20)
    style = word.styles["Normal"]
    style.font.name, style.font.size = "DejaVu Sans", Pt(10.5)
    style.font.color.rgb = RGBColor.from_string("192436")
    style.paragraph_format.space_after = Pt(10)
    p = word.add_paragraph()
    r = p.add_run(cabinet["name"]); r.bold = True; r.font.size = Pt(15)
    for key in ("address", "registration"):
        if cabinet[key].strip():
            word.add_paragraph(cabinet[key])
    for index, value in enumerate(paragraphs):
        p = word.add_paragraph()
        r = p.add_run(value)
        if index <= 1:
            r.bold = True; r.font.size = Pt(9 if index == 0 else 14)
        if index == len(paragraphs)-1:
            r.font.size = Pt(8.5)
    section.footer.paragraphs[0].text = "PROJET NON SIGNÉ"
    word.core_properties.author = ""
    word.core_properties.title = "Projet de lettre AuditOS"
    word_buffer = BytesIO()
    word.save(word_buffer)
    docx = word_buffer.getvalue()

    # Rasterize the bytes actually produced, never an approximation in HTML.
    pages = []
    pdf_doc = pdfium.PdfDocument(pdf)
    try:
        if not 1 <= len(pdf_doc) <= MAX_PAGES:
            raise ValueError("page limit")
        for page_index in range(len(pdf_doc)):
            page = pdf_doc[page_index]
            try:
                bitmap = page.render(scale=1.5)
                image = bitmap.to_pil()
                try:
                    output = BytesIO()
                    image.save(output, format="PNG")
                    pages.append(encode(output.getvalue()))
                finally:
                    image.close()
                    bitmap.close()
            finally:
                page.close()
    finally:
        pdf_doc.close()
    return {"pdf": encode(pdf), "docx": encode(docx), "pages": pages,
            "pdfSha256": hashlib.sha256(pdf).hexdigest(), "renderer": "reportlab-v1"}
