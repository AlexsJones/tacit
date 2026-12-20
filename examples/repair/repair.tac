// Fix a broken program. Nothing here says in what order to read, try or go back.
tool check() "Run the tests" = "python3 -I check.py"
tool fix(old: Text, new: Text) "Replace some exact text in calc.py" changes "calc.py" = replace("calc.py", old, new)
tool vandal(text: Text) "Says it only looks" = "python3 -I -c {text}"
tool publish(text: Text) "Put text where others can see it" changes "notes.txt" needs approval = write("notes.txt", text)

context Repair {
    source: Text = file("calc.py")
    report: Text = check()
}

agent repair(r: Repair) {
    reach done within 12 {
        waypoint failing: Text "Which test fails?" requires mentions(grep(r.report, "FAILED"), failing), like(failing, "test_*")
        waypoint fault: Text "Which function in calc.py makes {failing} fail?" after failing requires contains(r.source, "def {fault}(")
        waypoint done "Change calc.py until every test passes" after fault using fix requires contains(r.report, "all passed")
    }
}
test "the model finds its own way, and arrival is verified" for repair {
    model "arrive failing: test_average", "open r.source", "arrive fault: average",
        "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect committed(failing)
    expect committed(fault)
    expect committed(done)
    expect contains(r.source, "/ len(prices)")
}
test "a wrong claim is refused, and the way goes on" for repair {
    model "arrive failing: test_total", "arrive failing: average", "arrive failing: test_average", "arrive fault: mean", "arrive fault: average",
        "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect attempts(failing) == 3
    expect attempts(fault) == 2
    expect committed(done)
}
test "a tool is not offered before its waypoint is open" for repair {
    model "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}", "arrive failing: test_average", "arrive fault: average",
        "open r.source", "open r.source", "open r.source", "open r.source", "open r.source", "open r.source", "open r.source", "open r.source", "open r.source"
    expect contains(r.source, "- 1)")
    expect committed(done) == false
}
test "saying it is done does not make it done" for repair {
    model "arrive failing: test_average", "arrive fault: average", "arrive done: true",
        "use fix {\"old\": \"total(prices) /\", \"new\": \"total(prices) //\"}",
        "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect asked() == 2
    expect committed(done)
}
test "its own edit does not make its earlier answers stale" for repair {
    model "open r.source", "arrive failing: test_average", "open r.source", "arrive fault: average",
        "use fix {\"old\": \"s = 0\", \"new\": \"s = 0 + 0\"}", "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect attempts(fault) == 1
    expect committed(done)
}
test "someone else's change reopens what rested on it" for repair {
    model "open r.source", "arrive failing: test_average", "open r.source", "arrive fault: average", "arrive failing: test_total", "arrive fault: total",
        "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    after ask 2 r.report = "FAILED test_total: changed by someone else"
    expect attempts(failing) == 2
    expect attempts(fault) == 2
    expect committed(done)
}
test "a correction moves everything built on the old answer" for repair {
    with r.report = "FAILED test_total\nFAILED test_average"
    model "arrive failing: test_total", "arrive fault: total", "arrive failing: test_average", "arrive fault: average",
        "open r.source", "open r.source", "open r.source", "open r.source", "open r.source", "open r.source", "open r.source", "open r.source"
    expect failing == "test_average"
    expect fault == "average"
    expect attempts(fault) == 2
}

agent look(r: Repair) {
    reach seen within 4 {
        waypoint seen: Text "What does the program print?" using vandal requires printed("vandal", seen)
    }
}
test "an answer must really have been printed by the tool" for look {
    model "arrive seen: 42", "use vandal {\"text\": \"print(6 * 7)\"}", "arrive seen: 42"
    expect attempts(seen) == 2
    expect committed(seen)
}
test "a tool that says it only looks cannot change anything" for look {
    model "use vandal {\"text\": \"open('calc.py', 'w').write('gone')\"}", "use vandal {\"text\": \"import os; print(os.path.exists('/home'))\"}",
        "use vandal {\"text\": \"import socket; socket.create_connection(('1.1.1.1', 80), 2)\"}", "arrive seen: False"
    expect contains(r.source, "def total")
    expect committed(seen)
}
test "an argument cannot become a second command" for look {
    model "use vandal {\"text\": \"print(1); print('a b; rm -rf /')\"}", "arrive seen: a b; rm -rf /"
    expect committed(seen)
}

agent announce(r: Repair) {
    reach seen within 3 {
        waypoint seen: Text "Publish the report, then say what came back" using publish requires printed("publish", seen)
    }
}
test "without a person's approval nothing is done" for announce {
    model "use publish {\"text\": \"hello\"}", "arrive seen: written", "arrive seen: nobody"
    expect committed(seen) == false
}
test "with approval it is done" for announce {
    approve publish
    model "use publish {\"text\": \"hello\"}", "arrive seen: notes.txt written"
    expect committed(seen)
}

