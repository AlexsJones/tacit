tool fix(old: Text, new: Text) "Replace some exact text in code_under_test.py" changes "code_under_test.py" = replace("code_under_test.py", old, new)
tool check() "Run the tests" = "python3 -I check.py"
context Repair {
    source: Text = file("code_under_test.py")
    report: Text = check()
}
agent solve(r: Repair) {
    reach done within 24 {
        waypoint done "The report lists calls that give the wrong result. Read the source. Find which function contains the mistake. It may be one that the failing call uses. Correct the mistake so that every test passes." using fix within 6 requires contains(r.report, "all passed")
    }
}
