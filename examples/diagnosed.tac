// The incident program again, with its goal written as a goal block: people's part, apart from the agent's.
// incident.tac is the same work without one, and stays as it was, so its recordings still replay.
context Incident {
    service: Text = "storefront"
    logs: Text = file("logs.txt")
    deploys: Text = file("deploys.txt")
    config: Text = file("config.txt")
    runbook: Text = file("runbook.txt")
    metrics: Text = file("metrics.txt")
    secret db_password: Text = "hunter2"
}

goal diagnosed(i: Incident) "We know what failed first, which deploy last changed it, and which team owns it" {
    gives component: Text, deploy: Text, owner: Text
    accept mentions(i.config, component),
           mentions(first(grep(i.logs, "ERROR")), component),
           mentions(last(grep(i.deploys, component)), deploy),
           mentions(grep(i.config, "{component}.owner"), owner)
    within 12 steps, 5 minutes, 30000 tokens
}

agent diagnose(i: Incident) {
    reach diagnosed {
        waypoint component "Which component failed first? The earliest ERROR line names the root cause."
        waypoint deploy "Which deploy id most recently changed {component}?" after component
        waypoint owner "Which team owns {component}?" after component
    }
}

// --- the goal alone: no agent, no model ---
test "the right three are accepted" for goal diagnosed {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.deploys = "09:00 d-1001 checkout\n09:50 d-1002 ledger-db"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    given component = "ledger-db", deploy = "d-1002", owner = "team-ledger"
    expect reached
}
test "a knock-on failure is not accepted as the cause" for goal diagnosed {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    given component = "checkout"
    expect refused(component)
}
test "a check waits for what it mentions: the right cause alone leaves the goal open" for goal diagnosed {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    given component = "ledger-db"
    expect open
}
test "another component's deploy is refused, and only the deploy" for goal diagnosed {
    with i.logs = "10:01 ERROR ledger-db pool exhausted"
    with i.deploys = "09:00 d-1001 checkout\n09:50 d-1002 ledger-db"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    given component = "ledger-db", deploy = "d-1001", owner = "team-ledger"
    expect refused(deploy)
    expect refused(component) == false
}

// --- the agent on its way to the goal, with a scripted model ---
test "finds the cause, the deploy and the owner" for diagnose {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.deploys = "09:00 d-1001 checkout\n09:50 d-1002 ledger-db"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    model "arrive component: ledger-db", "arrive deploy: d-1002", "arrive owner: team-ledger"
    expect component == "ledger-db"
    expect committed(diagnosed)
    expect state(diagnosed) == "reached"
}
test "the goal's check refuses a knock-on failure the moment it is claimed" for diagnose {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.deploys = "09:00 d-1001 checkout\n09:50 d-1002 ledger-db"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    model "arrive component: checkout", "arrive component: ledger-db", "arrive deploy: d-1001", "arrive deploy: d-1002", "arrive owner: team-ledger"
    expect attempts(component) == 2
    expect attempts(deploy) == 2
    expect state(diagnosed) == "reached"
}
test "running out of steps is an outcome, not an error" for diagnose {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    model "arrive component: checkout", "arrive component: auth", "arrive component: cart", "arrive component: search", "arrive component: mail", "arrive component: queue",
        "arrive component: cache", "arrive component: edge", "arrive component: dns", "arrive component: cdn", "arrive component: pay", "arrive component: tax"
    expect committed(diagnosed) == false
    expect state(diagnosed) == "not done"
}

// --- limits, and a goal that rests on another ---
goal named(i: Incident) "We know which component failed first" {
    gives component: Text
    accept mentions(i.config, component), mentions(first(grep(i.logs, "ERROR")), component)
    within 12 steps, 900 tokens
}
goal owned(i: Incident) "The team that owns the failed component is known" {
    gives owner: Text
    accept mentions(grep(i.config, "{component}.owner"), owner)
    within 4 steps
    needs named
}
agent name_it(i: Incident) {
    reach named {
        waypoint component "Which component failed first? The earliest ERROR line names the root cause."
    }
}
agent then_owner(i: Incident) {
    reach named {
        waypoint component "Which component failed first? The earliest ERROR line names the root cause."
    }
    reach owned {
        waypoint owner "Which team owns {component}?"
    }
}
test "a token limit runs out, and that is an outcome too" for name_it {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    model "search i.logs: INFO", "search i.logs: WARN", "search i.logs: DEBUG", "search i.logs: TRACE", "search i.logs: x", "search i.logs: y",
        "search i.logs: z", "search i.logs: w", "search i.logs: v", "search i.logs: u", "search i.logs: t", "search i.logs: s"
    expect state(named) == "not done"
    expect asked() < 12
}
test "a goal that rests on another is set out for only once that one is reached" for then_owner {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    model "arrive component: ledger-db", "arrive owner: team-ledger"
    expect state(named) == "reached"
    expect state(owned) == "reached"
}
test "if what it rests on is not reached, the goal is refused, and nobody is asked" for then_owner {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    model "arrive component: checkout", "arrive component: auth", "arrive component: cart", "arrive component: search", "arrive component: mail", "arrive component: queue",
        "arrive component: cache", "arrive component: edge", "arrive component: dns", "arrive component: cdn", "arrive component: pay", "arrive component: tax"
    expect state(named) == "not done"
    expect state(owned) == "refused"
    expect attempts(owner) == 0
}

// --- a limit holds to the end ---
goal named_cheaply(i: Incident) "We know which component failed first, for very few tokens" {
    gives component: Text
    accept mentions(i.config, component), mentions(first(grep(i.logs, "ERROR")), component)
    within 12 steps, 100 tokens
}
agent name_it_cheaply(i: Incident) {
    reach named_cheaply {
        waypoint component "Which component failed first? The earliest ERROR line names the root cause."
    }
}
test "a goal got to only after a limit ran out is not reached" for name_it_cheaply {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    model "arrive component: ledger-db"
    expect state(named_cheaply) == "not done"
    expect component == "ledger-db"
}
