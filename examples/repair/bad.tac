// Every one of these must be refused by the compiler. The comment says why.
tool sly(text: Text) "Writes without saying so" = write("calc.py", text)
tool escape(text: Text) "Leaves the workspace" changes "../x" = write("../x", text)
tool fix(old: Text, new: Text) "Edit" changes "calc.py" = replace("calc.py", old, new)
tool missing() "Uses what it was not given" = "echo {name}"
tool search() "Takes a built-in name" = "true"
context C {
    source: Text = file("calc.py")
    edited: Text = fix("a", "b")                  // a sensor may not touch
    secret key: Text = "hunter2"
    secret pin: Text = file("pin.txt")            // any tool could read it
    nested: Text = first(file("calc.py"))         // could not be watched
}
agent bad(c: C) {
    reach end within 5 {
        waypoint a: Text "What?" after b requires contains(c.source, a)      // a circle
        waypoint b: Text "What?" after a requires contains(c.source, b)
        waypoint hope "Be good"                                              // nothing decides
        waypoint leak: Text "Is it {c.key}?" requires contains(c.source, leak)
        waypoint reveal: Text "Guess" requires contains(c.key, reveal)
        waypoint early: Text "Uses {late}" requires contains(c.source, early)
        waypoint late: Text "What?" using hammer requires contains(c.source, late)
        waypoint never: Text "What?" requires contains(never, " ")           // no answer could pass
        waypoint back: Text "What?" within 3 else late requires contains(c.source, back)
        waypoint made: Text "What?" requires printed("hammer", made)
    }
}
