# C:\Users\LENOVO\Desktop\senti_v2\scratch\verify_whatsapp_sender.py

import asyncio
import os
import sys
import unittest

sys.path.append(r"C:\Users\LENOVO\Desktop\senti_v2")

from senti_ml.integrations.whatsapp_sender import WhatsAppSender

class TestWhatsAppSender(unittest.TestCase):
    def setUp(self):
        os.environ["WA_PHONE_NUMBER_ID"] = "12345"
        os.environ["WA_ACCESS_TOKEN"] = "fake_token"
        self.sender = WhatsAppSender()
        self.payloads = []
        
        async def mock_send(payload):
            self.payloads.append(payload)
            return {"status": "success", "messages": [{"id": "wamid.12345"}]}
            
        self.sender._send = mock_send

    def test_send_text(self):
        asyncio.run(self.sender.send_text("254712345678", "Hello World"))
        self.assertEqual(len(self.payloads), 1)
        p = self.payloads[-1]
        self.assertEqual(p["to"], "254712345678")
        self.assertEqual(p["type"], "text")
        self.assertEqual(p["text"]["body"], "Hello World")

    def test_send_template(self):
        asyncio.run(self.sender.send_template("254712345678", "hello_world", "en", [{"type": "body"}]))
        self.assertEqual(len(self.payloads), 1)
        p = self.payloads[-1]
        self.assertEqual(p["type"], "template")
        self.assertEqual(p["template"]["name"], "hello_world")
        self.assertEqual(p["template"]["language"]["code"], "en")

    def test_send_interactive_buttons(self):
        buttons = [{"id": "b1", "title": "Yes"}, {"id": "b2", "title": "No"}]
        asyncio.run(self.sender.send_interactive_buttons("254712345678", "Choose?", "Header", "Footer", buttons))
        self.assertEqual(len(self.payloads), 1)
        p = self.payloads[-1]
        self.assertEqual(p["type"], "interactive")
        self.assertEqual(p["interactive"]["type"], "button")
        self.assertEqual(p["interactive"]["action"]["buttons"][0]["reply"]["title"], "Yes")

    def test_send_list(self):
        sections = [{"title": "S1", "rows": [{"id": "r1", "title": "Row1"}]}]
        asyncio.run(self.sender.send_list("254712345678", "List?", "Open List", sections))
        self.assertEqual(len(self.payloads), 1)
        p = self.payloads[-1]
        self.assertEqual(p["type"], "interactive")
        self.assertEqual(p["interactive"]["type"], "list")

    def test_send_document(self):
        asyncio.run(self.sender.send_document("254712345678", "http://doc.pdf", "doc.pdf", "A doc"))
        self.assertEqual(len(self.payloads), 1)
        p = self.payloads[-1]
        self.assertEqual(p["type"], "document")
        self.assertEqual(p["document"]["link"], "http://doc.pdf")
        self.assertEqual(p["document"]["filename"], "doc.pdf")
        self.assertEqual(p["document"]["caption"], "A doc")

    def test_mark_as_read(self):
        asyncio.run(self.sender.mark_as_read("wamid.123"))
        self.assertEqual(len(self.payloads), 1)
        p = self.payloads[-1]
        self.assertEqual(p["status"], "read")
        self.assertEqual(p["message_id"], "wamid.123")

    def test_send_ai_response(self):
        asyncio.run(self.sender.send_ai_response("254712345678", "A" * 5000, truncate=1000))
        self.assertEqual(len(self.payloads), 1)
        p = self.payloads[-1]
        self.assertEqual(len(p["text"]["body"]), 1000)
        self.assertTrue(p["text"]["body"].endswith("..."))

    def test_send_market_alert(self):
        asyncio.run(self.sender.send_market_alert("254712345678", "EQTY", "buy", 45.2, "Some details"))
        self.assertEqual(len(self.payloads), 1)
        p = self.payloads[-1]
        self.assertIn("[BUY]", p["text"]["body"])
        self.assertIn("EQTY", p["text"]["body"])

    def test_send_payment_confirmation(self):
        asyncio.run(self.sender.send_payment_confirmation("254712345678", 5000, "KES", "TX123", "Jane"))
        self.assertEqual(len(self.payloads), 1)
        p = self.payloads[-1]
        self.assertIn("Payment Confirmed", p["text"]["body"])
        self.assertIn("Jane", p["text"]["body"])

    def test_send_payslip_notification(self):
        asyncio.run(self.sender.send_payslip_notification("254712345678", "John", 45000.0, "June 2026", "http://doc"))
        self.assertEqual(len(self.payloads), 2)
        self.assertEqual(self.payloads[0]["type"], "text")
        self.assertEqual(self.payloads[1]["type"], "document")
        self.assertIn("Payslip Ready", self.payloads[0]["text"]["body"])

if __name__ == "__main__":
    unittest.main()
