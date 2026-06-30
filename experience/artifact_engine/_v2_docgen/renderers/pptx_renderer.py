# senti_ml/docgen/renderers/pptx_renderer.py
# python-pptx renderer — slide deck builder

import io
from pptx import Presentation
from pptx.util import Inches, Pt, Emu
from pptx.dml.color import RGBColor
from pptx.enum.text import PP_ALIGN


# Senti brand colours
NAVY        = RGBColor(0x03, 0x08, 0x10)   # #030810 — background
TEAL        = RGBColor(0x00, 0xC8, 0x96)   # #00C896 — accent
BLUE        = RGBColor(0x3B, 0x7F, 0xFF)   # #3B7FFF — secondary
LIGHT       = RGBColor(0xD0, 0xE8, 0xFF)   # #D0E8FF — text
MID         = RGBColor(0x4A, 0x61, 0x78)   # #4A6178 — muted text
WHITE       = RGBColor(0xFF, 0xFF, 0xFF)
SLIDE_W     = Inches(13.33)
SLIDE_H     = Inches(7.5)


def _set_bg(slide, color: RGBColor):
    from pptx.oxml.ns import qn
    from lxml import etree
    background = slide.background
    fill       = background.fill
    fill.solid()
    fill.fore_color.rgb = color


def _add_text(slide, text: str, left, top, width, height,
              font_size=18, bold=False, color=LIGHT, align=PP_ALIGN.LEFT):
    txBox = slide.shapes.add_textbox(left, top, width, height)
    tf    = txBox.text_frame
    tf.word_wrap = True
    p  = tf.paragraphs[0]
    p.alignment = align
    run = p.add_run()
    run.text = str(text)
    run.font.size  = Pt(font_size)
    run.font.bold  = bold
    run.font.color.rgb = color
    return txBox


def _add_rect(slide, left, top, width, height, fill_color: RGBColor, line_color: RGBColor = None):
    from pptx.util import Emu
    shape = slide.shapes.add_shape(
        1,  # MSO_SHAPE_TYPE.RECTANGLE
        left, top, width, height,
    )
    shape.fill.solid()
    shape.fill.fore_color.rgb = fill_color
    if line_color:
        shape.line.color.rgb = line_color
    else:
        shape.line.fill.background()
    return shape


