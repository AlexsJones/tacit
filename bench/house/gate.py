"""Is the task itself sound? No model, about ten seconds.   usage: gate.py [MONTHS]
1. The generator and a separate solver agree on every balance.   2. Each rule in a month really changes a balance, and no rule that is absent does.
3. Every customer that a rule touches is touched by one only.   4. No two sets of messages share a sentence."""
import collections, itertools, os, sys, tempfile
import books, messages, solve
def gate(n=1000):
    seen, sizes = collections.Counter(), collections.Counter()
    with tempfile.TemporaryDirectory() as t:
        for i in range(n):
            d = f"{t}/{i}"; z = books.make(d, f"gate/{i}", ("shown", "picked", "exam")[i % 3]); full = solve.solve(d, z["missing"])
            assert full == z["want"], (i, full, z)
            touched = {}
            for rule in solve.ALL:
                less = solve.solve(d, z["missing"], set(solve.ALL) - {rule}); hit = {c for c in full if less[c] != full[c]}
                assert bool(hit) == (rule in z["rules"]), (i, rule, hit, z)
                for c in hit: assert c not in touched, (i, c, rule, touched); touched[c] = rule
            assert touched == z["where"], (i, touched, z["where"]); seen.update(z["rules"]); sizes[len(z["rules"])] += 1
    for k in (messages.GONE, messages.OTHER):
        for a, b in itertools.combinations(k.values(), 2): assert not set(a) & set(b)
    return n, dict(seen), dict(sizes)
if __name__ == "__main__": n, seen, sizes = gate(int(sys.argv[1]) if len(sys.argv) > 1 else 1000); print(f"{n} months: two solvers agree on every balance, and every wrong balance has one cause.\nmonths with each rule: {seen}\nmonths with 1, 2 and 3 rules: {[sizes[k] for k in (1, 2, 3)]}")
