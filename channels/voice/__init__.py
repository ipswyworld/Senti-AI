"""
Voice channel implementation for Senti V2.
Exposes the VoiceManager to handle STT transcription, cognitive core routing,
and TTS response synthesis.
"""

from channels.voice.manager import VoiceManager

__all__ = ["VoiceManager"]
