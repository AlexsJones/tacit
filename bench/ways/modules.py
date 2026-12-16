# Small programs, each with one fault. (name, correct source, right text, broken text, visible calls, hidden calls)
M = []
def add(name, src, right, wrong, seen, hidden): assert src.count(right) == 1, name; M.append((name, src.lstrip("\n"), right, wrong, seen, hidden))
add("basket", '''
def line_total(price, quantity):
    return price * quantity


def subtotal(lines):
    total = 0
    for price, quantity in lines:
        total += line_total(price, quantity)
    return total


def shipping(amount):
    if amount >= 50:
        return 0
    return 5


def grand_total(lines):
    amount = subtotal(lines)
    return amount + shipping(amount)
''', "amount >= 50", "amount > 50", ["subtotal([(10, 5)])", "grand_total([(10, 5)])", "grand_total([(10, 2)])"], ["grand_total([(50, 1)])", "grand_total([(49, 1)])", "grand_total([(60, 2)])", "shipping(50)"])
add("text", '''
def words(text):
    return [w for w in text.split(" ") if w]


def title(text):
    return " ".join(w[0].upper() + w[1:] for w in words(text))


def initials(text):
    return "".join(w[0].upper() for w in words(text))


def longest(text):
    best = ""
    for w in words(text):
        if len(w) > len(best):
            best = w
    return best
''', '[w for w in text.split(" ") if w]', 'text.split(" ")[:-1]', ["title('red green blue')", "initials('ada lovelace')", "longest('a bbb cc')"], ["title('one  two')", "initials('x y z')", "longest('aa b')", "words('p q')"])
add("temperature", '''
def to_celsius(f):
    return round((f - 32) * 5 / 9, 1)


def to_fahrenheit(c):
    return round(c * 9 / 5 + 32, 1)


def feels_like(c, wind):
    return round(c - wind * 0.2, 1)


def describe(c):
    if c < 0:
        return "freezing"
    if c < 15:
        return "cold"
    return "warm"


def report(f, wind):
    return describe(feels_like(to_celsius(f), wind))
''', "(f - 32) * 5 / 9", "f - 32 * 5 / 9", ["to_celsius(50)", "to_fahrenheit(10)", "report(68, 10)", "report(33, 10)"], ["to_celsius(212)", "to_celsius(32)", "report(60, 0)", "report(20, 5)"])
add("stock", '''
def available(stock, item):
    return stock.get(item, 0)


def reserve(stock, item, count):
    if available(stock, item) < count:
        return False
    stock[item] = available(stock, item) - count
    return True


def restock(stock, item, count):
    stock[item] = available(stock, item) + count
    return stock[item]


def low(stock, limit):
    return sorted(item for item in stock if stock[item] < limit)
''', "stock[item] = available(stock, item) + count", "stock[item] = count", ["restock({'nut': 3}, 'nut', 4)", "reserve({'nut': 3}, 'nut', 2)", "low({'a': 1, 'b': 9}, 5)"], ["restock({}, 'x', 2)", "restock({'x': 5}, 'x', 5)", "reserve({'nut': 1}, 'nut', 2)"])
add("grades", '''
def mean(marks):
    return sum(marks) / len(marks)


def drop_lowest(marks):
    return sorted(marks)[1:]


def letter(score):
    if score >= 90:
        return "A"
    if score >= 75:
        return "B"
    if score >= 60:
        return "C"
    return "F"


def final(marks):
    return letter(mean(drop_lowest(marks)))
''', "sorted(marks)[1:]", "sorted(marks)[:-1]", ["mean([80, 90])", "letter(75)", "final([40, 92, 94])"], ["drop_lowest([3, 1, 2])", "final([10, 60, 60])", "final([90, 90, 0])"])
add("dates", '''
DAYS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]


def leap(year):
    return year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)


def days_in(month, year):
    if month == 2 and leap(year):
        return 29
    return DAYS[month - 1]


def day_of_year(day, month, year):
    return sum(days_in(m, year) for m in range(1, month)) + day
''', "range(1, month)", "range(1, month + 1)", ["leap(2024)", "days_in(4, 2023)", "day_of_year(1, 2, 2023)"], ["day_of_year(1, 1, 2023)", "day_of_year(31, 12, 2024)", "day_of_year(1, 3, 2024)"])
add("queue", '''
def push(queue, name, priority):
    queue.append((priority, name))
    return queue


def order(queue):
    return sorted(queue, key=lambda entry: entry[0], reverse=True)


def next_up(queue):
    if not queue:
        return None
    return order(queue)[0][1]


def names(queue):
    return [name for priority, name in order(queue)]
''', "reverse=True", "reverse=False", ["next_up([(1, 'low'), (9, 'high')])", "names([(1, 'a'), (2, 'b')])", "next_up([])"], ["names([(5, 'm'), (7, 'n'), (6, 'o')])", "next_up([(3, 'x')])", "push([], 'z', 1)"])
add("geometry", '''
def area(w, h):
    return w * h


def perimeter(w, h):
    return 2 * (w + h)


def tiles(w, h, size):
    across = -(-w // size)
    down = -(-h // size)
    return across * down


def cost(w, h, size, price):
    return tiles(w, h, size) * price
''', "down = -(-h // size)", "down = h // size", ["area(3, 4)", "perimeter(3, 4)", "tiles(10, 10, 3)", "cost(9, 10, 3, 2)"], ["tiles(1, 1, 5)", "tiles(6, 7, 3)", "cost(3, 4, 3, 10)"])
add("bank", '''
def deposit(balance, amount):
    return balance + amount


def withdraw(balance, amount, overdraft=0):
    if balance - amount < -overdraft:
        return balance
    return balance - amount


def interest(balance, rate):
    return round(balance * rate / 100, 2)


def year_end(balance, rate):
    return deposit(balance, interest(balance, rate))
''', "balance - amount < -overdraft", "balance - amount < overdraft", ["withdraw(100, 50)", "withdraw(100, 120, 50)", "year_end(200, 5)"], ["withdraw(10, 20, 10)", "withdraw(10, 21, 10)", "withdraw(50, 50)"])
add("search", '''
def normal(text):
    return text.strip().lower()


def matches(entry, query):
    return normal(query) in normal(entry)


def find(entries, query):
    return [e for e in entries if matches(e, query)]


def count(entries, query):
    return len(find(entries, query))
''', "normal(query) in normal(entry)", "normal(entry) in normal(query)", ["find(['Blue pen', 'Red pen'], 'blue')", "count(['ab', 'abc'], 'B')", "normal(' X ')"], ["find(['a'], 'abc')", "count(['One', 'Two'], 'o')", "matches('Hello there', 'THERE')"])
add("schedule", '''
def minutes(clock):
    hours, mins = clock.split(":")
    return int(hours) * 60 + int(mins)


def length(start, end):
    return minutes(end) - minutes(start)


def overlap(a, b):
    return minutes(a[0]) < minutes(b[1]) and minutes(b[0]) < minutes(a[1])


def clashes(meetings):
    found = 0
    for i in range(len(meetings)):
        for j in range(i + 1, len(meetings)):
            if overlap(meetings[i], meetings[j]):
                found += 1
    return found
''', "range(i + 1, len(meetings))", "range(i, len(meetings))", ["length('09:00', '10:30')", "overlap(('09:00', '10:00'), ('09:30', '11:00'))", "clashes([('09:00', '10:00'), ('09:30', '11:00')])"], ["clashes([])", "clashes([('09:00', '10:00')])", "clashes([('09:00', '12:00'), ('10:00', '11:00'), ('10:30', '13:00')])"])
add("roman", '''
VALUES = [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")]


def to_roman(n):
    out = ""
    for value, mark in VALUES:
        while n >= value:
            out += mark
            n -= value
    return out


def chapter(n):
    return "Chapter " + to_roman(n)


def contents(titles):
    return [chapter(i + 1) + ": " + t for i, t in enumerate(titles)]
''', '(5, "V"), (4, "IV")', '(5, "V")', ["to_roman(6)", "chapter(4)", "contents(['Start', 'End'])"], ["to_roman(14)", "to_roman(9)", "to_roman(34)", "chapter(24)"])
add("parking", '''
def billed_hours(mins):
    return -(-mins // 60)


def price(mins):
    hours = billed_hours(mins)
    if hours <= 1:
        return 3
    return 3 + (hours - 1) * 2


def capped(mins):
    return min(price(mins), 15)


def receipt(plate, mins):
    return plate + ": " + str(capped(mins))
''', "min(price(mins), 15)", "max(price(mins), 15)", ["price(90)", "capped(90)", "receipt('AB1', 30)"], ["capped(2000)", "capped(60)", "receipt('Z', 600)"])
add("votes", '''
def tally(votes):
    counts = {}
    for v in votes:
        counts[v] = counts.get(v, 0) + 1
    return counts


def winner(votes):
    counts = tally(votes)
    return max(sorted(counts), key=lambda name: counts[name])


def share(votes, name):
    return round(100 * tally(votes).get(name, 0) / len(votes))


def majority(votes):
    return share(votes, winner(votes)) > 50
''', "counts.get(v, 0) + 1", "counts.get(v, 1) + 1", ["winner(['a', 'b', 'b'])", "share(['a', 'b', 'b', 'b'], 'b')", "majority(['a', 'a', 'b'])"], ["tally(['x'])", "share(['a', 'b'], 'a')", "majority(['a', 'b'])"])
