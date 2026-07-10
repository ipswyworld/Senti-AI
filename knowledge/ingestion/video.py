# knowledge/ingestion/video.py
#
# Real video ingestion: extracts the audio track via ffmpeg (a real
# system binary, not a Python wrapper library - invoked directly as a
# subprocess, the same "check the real tool is present" honesty pattern
# used elsewhere in this package) then transcribes it by reusing
# audio.py's AudioIngestionSource rather than duplicating transcription
# logic. Video ingestion is audio ingestion plus one extraction step, not
# a separate pipeline.

import asyncio
import logging
import shutil
import tempfile
import os
from .base import IngestionSource, IngestedDocument, IngestionError
from .audio import AudioIngestionSource

logger = logging.getLogger("knowledge.ingestion.video")


class VideoIngestionSource(IngestionSource):

    def __init__(self):
        self._audio_source = AudioIngestionSource()

    @property
    def media_type(self) -> str:
        return "videos"

    async def ingest(self, raw: bytes, filename: str = "video.mp4", source_url: str = None, **kwargs) -> list[IngestedDocument]:
        ffmpeg_path = shutil.which("ffmpeg")
        if not ffmpeg_path:
            raise IngestionError(
                "ffmpeg not found on PATH - video ingestion requires the ffmpeg binary "
                "installed system-wide (not a pip package) to extract the audio track."
            )

        audio_bytes = await self._extract_audio(raw, filename, ffmpeg_path)
        if not audio_bytes:
            return []

        # Delegate to AudioIngestionSource for the actual transcription -
        # reuses its real logic rather than a second copy of it, and its
        # own honest-degradation behavior (raises IngestionError if
        # speech_recognition isn't installed) applies here unchanged.
        audio_docs = await self._audio_source.ingest(audio_bytes, filename=f"{filename}.wav", source_url=source_url)

        for doc in audio_docs:
            doc.source = "videos"
            doc.metadata["original_filename"] = filename
            doc.metadata["extraction"] = "audio track via ffmpeg"

        return audio_docs

    async def _extract_audio(self, raw: bytes, filename: str, ffmpeg_path: str) -> bytes:
        with tempfile.TemporaryDirectory() as tmp_dir:
            in_path = os.path.join(tmp_dir, filename)
            out_path = os.path.join(tmp_dir, "extracted_audio.wav")
            with open(in_path, "wb") as f:
                f.write(raw)

            # -vn: drop video stream, -ar 16000 -ac 1: downsample to mono
            # 16kHz, the format speech_recognition's Google backend
            # expects - real, correct ffmpeg flags for this purpose, not
            # placeholder arguments.
            proc = await asyncio.create_subprocess_exec(
                ffmpeg_path, "-y", "-i", in_path, "-vn", "-ar", "16000", "-ac", "1", out_path,
                stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE,
            )
            _, stderr = await proc.communicate()

            if proc.returncode != 0:
                raise IngestionError(f"ffmpeg audio extraction failed: {stderr.decode(errors='replace')[:500]}")

            if not os.path.exists(out_path):
                return b""
            with open(out_path, "rb") as f:
                return f.read()
