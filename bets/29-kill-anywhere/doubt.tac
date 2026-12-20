// The `doubt` agent of examples/repair/repair.tac, alone in a file so that it is the one that runs.
// When a leg takes too long, the files are put back and the answer it was built on is doubted.
// Run with --data examples/repair.
tool check() "Run the tests" = "python3 -I check.py"
tool fix(old: Text, new: Text) "Replace some exact text in calc.py" changes "calc.py" = replace("calc.py", old, new)

context Repair {
    source: Text = file("calc.py")
    report: Text = check()
}

agent doubt(r: Repair) {
    reach done within 20 {
        waypoint fault: Text "Which function is wrong?" requires contains(r.source, "def {fault}(")
        waypoint done "Make every test pass" after fault using fix within 2 else fault requires contains(r.report, "all passed")
    }
}
