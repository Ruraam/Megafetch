// SPDX-License-Identifier: GPL-3.0-only

use crate::model::{Level, Provenance};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum NodeKind {
    Host,
    Kernel,
    Environment,
    Service,
    Shell,
    Terminal,
    VisibilityBoundary,
}

impl NodeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            NodeKind::Host => "hôte",
            NodeKind::Kernel => "noyau",
            NodeKind::Environment => "environnement",
            NodeKind::Service => "service",
            NodeKind::Shell => "shell",
            NodeKind::Terminal => "terminal",
            NodeKind::VisibilityBoundary => "frontière",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum EdgeKind {
    RunsOn,
    SharesKernel,
    InterceptsSyscalls,
    Mounts,
    DependsOn,
    PresentsVia,
}

impl EdgeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            EdgeKind::RunsOn => "runs_on",
            EdgeKind::SharesKernel => "shares_kernel",
            EdgeKind::InterceptsSyscalls => "intercepts_syscalls",
            EdgeKind::Mounts => "mounts",
            EdgeKind::DependsOn => "depends_on",
            EdgeKind::PresentsVia => "presents_via",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    pub label: String,
    pub level: Level,
    pub details: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
    pub level: Level,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

impl Graph {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }

    pub fn push_node(&mut self, node: Node) {
        if !self.nodes.iter().any(|n| n.id == node.id) {
            self.nodes.push(node);
        }
    }

    pub fn push_edge(&mut self, edge: Edge) {
        self.edges.push(edge);
    }

    /// Parcours explicite en largeur (BFS) depuis le terminal (ou le shell),
    /// arêtes triées par (type, cible) : jamais l'ordre d'insertion.
    /// Retourne (profondeur, nœud) dans l'ordre de visite déterministe.
    pub fn linearized_tree(&self) -> Vec<(usize, &Node)> {
        let start = self
            .nodes
            .iter()
            .find(|n| n.id == "terminal")
            .or_else(|| self.nodes.iter().find(|n| n.id == "shell"))
            .or_else(|| self.nodes.iter().find(|n| n.id == "host"));
        let mut out: Vec<(usize, &Node)> = Vec::new();
        let mut visited: Vec<String> = Vec::new();
        let mut queue: std::collections::VecDeque<(&Node, usize)> =
            std::collections::VecDeque::new();
        if let Some(start) = start {
            queue.push_back((start, 0));
        }
        // Parcours principal.
        run_bfs(&mut queue, self, &mut visited, &mut out);
        // Nœuds inatteignables depuis le terminal (ex. contexte SSH/CI dont les arêtes
        // pointent vers le shell) : racines secondaires en ordre déterministe,
        // jamais silencieusement exclus.
        let mut remaining: Vec<&str> = self
            .nodes
            .iter()
            .map(|n| n.id.as_str())
            .filter(|id| !visited.iter().any(|v| v == id))
            .collect();
        remaining.sort_unstable();
        for id in remaining {
            if let Some(n) = self.nodes.iter().find(|n| n.id == id) {
                queue.push_back((n, 0));
                run_bfs(&mut queue, self, &mut visited, &mut out);
            }
        }
        out
    }
}

fn run_bfs<'a>(
    queue: &mut std::collections::VecDeque<(&'a Node, usize)>,
    graph: &'a Graph,
    visited: &mut Vec<String>,
    out: &mut Vec<(usize, &'a Node)>,
) {
    while let Some((node, depth)) = queue.pop_front() {
        if visited.iter().any(|v| v == &node.id) {
            continue;
        }
        visited.push(node.id.clone());
        out.push((depth, node));
        let mut children: Vec<&Edge> = graph.edges.iter().filter(|e| e.from == node.id).collect();
        children.sort_by(|a, b| {
            (edge_rank(&a.kind), a.to.as_str()).cmp(&(edge_rank(&b.kind), b.to.as_str()))
        });
        for e in children {
            if let Some(n) = graph.nodes.iter().find(|n| n.id == e.to) {
                if !visited.iter().any(|v| v == &n.id) {
                    queue.push_back((n, depth + 1));
                }
            }
        }
    }
}

fn edge_rank(k: &EdgeKind) -> u8 {
    match k {
        EdgeKind::RunsOn => 0,
        EdgeKind::InterceptsSyscalls => 1,
        EdgeKind::SharesKernel => 2,
        EdgeKind::Mounts => 3,
        EdgeKind::DependsOn => 4,
        EdgeKind::PresentsVia => 5,
    }
}

impl Default for Graph {
    fn default() -> Self {
        Self::new()
    }
}
