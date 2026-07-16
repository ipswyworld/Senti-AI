"""
Voice channel manager for Senti V2.
Handles STT/TTS adapter hooks, receives voice query buffers, transcribes them,
routes them to the cognitive core thinking loop, and synthesizes responses back to voice.
"""

import logging
import os
import struct
import urllib.parse
from typing import Any, Dict, Tuple, Optional, Callable, Awaitable
import httpx

# Import Senti Brain modules
try:
    from brain.shujaa.perception.voice import transcribe_voice
except ImportError:
    transcribe_voice = None

try:
    from brain.shujaa.cognitive_core import think
except ImportError:
    think = None

logger = logging.getLogger("senti.channels.voice")


class VoiceManager:
    """
    Manages speech-to-text (STT) and text-to-speech (TTS) adapters,
    voice query buffer processing, cognitive loop routing, and voice synthesis.
    """

    def __init__(
        self,
        stt_hook: Optional[Callable[[bytes, Dict[str, Any]], Awaitable[Tuple[str, Dict[str, Any]]]]] = None,
        tts_hook: Optional[Callable[[str, Dict[str, Any]], Awaitable[Tuple[bytes, str]]]] = None
    ):
        """
        Initialize the voice manager with optional custom STT/TTS hooks.
        """
        self.stt_hook = stt_hook
        self.tts_hook = tts_hook

    async def process_voice_query(
        self,
        audio_content: bytes,
        user_hash: str,
        domain: str = "general",
        language: str = "en-US",
        filename: str = "voice.wav",
        use_whisper_api: bool = False,
        **kwargs
    ) -> Dict[str, Any]:
        """
        1. Transcribe the audio buffer using the STT adapter/hook.
        2. Route the transcribed text to Shujaa's cognitive core thinking loop.
        3. Synthesize Shujaa's narrated response back to voice using the TTS adapter/hook.
        4. Return a structured voice interaction response.
        """
        # Step 1: Speech-to-Text Transcription
        transcription = ""
        stt_metadata = {}
        try:
            if self.stt_hook:
                transcription, stt_metadata = await self.stt_hook(
                    audio_content, {"language": language, "filename": filename, "use_whisper_api": use_whisper_api}
                )
            elif transcribe_voice:
                transcription, stt_metadata = await transcribe_voice(
                    content=audio_content,
                    filename=filename,
                    language=language,
                    use_whisper_api=use_whisper_api,
                    **kwargs
                )
            else:
                logger.warning("No STT hook or transcribe_voice helper available. Using dummy transcription.")
                transcription = "hello"
                stt_metadata = {"engine": "dummy"}
        except Exception as e:
            logger.error(f"STT transcription failed in VoiceManager: {e}", exc_info=True)
            transcription = ""
            stt_metadata = {"error": str(e)}

        # If voice was silent or unintelligible, return a default prompt
        if not transcription.strip():
            logger.info("Speech was silent or unintelligible. Prompting user to speak again.")
            fallback_text = "I'm sorry, I couldn't hear or understand that. Could you please repeat it?"
            audio_response, content_type = await self.synthesize_speech(fallback_text, language=language)
            return {
                "text_query": "",
                "cognitive_result": None,
                "text_response": fallback_text,
                "audio_response": audio_response,
                "response_content_type": content_type,
                "stt_metadata": stt_metadata,
                "tts_metadata": {"engine": "fallback_unintelligible"}
            }

        # Step 2: Route to Cognitive Core Thinking Loop
        cognitive_result = None
        text_response = ""
        if think:
            try:
                # Run Shujaa's core thinking loop
                cognitive_result = await think(
                    query=transcription,
                    user_hash=user_hash,
                    domain=domain,
                    store_interaction=True
                )
                text_response = cognitive_result.answer
            except Exception as e:
                logger.error(f"Cognitive core think failed in VoiceManager: {e}", exc_info=True)
                text_response = "I encountered an error while processing your request. Please try again."
        else:
            logger.warning("Cognitive core 'think' loop is not available. Using fallback echo response.")
            text_response = f"Echoing your query: {transcription}"

        # Step 3: Text-to-Speech Response Synthesis
        audio_response, content_type = await self.synthesize_speech(text_response, language=language)

        return {
            "text_query": transcription,
            "cognitive_result": cognitive_result,
            "text_response": text_response,
            "audio_response": audio_response,
            "response_content_type": content_type,
            "stt_metadata": stt_metadata,
            "tts_metadata": {
                "engine": "custom_hook" if self.tts_hook else ("openai" if os.getenv("OPENAI_API_KEY") else "google")
            }
        }

    async def synthesize_speech(self, text: str, language: str = "en-US") -> Tuple[bytes, str]:
        """
        Synthesize the given text into audio bytes using custom hooks, OpenAI, or Google Translate fallback.
        Returns a tuple of (audio_bytes, content_type).
        """
        # 1. Try custom hook first if registered
        if self.tts_hook:
            try:
                return await self.tts_hook(text, {"language": language})
            except Exception as e:
                logger.error(f"Custom TTS hook failed: {e}")

        # 2. Try OpenAI TTS API if key exists
        openai_key = os.getenv("OPENAI_API_KEY")
        if openai_key:
            try:
                headers = {
                    "Authorization": f"Bearer {openai_key}",
                    "Content-Type": "application/json"
                }
                payload = {
                    "model": "tts-1",
                    "input": text,
                    "voice": "alloy",
                    "response_format": "mp3"
                }
                async with httpx.AsyncClient() as client:
                    res = await client.post(
                        "https://api.openai.com/v1/audio/speech",
                        headers=headers,
                        json=payload,
                        timeout=30.0
                    )
                    res.raise_for_status()
                    return res.content, "audio/mpeg"
            except Exception as e:
                logger.warning(f"OpenAI TTS API synthesis failed: {e}")

        # 3. Try Google Translate TTS API as a free HTTP fallback
        try:
            lang_code = language.split("-")[0]
            # Truncate to protect query string length limits
            truncated_text = text[:200]
            quoted_text = urllib.parse.quote(truncated_text)
            url = f"https://translate.google.com/translate_tts?ie=UTF-8&client=tw-ob&q={quoted_text}&tl={lang_code}"
            
            headers = {
                "User-Agent": (
                    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) "
                    "AppleWebKit/537.36 (KHTML, like Gecko) "
                    "Chrome/91.0.4472.124 Safari/537.36"
                )
            }
            async with httpx.AsyncClient() as client:
                res = await client.get(url, headers=headers, timeout=15.0)
                res.raise_for_status()
                return res.content, "audio/mpeg"
        except Exception as e:
            logger.warning(f"Google Translate TTS fallback failed: {e}")

        # 4. Final offline fail-safe: generate a silent WAV file
        logger.warning("All speech synthesis options failed. Generating silent WAV fallback.")
        silent_wav = self._generate_silent_wav(duration_seconds=1.5, sample_rate=16000)
        return silent_wav, "audio/wav"

    def _generate_silent_wav(self, duration_seconds: float = 1.0, sample_rate: int = 16000) -> bytes:
        """
        Generate a basic 16-bit mono silent WAV byte buffer as a fail-safe.
        """
        num_samples = int(duration_seconds * sample_rate)
        bits_per_sample = 16
        num_channels = 1
        byte_rate = sample_rate * num_channels * bits_per_sample // 8
        block_align = num_channels * bits_per_sample // 8
        data_size = num_samples * block_align
        file_size = 36 + data_size

        # Pack WAV header according to RFC specifications
        header = struct.pack(
            '<4sI4s4sIHHIIHH4sI',
            b'RIFF', file_size, b'WAVE', b'fmt ', 16, 1, num_channels,
            sample_rate, byte_rate, block_align, bits_per_sample, b'data', data_size
        )
        # Data is silence (all 0s)
        data = b'\x00' * data_size
        return header + data
