context Incident {
    service: Text = "storefront"
    logs: Text = file("logs.txt")
    deploys: Text = file("deploys.txt")
    config: Text = file("config.txt")
    runbook: Text = file("runbook.txt")
    metrics: Text = file("metrics.txt")
}
agent diagnose(i: Incident) {
    let component: Text = ask "Which component is the root cause of the outage?"
    commit component requires contains(i.config, component) else revise 2
    let deploy: Text = ask "Which deploy caused it?"
    commit deploy requires contains(i.deploys, deploy) else revise 2
    let owner: Text = ask "Who owns {component}?"
    commit owner requires contains(i.config, owner) else revise 2
}
