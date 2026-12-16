tool fix(old: Text, new: Text) "Replace some exact text in code_under_test.py" changes "code_under_test.py" = replace("code_under_test.py", old, new)
tool check() "Run the tests" = "python3 -I check.py"
context Repair {
    source: Text = file("code_under_test.py")
    report: Text = check()
}
agent solve(r: Repair) {
    reach done within 24 {
        waypoint fault: Text "The report lists calls that give the wrong result. Read the source. Which function contains the mistake? It may be one that the failing call uses." requires contains(r.source, "def {fault}(")
        waypoint done "Correct the mistake in the function {fault} so that every test passes." after fault using fix within 6 else fault requires contains(r.report, "all passed")
    }
}
