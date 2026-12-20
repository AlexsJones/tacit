// The `mend` agent of examples/repair/repair.tac, alone in a file so that it is the one that runs.
// Its goal is a goal block with a time limit, so tool time is recorded, and if it is not reached the files are put back.
// Run with --data examples/repair.
tool check() "Run the tests" = "python3 -I check.py"
tool fix(old: Text, new: Text) "Replace some exact text in calc.py" changes "calc.py" = replace("calc.py", old, new)

context Repair {
    source: Text = file("calc.py")
    report: Text = check()
}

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
