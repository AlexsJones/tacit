tool python(code: Text) "Run Python" = "python3 -c {code}"

context Books {
    invoices: Text = file("invoices.csv")
    bank: Text = file("bank.csv")
}

agent close_the_month(b: Books) {
    reach owed within 24 grafts 3 coins 5 {
        waypoint matched: Text "Which payment belongs to which invoice?"
            using python requires printed("python", "word", matched)
        waypoint owed: Text "What does each customer still owe?"
            after matched using python requires printed("python", "word", owed)
    }
}
