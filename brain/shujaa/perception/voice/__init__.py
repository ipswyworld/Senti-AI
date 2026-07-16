"""
perception/voice/ - Speech-to-text adapters including Google Web Speech and OpenAI Whisper.
"""
import os
import io
import tempfile
import logging
from typing import Any, Dict, Tuple

logger = logging.getLogger("perception.voice")

try:
    import speech_recognition as sr
    HAS_SPEECH_RECOGNITION = True
except ImportError:
    HAS_SPEECH_RECOGNITION = False
    logger.warning("speech_recognition not installed - voice speech-to-text is disabled unless via API")


class VoiceError(Exception):
    pass


async def transcribe_voice(
    content: bytes,
    filename: str = "voice.wav",
    language: str = "en-US",
    use_whisper_api: bool = False,
    **kwargs
) -> Tuple[str, Dict[str, Any]]:
    """
    Transcribes audio bytes into text.
    Supports local Google Web Speech API (via SpeechRecognition) or OpenAI Whisper API.
    """
    metadata: Dict[str, Any] = {"filename": filename, "language": language}
    
    # 1. Try OpenAI Whisper API if requested and API key is present
    openai_key = os.getenv("OPENAI_API_KEY")
    if (use_whisper_api or not HAS_SPEECH_RECOGNITION) and openai_key:
        try:
            import httpx
            headers = {"Authorization": f"Bearer {openai_key}"}
            files = {"file": (filename, content, "audio/wav")}
            data = {"model": "whisper-1", "language": language.split("-")[0]}
            
            async with httpx.AsyncClient() as client:
                res = await client.post(
                    "https://api.openai.com/v1/audio/transcriptions",
                    headers=headers,
                    files=files,
                    data=data,
                    timeout=60.0
                )
                res.raise_for_status()
                result_json = res.json()
                text = result_json.get("text", "")
                metadata["transcription_engine"] = "openai_whisper_api"
                return text, metadata
        except Exception as e:
            logger.warning(f"OpenAI Whisper API transcription failed: {e}")
            if not HAS_SPEECH_RECOGNITION:
                raise VoiceError(f"Transcription failed: {e}") from e

    # 2. Try Google Web Speech API locally via SpeechRecognition
    if not HAS_SPEECH_RECOGNITION:
        raise VoiceError("SpeechRecognition not installed and no OpenAI API key is set for Whisper")

    recognizer = sr.Recognizer()
    
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tmp:
        tmp.write(content)
        tmp_path = tmp.name
        
    try:
        with sr.AudioFile(tmp_path) as source:
            audio_data = recognizer.record(source)
        try:
            text = recognizer.recognize_google(audio_data, language=language)
            metadata["transcription_engine"] = "google_web_speech"
            return text, metadata
        except sr.UnknownValueError:
            metadata["transcription_engine"] = "google_web_speech"
            metadata["warning"] = "Speech unintelligible or silent"
            return "", metadata
        except sr.RequestError as e:
            raise VoiceError(f"Google Speech Recognition service request failed: {e}") from e
    finally:
        try:
            os.unlink(tmp_path)
        except Exception:
            pass
