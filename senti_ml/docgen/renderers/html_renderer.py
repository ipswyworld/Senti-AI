# senti_ml/docgen/renderers/html_renderer.py
# Jinja2 HTML renderer — base for all document types

import os
from pathlib import Path
from jinja2 import Environment, FileSystemLoader, select_autoescape

TEMPLATES_DIR = Path(__file__).parent.parent / "templates"


def get_jinja_env() -> Environment:
    return Environment(
        loader        = FileSystemLoader(str(TEMPLATES_DIR)),
        autoescape    = select_autoescape(["html", "xml"]),
        trim_blocks   = True,
        lstrip_blocks = True,
    )


def render_html(template_name: str, context: dict) -> str:
    env      = get_jinja_env()
    template = env.get_template(template_name)
    return template.render(**context)
