def total(prices):
    s = 0
    for p in prices:
        s = s + p
    return s


def average(prices):
    return total(prices) / (len(prices) - 1)


def discount(price, percent):
    return price - price * percent / 100
