# senti_ml/subscriptions/main.py
# Entrypoint for the subscriptions worker - forwards to detector.py

from senti_ml.subscriptions.detector import app

if __name__ == "__main__":
    import uvicorn
    uvicorn.run("senti_ml.subscriptions.main:app", host="0.0.0.0", port=8313, log_level="info")
