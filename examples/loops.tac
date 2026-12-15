// Loops, branches and settled questions.
context Queue {
    tickets: Text = "T-1 printer on fire\nT-2 password reset\nT-3 screen flickers"
    staff: Text = "ana = hardware\nbo = accounts"
    note: Text = "nothing yet"
}

// One question per ticket. Each pass starts from the same conversation.
agent triage(q: Queue) {
    for ticket in q.tickets {
        let team: "hardware" | "accounts" = ask "Which team handles: {ticket}?"
        commit team requires contains(q.staff, team) else revise 1
        if team == "accounts" { q.note = "{ticket} went to accounts" } else { q.note = "{ticket} went to hardware" }
    }
    if contains(q.note, "T-3") {
        let urgent: Bool = ask "Is {q.note} urgent?"
        commit urgent requires urgent == true
    }
}
test "a loop asks once per row and a branch picks by the answer" for triage {
    model "hardware", "accounts", "hardware", "true"
    expect commits(team) == 3
    expect asked() == 4
    expect q.note == "T-3 screen flickers went to hardware"
    expect committed(urgent)
}
test "a branch that is not taken asks nothing" for triage {
    with q.tickets = "T-2 password reset"
    model "accounts"
    expect asked() == 1
    expect q.note == "T-2 password reset went to accounts"
}
test "an answer inside a branch is checked too" for triage {
    with q.tickets = "T-3 screen flickers"
    model "hardware", "false"
    expect commits(team) == 1
    expect committed(urgent) == false
}
test "an empty loop asks nothing" for triage {
    with q.tickets = ""
    expect asked() == 0
}
test "nothing may rest on an answer refused inside a loop" for triage {
    with q.tickets = "T-3 screen flickers"
    with q.staff = "bo = accounts"
    model "hardware", "hardware", "true"
    expect commits(team) == 0
    expect committed(urgent) == false
}

agent gate(q: Queue) {
    let ready: Bool = ask "Are we ready?"
    commit ready requires ready == true
    if ready == true { q.note = "go" }
    let plan: Text = ask "What next, given {q.note}?"
    commit plan requires contains(q.note, plan)
}
test "a branch not taken because of a refused answer still taints what it would have set" for gate {
    model "false", "nothing"
    expect q.note == "nothing yet"
    expect committed(plan) == false
}
test "the same plan is fine when the answer behind the branch was accepted" for gate {
    model "true", "go"
    expect committed(plan)
}

test "a plan that has nothing to do with the note is refused" for gate {
    model "true", "lunch"
    expect committed(plan) == false
}

// Stops at the first ticket that needs a person.
agent first_fire(q: Queue) {
    for ticket in rows(q.tickets) {
        let fire: Bool = ask "Is this on fire: {ticket}?"
        commit fire requires contains(ticket, "T-")
        if fire == true { q.note = ticket stop }
    }
}
test "stop leaves the loop early, even from inside a branch" for first_fire {
    model "false", "true"
    expect asked() == 2
    expect q.note == "T-2 password reset"
}

test "a row that is not a ticket is refused" for first_fire {
    with q.tickets = "lunch menu"
    model "false"
    expect committed(fire) == false
}

// Code answers when exactly one word survives. Otherwise the model does.
agent lead(q: Queue) {
    let who: Text = settle {
        for w in words(q.staff) {
            if mentions(grep(q.staff, "= hardware"), w) { if like(w, "*") { if w != "hardware" { yield w } } }
        }
    } else ask "Who leads hardware?"
    commit who requires mentions(grep(q.staff, "= hardware"), who), who != "hardware" else revise 1
}
test "one survivor: settled by code, no model" for lead {
    expect who == "ana"
    expect settled(who)
    expect asked() == 0
    expect committed(who)
}
test "no survivor: falls back to the model" for lead {
    with q.staff = "bo = accounts"
    model "nobody", "nobody"
    expect asked() == 2
    expect committed(who) == false
}
test "two survivors: falls back to the model, which picks" for lead {
    with q.staff = "ana = hardware\ncy = hardware"
    model "cy"
    expect who == "cy"
    expect settled(who) == false
    expect asked() == 1
    expect committed(who)
}

test "the team's name is not its leader" for lead {
    with q.staff = "ana = hardware\ncy = hardware"
    model "hardware", "cy"
    expect attempts(who) == 2
}

// A settled answer is still a belief: the commit can refuse it, and then only the model may answer.
agent sloppy(q: Queue) {
    let who: Text = settle { for w in words(q.staff) { yield w stop } } else ask "Who leads accounts?"
    commit who requires mentions(grep(q.staff, "= accounts"), who) else revise 1
    let when: Text = ask "When did {who} start?"
    commit when requires mentions(q.note, when)
}
test "code that answers wrongly is refused, then the model is asked" for sloppy {
    with q.note = "2019"
    model "bo", "2019"
    expect who == "bo"
    expect attempts(who) == 2
    expect settled(who) == false
    expect committed(when)
}
test "a settled answer is redone when its source changes" for sloppy {
    with q.staff = "bo = accounts"
    with q.note = "2019"
    after ask 1 q.staff = "dee = accounts"
    model "2019", "2019"
    expect committed(when) == false
}
test "a date that is written nowhere is refused" for sloppy {
    with q.staff = "bo = accounts"
    model "1066"
    expect committed(when) == false
}
