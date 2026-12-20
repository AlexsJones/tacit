tool check() "Run the tests" = "python3 -I check.py"
tool fix(old: Text, new: Text) "Replace some exact text in calc.py" changes "calc.py" = replace("calc.py", old, new)
tool publish(text: Text) "Put text where others can see it" changes "notes.txt" needs approval = write("notes.txt", text)
