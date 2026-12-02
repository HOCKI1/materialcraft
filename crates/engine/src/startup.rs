use crate::{Session, core};

/// A fresh, unsaved package with one empty graph, used by headless fixtures and tests
pub fn new_session() -> Session {
    let mut pkg = core::Package::new("Untitled package");
    pkg.graphs.push(core::Graph::new("New_graph"));
    Session::new(pkg)
}

/// A fresh, unsaved package with one Material outputs graph, used at desktop and browser startup
pub fn startup_session() -> Session {
    let mut pkg = core::Package::new("Untitled package");
    let graph = crate::samples::template("pbr", "New_graph", 10).unwrap_or_else(|_| core::Graph::new("New_graph"));
    pkg.graphs.push(graph);
    Session::new(pkg)
}

pub fn sample_session() -> Session {
    match crate::atomic_sample() {
        Ok(package) => Session::new(package),
        Err(error) => {
            let mut session = new_session();
            session.log.push(format!("Could not create the atomic sample: {error}"));
            session
        }
    }
}
