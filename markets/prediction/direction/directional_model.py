# markets/prediction/direction/directional_model.py
#
# Layer 15: was an empty pre-scaffolded folder. Real: thin, direct
# re-export of markets/prediction_engine.py's already-real
# predict_direction() (Layer 6) - the canonical entry point this leaf
# folder is named for. No logic duplicated.

import sys
from pathlib import Path

_MARKETS_ROOT = Path(__file__).resolve().parents[2]
if str(_MARKETS_ROOT) not in sys.path:
    sys.path.insert(0, str(_MARKETS_ROOT))

from prediction_engine import predict_direction, DirectionalPrediction

__all__ = ["predict_direction", "DirectionalPrediction"]
