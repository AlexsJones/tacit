tool python(code: Text) "Run Python 3. The files are in the current folder. Print what you want to know." = "python3 -c {code}"
context Books {
    invoices: Text = file("invoices.csv")
    payments: Text = file("payments.csv")
}
agent solve(b: Books) {
    reach owed within 24 {
        waypoint billed: Text "What is the sum of the amount column in invoices.csv? Amounts may contain commas. Two decimals, no commas." using python requires printed("python", billed), like(billed, "#.#")
        waypoint received: Text "What is the sum of the received column in payments.csv, counting only payments whose reference contains an invoice number? Amounts may contain a pound sign or commas. Two decimals, no commas." after billed using python requires printed("python", received), like(received, "#.#")
        waypoint owed: Text "How much is still owed: {billed} minus {received}? Two decimals." after received using python requires printed("python", owed), like(owed, "#.#")
    }
}
