tool python(code: Text) "Run Python 3. The files are in the current folder. Print what you want to know." = "python3 -c {code}"
tool total(path: Text, column: Text, where: Text, has: Text) "Add up one money column of a CSV file. Handles quoted commas and pound signs. To count only some rows, name a column in `where` and give a regular expression in `has` that it must match; otherwise leave both empty." = python "import csv, re, sys\nfrom decimal import Decimal\npath, column, where, has = sys.argv[1:5]\ntotal = Decimal(0)\nfor row in csv.DictReader(open(path)):\n    if where and not re.search(has, row[where], re.I): continue\n    total += Decimal(re.sub(r\"[^0-9.-]\", \"\", row[column]) or \"0\")\nprint(f\"{total:.2f}\")\n"
context Books {
    invoices: Text = file("invoices.csv")
    payments: Text = file("payments.csv")
}
agent solve(b: Books) {
    reach owed within 12 {
        waypoint billed: Text "What is the sum of the amount column in invoices.csv? Amounts may contain commas. Two decimals, no commas." using python, total requires printed("python", "total", billed), like(billed, "#.#")
        waypoint received: Text "What is the sum of the received column in payments.csv, counting only payments whose reference contains an invoice number? Amounts may contain a pound sign or commas. Two decimals, no commas." after billed using python, total requires printed("python", "total", received), like(received, "#.#")
        waypoint owed: Text "How much is still owed: {billed} minus {received}? Two decimals." after received using python, total requires printed("python", "total", owed), like(owed, "#.#")
    }
}
