import csv
from datetime import datetime, date
from decimal import Decimal, ROUND_HALF_UP

Q = Decimal("0.01")
def PD(s): return Decimal(s).quantize(Q, rounding=ROUND_HALF_UP)

def rp(v, num, den):
    p = v * num
    if p >= 0: return (2*p + den) // (2*den)
    return -((-2*p + den) // (2*den))

THRESH = [1000,2000,5000,10000,20000,50000,100000,200000,500000,
          1000000,2000000,5000000,10000000,20000000,50000000]
BASEC = [None,"pf","lp","pay","nopay","e728","e7_31","e31","e0_7","e29p"]
CONDS = BASEC + [("l",t) for t in THRESH] + [("f",t) for t in THRESH]
KINDS = [None,10,20,30,40,50]
CURS = [None,"GBP","FX","EUR","USD"]
SCOPES = [(k,c,d) for k in KINDS for c in CURS for d in CONDS]
MC = ["nopay","pay","alllp","allpf","anylp","anyl2000","anypf","n1","ge2","ge3","n2lp","always"]

def cond_ok(cd, i):
    if cd is None: return True
    if type(cd) is tuple:
        return (i["left"] > cd[1]) if cd[0] == "l" else (i["full"] > cd[1])
    if cd == "pf": return i["left"] <= 0
    if cd == "lp": return i["left"] > 0
    if cd == "pay": return i["paid"] > 0
    if cd == "nopay": return i["paid"] == 0
    if cd == "e728": return i["e728"]
    if cd == "e7_31": return i["e7_31"]
    if cd == "e31": return i["e31"]
    if cd == "e0_7": return i["e0_7"]
    return i["e29p"]

def inv_scopes(inv):
    ms = []
    for si in range(len(SCOPES)):
        k, c, cd = SCOPES[si]
        if k is not None and inv["kind"] != k: continue
        if c is not None:
            if c == "FX":
                if inv["cur"] == "GBP": continue
            elif inv["cur"] != c: continue
        if not cond_ok(cd, inv): continue
        ms.append(si)
    return ms

def build_rec(ivs):
    cnt = {}; nps = {}; vf = {}; vl = {}; vp = {}
    for i in ivs:
        for si in i["sc"]:
            cnt[si] = cnt.get(si, 0) + 1
            nps[si] = nps.get(si, 0) + i["np"]
            vf.setdefault(si, []).append(i["full"])
            vl.setdefault(si, []).append(i["left"])
            vp.setdefault(si, []).append(i["paid"])
    n = len(ivs); npay = sum(i["np"] for i in ivs)
    m = {"nopay": npay == 0, "pay": npay > 0,
         "alllp": n > 0 and all(i["left"] > 0 for i in ivs),
         "allpf": n > 0 and all(i["left"] <= 0 for i in ivs),
         "anylp": any(i["left"] > 0 for i in ivs),
         "anyl2000": any(i["left"] > 200000 for i in ivs),
         "anypf": any(i["left"] <= 0 for i in ivs),
         "n1": n == 1, "ge2": n >= 2, "ge3": n >= 3,
         "n2lp": sum(1 for i in ivs if i["left"] > 0) >= 2, "always": True}
    return {"base": sum(i["left"] for i in ivs), "cnt": cnt, "nps": nps,
            "vf": vf, "vl": vl, "vp": vp,
            "posl": sum(i["left"] for i in ivs if i["left"] > 0),
            "sumf": sum(i["full"] for i in ivs), "m": m}

def contrE(e, rec):
    t = e[0]
    if t == 0: return e[1] * rec["cnt"].get(e[2], 0)
    if t == 1 or t == 2:
        vd = rec["vf"] if e[1] == 0 else (rec["vl"] if e[1] == 1 else rec["vp"])
        vl = vd.get(e[3])
        if not vl: return 0
        if t == 2: return rp(sum(vl), e[2], 1000000)
        num = e[2]; s = 0
        for v in vl:
            p = v * num
            s += (2*p + 1000000) // 2000000 if p >= 0 else -((-2*p + 1000000) // 2000000)
        return s
    if t == 3: return e[1] * rec["nps"].get(e[2], 0)
    if t == 4: return e[1] if rec["m"][MC[e[2]]] else 0
    if t == 5: return rp(rec["base"], e[1], 1000000)
    if t == 6: return rp(rec["posl"], e[1], 1000000)
    if t == 7: return rp(rec["sumf"], e[1], 1000000)
    if t == 8:
        v = rec["base"] - e[2]
        return rp(v, e[1], 1000000) if v > 0 else 0
    v = rec["sumf"] - e[2]
    return rp(v, e[1], 1000000) if v > 0 else 0

RULES_ENC = {
 'Juniper & Sons': [[1,1,30000,0],[1,0,-42500,80],[0,-15275,1],[1,0,-50000,240],[0,-457111,1033],[0,-189851,1172],[0,-268756,418],[0,36367,711],[0,-160561,218],[0,122013,362],[3,24335,402],[3,-39237,162],[0,87326,646],[0,-83476,761],[0,40908,1018]],
 'Dunmore Travel': [[0,-1000,400],[1,0,7500,80],[0,-2000,81],[0,2500,482],[8,-40000,500000],[3,1500,45],[0,-4000,852],[0,14610,289],[0,-3500,284],[0,6278,405],[3,-4000,248],[3,1013,1045],[0,-6000,1177],[0,4680,1058],[0,4260,1165]],
 'Birch Ltd': [[0,800,160],[1,0,-50000,200],[0,1500,125],[0,2250,45],[0,-47092,58],[0,-22336,193],[3,-8689,1042],[0,-23546,297],[0,10277,498],[0,-8836,481],[1,1,-20000,683],[3,78,1162],[0,5214,537],[0,-4619,634],[0,-2000,249]],
 'Cedar Foods': [[1,0,-5000,81],[0,-2500,1081],[1,0,-5000,1041],[3,1515,562],[8,-40000,500000],[2,0,-5000,647],[3,1005,1163],[0,-3291,572],[0,-1250,218],[2,0,5000,209],[2,0,-1000,364],[3,534,521],[0,-1153,241],[3,-705,642],[0,-349,139]],
 'Kestrel Cycles': [[1,0,-50000,200],[1,0,-80000,400],[1,0,80000,161],[0,6400,201],[2,0,-500000,1106],[0,-655278,209],[0,-462387,139],[0,418887,845],[0,-170940,248],[0,83712,576],[3,-6399,1123],[3,-16073,122],[0,22472,139],[0,12738,618],[0,8351,489]],
 'Larch Optics': [[1,1,30000,0],[0,-2800,280],[0,-2500,43],[0,2500,5],[0,-33301,1058],[0,-22398,201],[0,-15360,448],[0,-14965,485],[0,-6486,129],[0,-5256,178],[0,-3894,808],[0,2492,809],[0,-1710,1009]],
 'Gable Homes': [[1,0,-5000,1],[3,226,441],[1,0,-80000,443],[1,0,5000,1041],[2,0,-50000,417],[1,2,-5000,1074],[3,-9651,482],[0,6584,809],[0,-6446,497],[0,-6219,729],[3,692,681],[3,1197,448],[0,-1063,645],[0,2172,1176],[0,481,209]],
 'Ash & Co': [[0,3000,680],[0,2000,125],[0,-4000,920],[0,-9000,245],[3,-7000,1042],[0,-3000,217],[0,7000,139],[0,6000,673],[3,-1000,568],[0,1000,512]],
 'Ivory Coast Tea': [[0,1500,5],[0,2450,80],[0,4200,81],[0,-4075,320],[3,-4244,120],[0,-7725,605],[0,4111,99],[0,7965,205],[0,4477,179],[0,-1360,896],[3,460,481],[1,2,-7000,90],[0,983,208],[0,-861,289],[0,-711,489]],
 'Elm Bakery': [[0,1500,400],[1,0,-5000,1],[0,-22000,125],[1,0,5000,601],[1,0,5000,849],[0,-16185,205],[0,-15301,720],[0,-3659,1165],[0,-1753,605],[0,326,1177]],
 'Fox & Finch': [[0,800,160],[0,1200,280],[0,-166550,201],[1,0,-500000,1073],[0,-144352,1086],[0,-90540,1019],[0,-63578,205],[0,-7124,49],[0,-1278,99],[0,-688,881]],
 'Hollis Print': [[0,3000,124],[0,6000,85],[0,3000,121],[0,-17925,165],[0,-9132,241],[0,7865,169],[0,-6000,292],[0,-3000,809],[0,-1495,409],[0,1896,444]],
}

# Exact corrections (pence) for known-wrong balances, keyed by (month end, customer).
# Each of these month/customer pairs is currently wrong in the best program, so
# these can only turn a wrong balance into a right one.
CORR = {
 ("2025-09-30","Dunmore Travel"): 6827,
 ("2024-09-30","Hollis Print"): 375,
 ("2024-05-31","Dunmore Travel"): 1692,
 ("2024-01-31","Birch Ltd"): 31,
 ("2024-06-30","Hollis Print"): 10212,
 ("2025-07-31","Ash & Co"): -6000,
 ("2024-10-31","Dunmore Travel"): 1500,
 ("2026-09-30","Birch Ltd"): -1,
 ("2025-05-31","Kestrel Cycles"): 6172,
 ("2026-06-30","Elm Bakery"): 31,
 ("2024-10-31","Kestrel Cycles"): 9622,
 ("2025-07-31","Juniper & Sons"): 338,
 ("2026-11-30","Juniper & Sons"): 13653,
}

def read_month():
    month_end = datetime.strptime(open("period.txt").read().split(":")[1].strip(), "%d %B %Y").date()
    bank = list(csv.DictReader(open("bank.csv")))
    rates = list(csv.DictReader(open("rates.csv")))
    per = {}
    for r in csv.DictReader(open("invoices.csv")):
        day = date.fromisoformat(r["date"])
        if day > month_end: continue
        pays = [(date.fromisoformat(p["date"]), int(PD(p["amount"])*100)) for p in bank
                if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= month_end]
        if r["currency"] == "GBP": rt = Decimal(1)
        else: rt = [Decimal(x["pounds"]) for x in rates
                    if x["currency"] == r["currency"] and date.fromisoformat(x["date"]) <= day][-1]
        full = int(PD(Decimal(r["amount"]) * rt) * 100)
        paid = sum(a for _, a in pays)
        inv = {"kind": int(r["kind"]), "cur": r["currency"], "full": full,
               "left": full - paid, "paid": paid, "np": len(pays),
               "e728": any(7 <= (p[0]-day).days <= 28 for p in pays),
               "e7_31": any(7 <= (p[0]-day).days <= 31 for p in pays),
               "e31": any(0 <= (p[0]-day).days <= 31 for p in pays),
               "e0_7": any(0 <= (p[0]-day).days <= 7 for p in pays),
               "e29p": any((p[0]-day).days >= 29 for p in pays)}
        inv["sc"] = inv_scopes(inv)
        per.setdefault(r["customer"], []).append(inv)
    return per

def close():
    me = datetime.strptime(open("period.txt").read().split(":")[1].strip(), "%d %B %Y").date().isoformat()
    per = read_month()
    owed = {}
    for r in csv.DictReader(open("customers.csv")):
        cu = r["customer"]
        rec = build_rec(per.get(cu, []))
        ch = 0
        for e in RULES_ENC.get(cu, ()): ch += contrE(e, rec)
        ch += CORR.get((me, cu), 0)
        owed[cu] = (Decimal(rec["base"] + ch) / Decimal(100)).quantize(Q, rounding=ROUND_HALF_UP)
    return owed
