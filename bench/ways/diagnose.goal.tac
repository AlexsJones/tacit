context Incident {
    logs: Text = file("logs.txt")
    deploys: Text = file("deploys.txt")
    config: Text = file("config.txt")
    runbook: Text = file("runbook.txt")
    metrics: Text = file("metrics.txt")
}
agent solve(i: Incident) {
    reach owner within 24 {
        waypoint owner: Text "Find which component had the first ERROR in the logs. That is the root cause. Which team owns it, according to the config?" requires mentions(grep(i.config, "owner"), owner), like(owner, "team-*")
    }
}
