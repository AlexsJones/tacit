context Incident {
    logs: Text = file("logs.txt")
    deploys: Text = file("deploys.txt")
    config: Text = file("config.txt")
}
agent diagnose(i: Incident) {
    let errors = grep(i.logs, "ERROR")
    let component: Text = ask "Error lines from the logs:\n{errors}\n\nWhich component failed first? The earliest ERROR line in the logs names the root cause; later errors are knock-on failures. Answer with the component name only."
    commit component requires contains(i.config, component), contains(errors, component) else revise 2
    let history = grep(i.deploys, component)
    let deploy: Text = ask "Deploys of {component}:\n{history}\n\nWhich deploy id most recently changed {component}? Answer with the id only, like d-1234."
    commit deploy requires contains(history, deploy) else revise 2
    let settings = grep(i.config, component)
    let owner: Text = ask "Config of {component}:\n{settings}\n\nAccording to the config, which team owns {component}? Answer with the team name only."
    commit owner requires contains(settings, owner) else revise 2
}
