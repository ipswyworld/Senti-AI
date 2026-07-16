"""
perception/multimodal/ - Core orchestrator for queries containing both text and multiple attachments.
"""
from typing import List, Dict, Any, Optional
from perception.attachment_handler import handle_attachment

class MultimodalError(Exception):
    pass

async def process_multimodal_input(
    text_query: Optional[str],
    attachments: List[Dict[str, Any]],
    **kwargs
) -> Dict[str, Any]:
    """
    Combines a raw text query with multiple file attachments.
    Processes each attachment, aggregates extracted texts, and consolidates metadata.
    
    attachments shape:
        [{"filename": str, "content": bytes, "mime_type": Optional[str]}]
    """
    consolidated_text_parts = []
    if text_query and text_query.strip():
        consolidated_text_parts.append(text_query.strip())
        
    processed_attachments = []
    
    for att in attachments:
        filename = att.get("filename", "attachment")
        content = att.get("content")
        mime_type = att.get("mime_type")
        
        if not content:
            continue
            
        try:
            result = await handle_attachment(content, filename=filename, mime_type=mime_type, **kwargs)
            processed_attachments.append(result)
            if result.get("text"):
                consolidated_text_parts.append(f"\n--- Extracted from {filename} ---\n{result['text']}")
        except Exception as e:
            # We don't want one bad attachment to crash the entire request if there's other content
            processed_attachments.append({
                "filename": filename,
                "error": str(e),
                "success": False
            })

    unified_text = "\n\n".join(consolidated_text_parts)
    
    return {
        "unified_text": unified_text,
        "attachments_count": len(processed_attachments),
        "attachments": processed_attachments
    }