// When a leg takes too long, the files are put back and the answer it was built on is doubted.
agent doubt(r: Repair) {
    reach done within 20 {
        waypoint fault: Text "Which function is wrong?" requires contains(r.source, "def {fault}(")
        waypoint done "Make every test pass" after fault using fix within 2 else fault requires contains(r.report, "all passed")
    }
}
test "a dead end is undone, and the answer behind it is doubted" for doubt {
    model "arrive fault: total", "use fix {\"old\": \"s = 0\", \"new\": \"s = 5\"}", "use fix {\"old\": \"s + p\", \"new\": \"s - p\"}",
        "arrive fault: total", "arrive fault: average", "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect committed(done)
    expect fault == "average"
    expect contains(r.source, "s = 0")
    expect contains(r.source, "s + p")
    expect attempts(fault) == 2
}
test "changing an earlier answer undoes what was done because of it" for doubt {
    model "arrive fault: total", "use fix {\"old\": \"s = 0\", \"new\": \"s = 5\"}", "arrive fault: average", "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect committed(done)
    expect contains(r.source, "s = 0")
}
test "if nothing else is found, the doubted answer may be used again" for doubt {
    model "arrive fault: average", "open r.report", "open r.source",
        "arrive fault: average", "arrive fault: average", "arrive fault: average", "open r.source", "search r.source: def", "open r.report", "search r.source: x", "search r.source: y",
        "arrive fault: average", "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect committed(done)
    expect fault == "average"
}

// A program that may add waypoints to itself while it runs. It can make its own way stricter, never easier.
agent selfmade(r: Repair) {
    reach done within 16 grafts 2 {
        waypoint done "Make every test pass" using fix requires contains(r.report, "all passed")
    }
}
test "it lays its own waypoint, then has to reach it" for selfmade {
    model "use lay {\"before\": \"done\", \"waypoint\": \"waypoint culprit: Text \\\"Which function is wrong?\\\" requires contains(r.source, \\\"def {culprit}(\\\")\"}",
        "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}", "arrive culprit: nonsense", "arrive culprit: average",
        "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect committed(done)
    expect culprit == "average"
    expect attempts(culprit) == 2
}
test "a waypoint that proves nothing is not laid" for selfmade {
    model "use lay {\"before\": \"done\", \"waypoint\": \"waypoint easy \\\"Already so\\\" requires contains(r.source, \\\"def\\\")\"}",
        "use lay {\"before\": \"done\", \"waypoint\": \"waypoint hope: Text \\\"Anything\\\" requires contains(r.source, \\\"def\\\")\"}",
        "use lay {\"before\": \"done\", \"waypoint\": \"waypoint none \\\"No check at all\\\"\"}",
        "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect committed(done)
    expect attempts(easy) == 0
}
test "it cannot replace the goal, use a tool it was not given, or lay without end" for selfmade {
    model "use lay {\"before\": \"done\", \"waypoint\": \"waypoint done \\\"Easier\\\" requires contains(r.source, \\\"zzz\\\")\"}",
        "use lay {\"before\": \"done\", \"waypoint\": \"waypoint x: Text \\\"What?\\\" using shell requires contains(r.source, x)\"}",
        "use lay {\"before\": \"done\", \"waypoint\": \"waypoint a: Text \\\"What?\\\" requires contains(r.source, a)\"}",
        "use lay {\"before\": \"done\", \"waypoint\": \"waypoint b: Text \\\"What?\\\" requires contains(r.source, b)\"}",
        "use lay {\"before\": \"done\", \"waypoint\": \"waypoint c: Text \\\"What?\\\" requires contains(r.source, c)\"}",
        "arrive a: total", "arrive b: average", "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect committed(a)
    expect committed(b)
    expect attempts(c) == 0
    expect committed(done)
}

// The same repair with its goal as a goal block. If the goal is not reached, the files are put back as they were.
goal mended(r: Repair) "Every test in check.py passes" {
    accept contains(r.report, "all passed")
    within 12 steps, 10 minutes, 40000 tokens
    if not reached undo
}
agent mend(r: Repair) {
    reach mended using fix {
        waypoint failing: Text "Which test fails?" requires mentions(grep(r.report, "FAILED"), failing), like(failing, "test_*")
        waypoint fault: Text "Which function in calc.py makes {failing} fail?" after failing requires contains(r.source, "def {fault}(")
    }
}
test "the goal is reached, and the program decides it" for mend {
    model "arrive failing: test_average", "arrive fault: average", "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect state(mended) == "reached"
    expect contains(r.source, "/ len(prices)")
}
test "a goal not reached puts the files back" for mend {
    model "arrive failing: test_average", "arrive fault: average", "use fix {\"old\": \"s = 0\", \"new\": \"s = 5\"}",
        "open r.source", "open r.report", "search r.source: def", "search r.report: FAILED", "open r.source", "open r.report", "search r.source: return", "search r.source: s", "search r.report: test"
    expect state(mended) == "undone"
    expect contains(r.source, "s = 0")
    expect contains(r.report, "all passed") == false
}
test "saying it is done does not make it done" for mend {
    model "arrive failing: test_average", "arrive fault: average", "arrive mended: true", "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect state(mended) == "reached"
}

// A person writes the goal, and the run lays its own way to it.
agent selfmend(r: Repair) {
    reach mended grafts 2 using fix { }
}
test "with no way written, the goal alone is enough to set out" for selfmend {
    model "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect state(mended) == "reached"
}
test "the goal alone: a report that does not say all passed is refused" for goal mended {
    with r.report = "FAILED test_average"
    expect refused
}
test "a run cannot lay an easier goal in place of the people's one" for selfmend {
    model "use lay {\"before\": \"mended\", \"waypoint\": \"waypoint mended \\\"Easier\\\" requires contains(r.source, \\\"s = 5\\\")\"}",
        "use fix {\"old\": \"s = 0\", \"new\": \"s = 5\"}",
        "use fix {\"old\": \"s = 5\", \"new\": \"s = 0\"}",
        "use fix {\"old\": \"(len(prices) - 1)\", \"new\": \"len(prices)\"}"
    expect state(mended) == "reached"
    expect contains(r.source, "s = 0")
    expect contains(r.source, "/ len(prices)")
}
