tool python(code: Text) "Run Python to explore and calculate. The files are in the current folder: open them by name, and do not copy their contents into your code. They cannot be changed. Print what you want to see." = python """
import sys, traceback
src = sys.argv[1]
try: exec(compile(src, "code", "exec"), {"__name__": "__main__"})
except Exception as e:
    lines = {"code": src.splitlines(), **getattr(sys.modules.get("words"), "_code", {})}
    for f in traceback.extract_tb(e.__traceback__):
        if f.filename in lines: print(f"{f.filename}, line {f.lineno}: {lines[f.filename][f.lineno - 1].strip()}")
    print(f"{type(e).__name__}: {e}"); sys.exit(1)
"""
tool every_customer_has_one_balance(balances: Map<Money>) -> Bool "Is there one balance for every customer in customers.csv, and nothing else?" = python """
import csv
def every_customer_has_one_balance(balances):
    return sorted(balances) == sorted(r["customer"] for r in csv.DictReader(open("customers.csv")))
""" alone
tool names() -> List<customers.customer> "The name of every customer, as it stands in customers.csv. On another set of books, words.names() gave a list of names." always "len(result) > 0" = python "import csv\n\ndef names():\n    return [r['customer'] for r in csv.DictReader(open('customers.csv'))]" alone
tool close(missing: List<invoices.invoice>) -> Map<Money> "The balance of every customer at the month end, with every rule of the house in it. Give it the invoices that customers say never arrived. For example, words.close('[]') gives a balance for every customer." always "sorted(result) == sorted(words.names())" = python "import csv\nfrom datetime import datetime, date\nfrom decimal import Decimal, ROUND_HALF_UP\n\ndef close(missing):\n    penny = lambda x: x.quantize(Decimal(\"0.01\"), rounding=ROUND_HALF_UP)\n    rows = lambda f: list(csv.DictReader(open(f + \".csv\")))\n    end = datetime.strptime(open(\"period.txt\").read().split(\":\")[1].strip(), \"%d %B %Y\").date()\n    rates = {(r[\"date\"], r[\"currency\"]): Decimal(r[\"pounds\"]) for r in rows(\"rates\")}\n    owed = {r[\"customer\"]: Decimal(\"0.00\") for r in rows(\"customers\")}\n    for r in rows(\"invoices\"):\n        day = date.fromisoformat(r[\"date\"])\n        if day > end or r[\"kind\"] == \"30\" or r[\"invoice\"] in missing:\n            continue\n        full = Decimal(r[\"amount\"])\n        if r[\"currency\"] != \"GBP\":\n            full = penny(full * rates[day.replace(day=1).isoformat(), r[\"currency\"]])\n        paid = [(date.fromisoformat(p[\"date\"]), Decimal(p[\"amount\"])) for p in rows(\"bank\") if p[\"invoice\"] == r[\"invoice\"] and date.fromisoformat(p[\"date\"]) <= end]\n        left = full - sum(a for _, a in paid)\n        if r[\"kind\"] == \"40\":\n            left -= penny(full * Decimal(\"0.05\"))\n        if any((d - day).days <= 7 for d, _ in paid):\n            left -= penny(full * Decimal(\"0.02\"))\n        if 0 < left < 1:\n            left = Decimal(\"0.00\")\n        if left > 0 and day < end.replace(day=1):\n            left += 25\n        owed[r[\"customer\"]] += left\n    return {c: penny(v) for c, v in owed.items()}" alone
context Books {
    period: Text = file("period.txt")
    customers: Text = file("customers.csv")
    invoices: Text = file("invoices.csv")
    bank: Text = file("bank.csv")
    rates: Text = file("rates.csv")
    messages: Text = file("messages.csv")
}
agent solve(b: Books) {
    reach balances within 40 {
        waypoint balances: Map<Money> "What does each customer owe at the month end?\n\nAnswer with one balance for every customer in customers.csv, in pounds and pence, at the month end in period.txt.\n- A customer's balance is the total of their invoices, less what has been paid against them. invoices.csv has the invoices, and bank.csv has the payments, each with the invoice it is for.\n- Leave out invoices and payments dated after the month end.\n- Payments are in pounds. An invoice in another currency is turned into pounds with a rate from rates.csv, which gives the pounds for one unit of that currency, and is rounded to the nearest penny.\n- messages.csv has what customers wrote to us during the month.\n- This company also has house rules that are not written here. Follow any that you are told about. Otherwise use the rules above and nothing else." using python, names, close requires every_customer_has_one_balance(balances) == "true"
    }
}
