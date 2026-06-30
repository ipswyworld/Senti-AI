# senti_ml/docgen/renderers/pdf_renderer.py
# WeasyPrint PDF renderer

import io

try:
    from weasyprint import HTML, CSS
    from weasyprint.text.fonts import FontConfiguration
    WEASYPRINT_AVAILABLE = True
    WEASYPRINT_IMPORT_ERROR = None
except Exception as e:
    WEASYPRINT_AVAILABLE = False
    WEASYPRINT_IMPORT_ERROR = e


def render_pdf(html_content: str, base_url: str = None) -> bytes:
    """
    Render HTML content to PDF bytes using WeasyPrint.
    Returns raw PDF bytes ready for streaming or storage.
    """
    if not WEASYPRINT_AVAILABLE:
        raise OSError(
            f"WeasyPrint is not available: {WEASYPRINT_IMPORT_ERROR}. "
            "Please ensure that WeasyPrint and its dependencies are installed."
        )
    font_config = FontConfiguration()
    pdf_bytes   = HTML(
        string   = html_content,
        base_url = base_url or ".",
    ).write_pdf(font_config=font_config)
    return pdf_bytes


def render_pdf_from_url(url: str) -> bytes:
    if not WEASYPRINT_AVAILABLE:
        raise OSError(
            f"WeasyPrint is not available: {WEASYPRINT_IMPORT_ERROR}. "
            "Please ensure that WeasyPrint and its dependencies are installed."
        )
    return HTML(url=url).write_pdf()
