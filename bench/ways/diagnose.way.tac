context Incident {
    logs: Text = file("logs.txt")
    deploys: Text = file("deploys.txt")
    config: Text = file("config.txt")
    runbook: Text = file("runbook.txt")
    metrics: Text = file("metrics.txt")
}
agent solve(i: Incident) {
    reach owner within 24 {
        waypoint component: Text "Which component had the first ERROR in the logs? That is the root cause." requires mentions(first(grep(i.logs, "ERROR")), component), contains(i.config, "{component}.owner")
        waypoint owner: Text "Which team owns {component}, according to the config?" after component requires mentions(grep(i.config, "{component}.owner"), owner), like(owner, "team-*")
    }
}
