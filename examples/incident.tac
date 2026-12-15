// Find what broke, which deploy did it, and who owns it.
context Incident {
    service: Text = "storefront"
    logs: Text = file("logs.txt")
    deploys: Text = file("deploys.txt")
    config: Text = file("config.txt")
    runbook: Text = file("runbook.txt")
    metrics: Text = file("metrics.txt")
    secret db_password: Text = "hunter2"
}

agent diagnose(i: Incident) {
    let component: Text = ask "Which component failed first? The earliest ERROR line in the logs names the root cause; later errors are knock-on failures. Answer with the component name only."
    commit component requires mentions(i.config, component), mentions(first(grep(i.logs, "ERROR")), component) else revise 2

    let history = grep(i.deploys, component)
    let deploy: Text = ask "Which deploy id most recently changed {component}? Answer with the id only, like d-1234."
    commit deploy requires mentions(last(history), deploy) else revise 2

    let owner: Text = ask "According to the config, which team owns {component}? Answer with the team name only."
    commit owner requires mentions(grep(i.config, "{component}.owner"), owner) else revise 2
}

test "finds the cause, the deploy and the owner" for diagnose {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.deploys = "09:00 d-1001 checkout\n09:50 d-1002 ledger-db"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    model "ledger-db", "d-1002", "team-ledger"
    expect component == "ledger-db"
    expect committed(owner)
    expect attempts(component) == 1
}

test "a made-up component is rejected, then corrected" for diagnose {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR mystery-box timeout"
    with i.deploys = "09:50 d-1002 ledger-db"
    with i.config = "ledger-db.owner = team-ledger"
    model "mystery-box", "ledger-db", "d-1002", "team-ledger"
    expect committed(component)
    expect attempts(component) == 2
}

test "the log changes after the answer, so the answer is redone" for diagnose {
    with i.logs = "10:02 ERROR checkout timeout"
    with i.deploys = "09:50 d-1002 ledger-db\n09:00 d-1001 checkout"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    after ask 1 i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    model "checkout", "ledger-db", "d-1002", "team-ledger"
    expect component == "ledger-db"
    expect attempts(component) == 2
}

test "a change to something never read does not disturb the answer" for diagnose {
    model "search i.logs: ERROR", "ledger-db", "search i.deploys: ledger-db", "d-1002", "search i.config: ledger-db", "team-ledger"
    after ask 1 i.metrics = file("runbook.txt")
    expect component == "ledger-db"
    expect attempts(component) == 1
}

test "a word from the error line that is not a component is rejected" for diagnose {
    with i.logs = "10:01 ERROR ledger-db pool exhausted"
    with i.deploys = "09:50 d-1002 ledger-db"
    with i.config = "ledger-db.owner = team-ledger"
    model "exhausted", "ledger-db", "d-1002", "team-ledger"
    expect attempts(component) == 2
}

test "naming a healthy component is rejected" for diagnose {
    with i.logs = "10:00 INFO checkout ok\n10:01 ERROR ledger-db pool exhausted"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    model "checkout", "ledger-db", "d-1002", "team-ledger"
    expect attempts(component) == 2
}

test "another component's deploy and owner are rejected" for diagnose {
    with i.logs = "10:01 ERROR ledger-db pool exhausted"
    with i.deploys = "09:00 d-1001 checkout\n09:50 d-1002 ledger-db"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    model "ledger-db", "d-1001", "d-1002", "team-shop", "team-ledger"
    expect attempts(deploy) == 2
    expect attempts(owner) == 2
}

test "nothing is built on a rejected answer" for diagnose {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.deploys = "09:00 d-1001 checkout\n09:50 d-1002 ledger-db"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    model "checkout", "checkout", "checkout", "d-1001", "team-shop"
    expect committed(component) == false
    expect committed(deploy) == false
    expect committed(owner) == false
}
