# scratch/verify_jenga.py

import asyncio
import os
import sys
import unittest
import json
from unittest.mock import AsyncMock, MagicMock

sys.path.append(r"C:\Users\LENOVO\Desktop\senti_v2")

from senti_ml.integrations.equity_jenga import EquityJengaConnector

class TestEquityJengaConnector(unittest.TestCase):
    def setUp(self):
        os.environ["JENGA_BASE_URL"] = "https://uat.jengahq.io"
        os.environ["JENGA_MERCHANT_CODE"] = "TEST_MERCHANT"
        os.environ["JENGA_API_KEY"] = "TEST_API_KEY"
        os.environ["JENGA_PRIVATE_KEY"] = "TEST_PRIVATE_KEY"
        
        self.connector = EquityJengaConnector()
        self.connector.client = MagicMock()
        self.connector.client.get = AsyncMock()
        self.connector.client.post = AsyncMock()

    def test_get_account_balance(self):
        mock_response = MagicMock()
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "currency": "KES",
            "currentBalance": "150000.50",
            "availableBalance": "148000.00",
            "blockedAmount": "2000.50"
        }
        self.connector.client.get.return_value = mock_response

        res = asyncio.run(self.connector.get_account_balance("123456789"))
        self.assertTrue(res["success"])
        self.assertEqual(res["account_number"], "123456789")
        self.assertEqual(res["current_balance"], 150000.50)
        self.assertEqual(res["available_balance"], 148000.00)
        self.assertEqual(res["blocked_amount"], 2000.50)
        self.connector.client.get.assert_called_once()

    def test_get_mini_statement(self):
        mock_response = MagicMock()
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "transactions": [
                {
                    "date": "2026-06-25",
                    "description": "Salary Deposit",
                    "amount": "50000.00",
                    "type": "C",
                    "runningBalance": "200000.00",
                    "reference": "REF001"
                }
            ]
        }
        self.connector.client.get.return_value = mock_response

        res = asyncio.run(self.connector.get_mini_statement("123456789", count=5))
        self.assertTrue(res["success"])
        self.assertEqual(len(res["transactions"]), 1)
        self.assertEqual(res["transactions"][0]["description"], "Salary Deposit")
        self.assertEqual(res["transactions"][0]["type"], "C")

    def test_name_inquiry(self):
        mock_response = MagicMock()
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "content": {
                "accountName": "John Doe",
                "bankName": "Equity Bank"
            }
        }
        self.connector.client.post.return_value = mock_response

        res = asyncio.run(self.connector.name_inquiry("123456789"))
        self.assertTrue(res["success"])
        self.assertEqual(res["account_name"], "John Doe")
        self.connector.client.post.assert_called_once()

    def test_send_money(self):
        mock_response = MagicMock()
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "content": {
                "transactionStatus": "SUCCESS",
                "transactionId": "JENGA_TXN_998877"
            }
        }
        self.connector.client.post.return_value = mock_response

        res = asyncio.run(self.connector.send_money("111", "222", "54", 5000.0, reference="TXREF"))
        self.assertTrue(res["success"])
        self.assertEqual(res["status"], "SUCCESS")
        self.assertEqual(res["jenga_ref"], "JENGA_TXN_998877")

    def test_get_exchange_rate(self):
        mock_response = MagicMock()
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "content": {
                "fxRateValue": "130.50"
            }
        }
        self.connector.client.get.return_value = mock_response

        res = asyncio.run(self.connector.get_exchange_rate("USD", "KES"))
        self.assertTrue(res["success"])
        self.assertEqual(res["rate"], 130.50)

if __name__ == "__main__":
    unittest.main()
