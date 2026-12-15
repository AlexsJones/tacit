context Incident {
    service: Text = "storefront"
    logs: Text = file("logs.txt")
    deploys: Text = file("deploys.txt")
    config: Text = file("config.txt")
    runbook: Text = file("runbook.txt")
    metrics: Text = file("metrics.txt")
}
agent diagnose(i: Incident) {
    let component_source = first(grep(i.logs, "ERROR"))
    let component: Text = settle {
        for word in words(first(grep(i.logs, "ERROR"))) {
            if contains(i.config, word) {
                if mentions(grep(i.config, "team"), word) {
                    yield word
                }
            }
        }
    } else ask "Which component is the root cause of the outage?\nThe answer is in this text, found by first(grep(i.logs, \"ERROR\")):\n{component_source}\nAnswer with one word from that text, copied exactly."
    commit component requires contains(i.config, component), mentions(first(grep(i.logs, "ERROR")), component), mentions(grep(i.config, "team"), component) else revise 2
    let deploy_source = last(grep(i.deploys, component))
    let deploy: Text = settle {
        for word in words(last(grep(i.deploys, component))) {
            if like(word, "d-#") {
                yield word
            }
        }
    } else ask "Which deploy caused it?\nThe answer is in this text, found by last(grep(i.deploys, component)):\n{deploy_source}\nAnswer with one word from that text, copied exactly, that looks like d-1234."
    commit deploy requires mentions(last(grep(i.deploys, component)), deploy), like(deploy, "d-#") else revise 2
    let owner_source = grep(i.config, "{component}.owner")
    let owner: Text = settle {
        for word in words(grep(i.config, "{component}.owner")) {
            if contains(i.config, word) {
                if like(word, "team-*") {
                    yield word
                }
            }
        }
    } else ask "Who owns {component}?\nThe answer is in this text, found by grep(i.config, \"component.owner\"):\n{owner_source}\nAnswer with one word from that text, copied exactly, that looks like team-name."
    commit owner requires contains(i.config, owner), mentions(grep(i.config, "{component}.owner"), owner), like(owner, "team-*") else revise 2
}
