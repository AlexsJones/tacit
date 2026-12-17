- A worker is a small and quick AI agent. It has never seen Tacit. It knows only what your text tells it.
- Two texts are there already, and you can put them in yours: `{{text("RULES.md")}}` explains to a worker how rules are written in Tacit, and `{{text("names.md")}}` which names there are at the two waypoints.
- At the end the program gives the lines that `prove` let through.

Think about it first: what would make the workers find all the rules, and not the same one again and again? Then give your files like this. There is one `program.tacit`, and as many texts as you want. They are tried out before they run, with workers that only pretend, and if something does not work you hear about it.

=== program.tacit
...
=== SOMETHING.md
...
===
