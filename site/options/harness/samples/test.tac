test "a knock-on failure is not accepted as the cause" for goal diagnosed {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    with i.config = "ledger-db.owner = team-ledger\ncheckout.owner = team-shop"
    given component = "checkout"
    expect refused(component)
}
