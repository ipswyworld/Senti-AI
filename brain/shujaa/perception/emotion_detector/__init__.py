"""
perception/emotion_detector/ - Detects user emotions (anger, frustration, joy, neutral) from text queries.
"""
import re
from typing import Dict, Any

class EmotionDetectorError(Exception):
    pass

# Direct emotion classification rules
EMOTION_KEYWORDS = {
    "frustrated": [r"frustrated", r"annoyed", r"hate", r"useless", r"broken", r"stupid", r"waste of time", r"disappointed"],
    "angry": [r"angry", r"pissed", r"fuck", r"terrible", r"horrible", r"worst", r"stop", r"cancel now"],
    "joy": [r"great", r"awesome", r"love", r"thank you", r"perfect", r"wonderful", r"happy", r"glad"],
    "neutral": []
}

def detect_emotion(text: str) -> Dict[str, Any]:
    """
    Analyzes text input to detect emotional/sentiment markers.
    Returns a dict containing the primary detected emotion and individual scores.
    """
    text_lower = text.lower()
    scores = {"frustrated": 0.0, "angry": 0.0, "joy": 0.0, "neutral": 0.5}

    for emotion, patterns in EMOTION_KEYWORDS.items():
        if emotion == "neutral":
            continue
        matches = 0
        for pattern in patterns:
            if re.search(pattern, text_lower):
                matches += 1
        if matches > 0:
            scores[emotion] = min(0.3 + 0.2 * matches, 1.0)
            scores["neutral"] = max(0.0, scores["neutral"] - 0.2 * matches)

    # Determine dominant emotion
    primary_emotion = max(scores, key=scores.get)
    
    # If no keywords are matched, it's neutral
    if scores[primary_emotion] == 0.0:
        primary_emotion = "neutral"
        scores["neutral"] = 1.0

    return {
        "primary_emotion": primary_emotion,
        "confidence": scores[primary_emotion],
        "scores": scores
    }
