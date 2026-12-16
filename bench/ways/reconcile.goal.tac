tool python(code: Text) "Run Python 3. The files are in the current folder. Print what you want to know." = "python3 -c {code}"
context Books {
    invoices: Text = file("invoices.csv")
    payments: Text = file("payments.csv")
}
agent solve(b: Books) {
    reach owed within 24 {
        waypoint owed: Text "How much is still owed? That is the sum of the amount column in invoices.csv, minus the sum of the received column in payments.csv, counting only payments whose reference contains an invoice number. Amounts may contain a pound sign or commas. Two decimals, no commas." using python requires printed("python", owed), like(owed, "#.#")
    }
}
