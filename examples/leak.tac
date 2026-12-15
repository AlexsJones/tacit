// Every line here that should not compile, does not.
context Account { name: Text = "acme" secret token: Text = "sk-123" }
agent summarise(a: Account) {
    let header = "Bearer {a.token}"
    let note: Text = ask "Summarise the account {a.name} using {header}"
    let risk: "low" | "high" = ask "How risky is {a.name}?"
    commit risk requires risk == "medium"
    commit note requires contains(a.name, "acme")
}
