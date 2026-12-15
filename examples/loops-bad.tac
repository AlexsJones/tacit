// None of this should compile.
context Vault { name: Text = "acme" secret pin: Text = "1234" }
agent leaky(v: Vault) {
    if v.pin == "1234" { let hint: Text = ask "Say something about {v.name}" commit hint requires contains(v.name, hint) }
    let code: Text = settle { for w in words(v.pin) { yield w } } else ask "What is the code?"
    commit code requires contains(v.name, code)
    let quiet: Text = settle { for w in words(v.name) { let x = w } } else ask "Anything?"
    commit quiet requires contains(v.name, quiet)
    let nested: Text = settle { let y = ask "cheat?" yield y } else ask "Anything?"
    commit nested requires contains(v.name, nested)
    for w in words(v.name) { let inner = w }
    let after = inner
    yield after
    stop
}
