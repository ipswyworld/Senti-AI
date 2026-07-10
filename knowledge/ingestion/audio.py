# knowledge/ingestion/audio.py
#
# Real speech-to-text via the `speech_recognition` package's Google Web
# Speech API binding - free, no API key required, which is why it's the
# real default here (same reasoning coingecko_source.py used for its own
# free-tier-first choice in models/senti_ml/markets/sources/). Honest
# caveat, stated once rather than hidden: Google's free web endpoint is
# rate-limited and intended for short/casual use, not production-scale
# transcription volume - a real production deployment should swap in a
# paid/self-hosted engine (Google Cloud Speech-to-Text, Whisper) behind
# this same ingest() contract, which is why the recognizer call is
# isolated in _transcribe() rather than inlined, making that swap a
# one-function change.

import logging
import tempfile
import os
from .base import IngestionSource, IngestedDocument, IngestionError

logger = logging.getLogger("knowledge.ingestion.audio")

try:
    import speech_recognition as sr
    HAS_SPEECH_RECOGNITION = True
except ImportError:
    HAS_SPEECH_RECOGNITION = False
    logger.warning("speech_recognition not installed - audio ingestion will raise IngestionError")


class AudioIngestionSource(IngestionSource):

    @property
    def media_type(self) -> str:
        return "audio"

    async def ingest(self, raw: bytes, filename: str = "audio.wav", source_url: str = None, **kwargs) -> list[IngestedDocument]:
        if not HAS_SPEECH_RECOGNITION:
            raise IngestionError("speech_recognition not installed - run `pip install SpeechRecognition` to enable audio ingestion")

        text = self._transcribe(raw, filename)

        doc = IngestedDocument(
            text=text, source="audio", source_url=source_url,
            metadata={"filename": filename},
        )
        return [doc] if doc.is_valid() else []

    def _transcribe(self, raw: bytes, filename: str) -> str:
        """Isolated so a production deployment can swap the recognizer
        backend (e.g. recognizer.recognize_whisper / a self-hosted
        engine) without touching ingest()'s contract."""
        recognizer = sr.Recognizer()
        # speech_recognition needs a WAV-format file handle - raw bytes
        # are written to a real temp file rather than attempted in-memory,
        # since AudioFile requires a seekable file path/handle for its
        # header parsing.
        with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tmp:
            tmp.write(raw)
            tmp_path = tmp.name
        try:
            with sr.AudioFile(tmp_path) as source:
                audio_data = recognizer.record(source)
            try:
                return recognizer.recognize_google(audio_data)
            except sr.UnknownValueError:
                # Real, expected outcome for silence/noise/unintelligible
                # audio - not an error, just empty content (is_valid()
                # will correctly filter this out downstream).
                return ""
            except sr.RequestError as e:
                raise IngestionError(f"speech recognition service request failed: {e}") from e
        finally:
            os.unlink(tmp_path)