class PPTXBuilder:
    """
    Senti PPTX slide deck builder.
    Builds branded presentations from structured data.
    Supports: title, section, table, chart_data, kpi_row, text_body slide types.
    """

    def __init__(self, title: str, subtitle: str = "", tenant_name: str = ""):
        self.prs         = Presentation()
        self.prs.slide_width  = SLIDE_W
        self.prs.slide_height = SLIDE_H
        self.title        = title
        self.subtitle     = subtitle
        self.tenant_name  = tenant_name
        self._slide_count = 0

    def add_cover_slide(self):
        slide = self.prs.slides.add_slide(self.prs.slide_layouts[6])  # blank
        _set_bg(slide, NAVY)

        # Teal accent bar
        _add_rect(slide, Inches(0), Inches(0), Inches(0.08), SLIDE_H, TEAL)

        # Title
        _add_text(slide, self.title,
                  Inches(0.5), Inches(2.2), Inches(12), Inches(1.5),
                  font_size=40, bold=True, color=LIGHT, align=PP_ALIGN.LEFT)

        # Subtitle
        if self.subtitle:
            _add_text(slide, self.subtitle,
                      Inches(0.5), Inches(3.8), Inches(10), Inches(0.7),
                      font_size=18, color=MID)

        # Tenant + date footer
        from datetime import date
        footer = f"{self.tenant_name}  |  {date.today().strftime('%B %Y')}" if self.tenant_name else date.today().strftime('%B %Y')
        _add_text(slide, footer,
                  Inches(0.5), Inches(6.5), Inches(12), Inches(0.5),
                  font_size=10, color=MID)

        # Senti branding
        _add_text(slide, "Senti AI",
                  Inches(11.5), Inches(6.8), Inches(1.5), Inches(0.4),
                  font_size=9, color=TEAL, align=PP_ALIGN.RIGHT)

        self._slide_count += 1
        return slide

    def add_section_slide(self, section_title: str, description: str = ""):
        slide = self.prs.slides.add_slide(self.prs.slide_layouts[6])
        _set_bg(slide, NAVY)
        _add_rect(slide, Inches(0), Inches(3.2), SLIDE_W, Inches(0.04), TEAL)
        _add_text(slide, section_title,
                  Inches(1), Inches(2.4), Inches(11), Inches(1.2),
                  font_size=32, bold=True, color=LIGHT, align=PP_ALIGN.CENTER)
        if description:
            _add_text(slide, description,
                      Inches(1.5), Inches(3.8), Inches(10), Inches(0.8),
                      font_size=14, color=MID, align=PP_ALIGN.CENTER)
        self._slide_count += 1
        return slide

    def add_kpi_slide(self, slide_title: str, kpis: list[dict]):
        """
        kpis: [{label, value, unit, change, positive}]
        Supports up to 4 KPIs per slide in a 2x2 grid.
        """
        slide = self.prs.slides.add_slide(self.prs.slide_layouts[6])
        _set_bg(slide, NAVY)
        _add_text(slide, slide_title,
                  Inches(0.4), Inches(0.2), Inches(12), Inches(0.6),
                  font_size=20, bold=True, color=LIGHT)
        _add_rect(slide, Inches(0.4), Inches(0.85), Inches(0.6), Inches(0.025), TEAL)

        positions = [
            (Inches(0.4), Inches(1.2)),
            (Inches(6.8), Inches(1.2)),
            (Inches(0.4), Inches(4.2)),
            (Inches(6.8), Inches(4.2)),
        ]
        card_w = Inches(5.9)
        card_h = Inches(2.7)

        for i, kpi in enumerate(kpis[:4]):
            left, top = positions[i]
            _add_rect(slide, left, top, card_w, card_h,
                      RGBColor(0x07, 0x0D, 0x1E),
                      RGBColor(0x11, 0x20, 0x30))
            _add_text(slide, kpi.get("label", ""),
                      left + Inches(0.2), top + Inches(0.2), card_w - Inches(0.4), Inches(0.4),
                      font_size=10, color=MID)
            _add_text(slide, f"{kpi.get('value', '')} {kpi.get('unit', '')}",
                      left + Inches(0.2), top + Inches(0.7), card_w - Inches(0.4), Inches(0.9),
                      font_size=28, bold=True, color=LIGHT)
            change = kpi.get("change")
            if change is not None:
                change_color = TEAL if kpi.get("positive", True) else RGBColor(0xFF, 0x38, 0x58)
                _add_text(slide, f"{'+' if float(str(change)) > 0 else ''}{change}%",
                          left + Inches(0.2), top + Inches(1.7), card_w - Inches(0.4), Inches(0.4),
                          font_size=12, color=change_color)

        self._slide_count += 1
        return slide

    def add_table_slide(self, slide_title: str, headers: list[str], rows: list[list], max_rows: int = 12):
        slide = self.prs.slides.add_slide(self.prs.slide_layouts[6])
        _set_bg(slide, NAVY)
        _add_text(slide, slide_title,
                  Inches(0.4), Inches(0.2), Inches(12), Inches(0.6),
                  font_size=20, bold=True, color=LIGHT)
        _add_rect(slide, Inches(0.4), Inches(0.85), Inches(0.6), Inches(0.025), TEAL)

        from pptx.util import Inches as I
        cols     = len(headers)
        col_w    = (SLIDE_W - I(0.8)) / cols
        row_h    = I(0.42)
        table_top= I(1.0)

        display_rows = rows[:max_rows]
        table = slide.shapes.add_table(
            len(display_rows) + 1, cols,
            I(0.4), table_top, SLIDE_W - I(0.8),
            row_h * (len(display_rows) + 1),
        ).table

        # Header row
        for j, h in enumerate(headers):
            cell = table.cell(0, j)
            cell.text = h
            cell.fill.solid()
            cell.fill.fore_color.rgb = RGBColor(0x07, 0x0D, 0x1E)
            p = cell.text_frame.paragraphs[0]
            p.runs[0].font.size  = Pt(9)
            p.runs[0].font.bold  = True
            p.runs[0].font.color.rgb = TEAL

        # Data rows
        for i, row in enumerate(display_rows):
            for j, val in enumerate(row):
                cell = table.cell(i + 1, j)
                cell.text = str(val)
                cell.fill.solid()
                bg = RGBColor(0x07, 0x0D, 0x1E) if i % 2 == 0 else RGBColor(0x0A, 0x12, 0x20)
                cell.fill.fore_color.rgb = bg
                p = cell.text_frame.paragraphs[0]
                if p.runs:
                    p.runs[0].font.size      = Pt(8)
                    p.runs[0].font.color.rgb = LIGHT

        self._slide_count += 1
        return slide

    def add_text_slide(self, slide_title: str, body: str, bullet_points: list[str] = None):
        slide = self.prs.slides.add_slide(self.prs.slide_layouts[6])
        _set_bg(slide, NAVY)
        _add_text(slide, slide_title,
                  Inches(0.4), Inches(0.2), Inches(12), Inches(0.6),
                  font_size=20, bold=True, color=LIGHT)
        _add_rect(slide, Inches(0.4), Inches(0.85), Inches(0.6), Inches(0.025), TEAL)

        if body:
            _add_text(slide, body,
                      Inches(0.4), Inches(1.1), Inches(12.4), Inches(5.5),
                      font_size=13, color=MID)

        if bullet_points:
            txBox = slide.shapes.add_textbox(Inches(0.4), Inches(1.1), Inches(12.4), Inches(5.5))
            tf    = txBox.text_frame
            tf.word_wrap = True
            for bp in bullet_points:
                p   = tf.add_paragraph()
                run = p.add_run()
                run.text = f"  {bp}"
                run.font.size      = Pt(13)
                run.font.color.rgb = LIGHT
                p.space_before = Pt(6)

        self._slide_count += 1
        return slide

    def build(self) -> bytes:
        """Serialize the presentation to bytes."""
        buf = io.BytesIO()
        self.prs.save(buf)
        return buf.getvalue()
