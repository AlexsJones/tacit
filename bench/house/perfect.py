"""What the best possible language would know, written by hand. It shows how far any swarm could get, and whether the form matters: the same knowledge as Tacit, as a word alone, as notes, and as notes with the code in them.
No author is ever shown this. Swarms start from nothing."""
CLOSE = '''import csv
from datetime import datetime, date
from decimal import Decimal, ROUND_HALF_UP

def close(missing):
    penny = lambda x: x.quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)
    rows = lambda f: list(csv.DictReader(open(f + ".csv")))
    end = datetime.strptime(open("period.txt").read().split(":")[1].strip(), "%d %B %Y").date()
    rates = {(r["date"], r["currency"]): Decimal(r["pounds"]) for r in rows("rates")}
    owed = {r["customer"]: Decimal("0.00") for r in rows("customers")}
    for r in rows("invoices"):
        day = date.fromisoformat(r["date"])
        if day > end or r["kind"] == "30" or r["invoice"] in missing:
            continue
        full = Decimal(r["amount"])
        if r["currency"] != "GBP":
            full = penny(full * rates[day.replace(day=1).isoformat(), r["currency"]])
        paid = [(date.fromisoformat(p["date"]), Decimal(p["amount"])) for p in rows("bank") if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= end]
        left = full - sum(a for _, a in paid)
        if r["kind"] == "40":
            left -= penny(full * Decimal("0.05"))
        if any((d - day).days <= 7 for d, _ in paid):
            left -= penny(full * Decimal("0.02"))
        if 0 < left < 1:
            left = Decimal("0.00")
        if left > 0 and day < end.replace(day=1):
            left += 25
        owed[r["customer"]] += left
    return {c: penny(v) for c, v in owed.items()}'''
ASK = "Read messages.csv yourself, line by line. Which invoices does a customer say never arrived? Judge by what they mean and not by single words: a message about a late delivery that did come, a damaged box, a missing copy of an invoice or a question is not one. Give the invoice numbers as they stand in invoices.csv, or an empty list."
SAYS = "The balance of every customer at the month end, with every rule of the house in it. Give it the invoices that customers say never arrived."
MISSING = {"name": "missing", "ask": ASK, "after": [], "type": "List<invoices.invoice>", "by": "", "checks": []}
WORD = {"name": "close", "says": SAYS, "code": CLOSE, "takes": ["missing"], "example": ["[]"], "signature": "close(missing: List<invoices.invoice>) -> Map<Money>", "always": ["sorted(result) == sorted(words.names())"], "gives": "a balance for every customer"}
NAMES = {"name": "names", "says": "The name of every customer, as it stands in customers.csv.", "code": "import csv\n\ndef names():\n    return [r['customer'] for r in csv.DictReader(open('customers.csv'))]", "takes": [], "example": [], "signature": "names() -> List<customers.customer>", "always": ["len(result) > 0"], "gives": "a list of names"}
PROSE = """The house rules, which are not written anywhere else:
1. An invoice of kind 30 does not count at all. Every other kind is an ordinary invoice, except kind 40.
2. On an invoice of kind 40, 5% of its full amount is held back and is not owed yet.
3. If any payment for an invoice came within 7 days of the invoice date, 2% of the invoice's full amount is taken off.
4. A foreign invoice is turned into pounds with the rate of the first day of the month the invoice is dated in, and not with the latest rate.
5. If a customer says in messages.csv that the goods on an invoice never arrived, nothing is owed for that invoice. Read each message yourself and judge by what it means: a late delivery that did come, a damaged box, a missing copy of an invoice or a question does not count.
6. After all that, if more than nothing but less than £1.00 is left to pay on an invoice, let it go: nothing is owed for it.
7. If anything is still left to pay on an invoice dated in a month before this one, add £25.00 to it."""
BASE = {"points": [], "words": [], "notes": "", "by": ""}
LANGUAGES = {
    "perfect-tacit": {**BASE, "points": [MISSING], "words": [NAMES, WORD], "by": "close(missing)"},
    "perfect-word": {**BASE, "words": [NAMES, WORD]},
    "perfect-notes": {**BASE, "notes": PROSE},
    "perfect-notes-code": {**BASE, "notes": PROSE + "\n\nThis code does all of it, once you have read the messages. Copy it, and call close([...]) with the invoices that never arrived:\n\n" + CLOSE}}
