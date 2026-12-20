goal diagnosed(i: Incident) "We know what failed first, which deploy last changed it, and which team owns it" {
    gives component: Text, deploy: Text, owner: Text
    accept mentions(i.config, component),
           mentions(first(grep(i.logs, "ERROR")), component),
           mentions(last(grep(i.deploys, component)), deploy),
           mentions(grep(i.config, "{component}.owner"), owner)
    within 12 steps, 5 minutes, 30000 tokens
}

agent diagnose(i: Incident) {
    reach diagnosed {
        waypoint component "Which component failed first? The earliest ERROR line names the root cause."
        waypoint deploy "Which deploy id most recently changed {component}?" after component
        waypoint owner "Which team owns {component}?" after component
    }
}
