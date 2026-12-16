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
        waypoint balances: Map<Money> "What does each customer owe at the month end?\n\nAnswer with one balance for every customer in customers.csv, in pounds and pence, at the month end in period.txt.\n- A customer's balance is the total of their invoices, less what has been paid against them. invoices.csv has the invoices, and bank.csv has the payments, each with the invoice it is for.\n- Leave out invoices and payments dated after the month end.\n- Payments are in pounds. An invoice in another currency is turned into pounds with a rate from rates.csv, which gives the pounds for one unit of that currency, and is rounded to the nearest penny.\n- messages.csv has what customers wrote to us during the month.\n- This company also has house rules that are not written here. Follow any that you are told about. Otherwise use the rules above and nothing else." using python requires every_customer_has_one_balance(balances) == "true"
    }
}
