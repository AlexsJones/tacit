tool share(amount: Money, among: Count)
    -> List<Money>
    "Share evenly. Spare pennies go to the first."
    always "sum(result) == amount",
           "len(result) == among",
           "abs(result[0]) >= abs(result[-1])"
    = python """
def share(amount, among):
    each = amount * 100 // among / 100
    first = amount - each * (among - 1)
    return [first] + [each] * (among - 1)
""" alone
