FIXTURES - all data in this directory is FICTITIOUS test data (invented KES amounts,
invented companies and KRA PINs). Nothing here is real customer or financial data.

qb/    QuickBooks-style exports (report title rows, BOM, dd/mm/yyyy and ISO dates, 'KES 1,000.00' amounts, TOTAL footer)
sage/  Sage-style exports (Customer Ref / Account Code columns, Net/Tax/Gross, ISO dates)
bad/   Deliberately malformed rows; expected rejections are asserted in test_importer_db.py
