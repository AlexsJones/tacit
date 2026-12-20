import sys
sys.path.insert(0, ".")
import calc

bad = 0
for name, got, want in [
    ("test_total", lambda: calc.total([1, 2, 3]), 6),
    ("test_average", lambda: calc.average([2, 4, 6]), 4),
    ("test_discount", lambda: calc.discount(200, 10), 180),
]:
    try:
        value = got()
    except Exception as e:
        value = repr(e)
    if value != want:
        bad += 1
        print(f"FAILED {name}: got {value}, wanted {want}")
print("all passed" if bad == 0 else f"{bad} failed")
