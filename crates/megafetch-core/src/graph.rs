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

    /// Chemin linéarisé jusqu'au processus courant : suit les arêtes vers le haut
    /// (runs_on, shares_kernel, intercepts_syscalls, presents_via, depends_on)
    /// depuis le terminal/shell vers la frontière, en ordre déterministe.
    pub fn linearized_path(&self) -> Vec<&Node> {
        let start = self
            .nodes
            .iter()
            .find(|n| n.id == "terminal")
            .or_else(|| self.nodes.iter().find(|n| n.id == "shell"))
            .or_else(|| self.nodes.iter().find(|n| n.kind == NodeKind::Environment))
            .or_else(|| self.nodes.iter().find(|n| n.id == "kernel"));
        let mut out: Vec<&Node> = Vec::new();
        let mut cur: Option<&str> = start.map(|n| n.id.as_str());
        let mut seen: Vec<String> = Vec::new();
        while let Some(id) = cur {
            if seen.iter().any(|s| s == id) {
                break;
            }
            seen.push(id.to_string());
            if let Some(node) = self.nodes.iter().find(|n| n.id == id) {
                out.push(node);
                let next = self
                    .edges
                    .iter()
                    .find(|e| {
                        e.from == id
                            && matches!(
                                e.kind,
                                EdgeKind::RunsOn
                                    | EdgeKind::PresentsVia
                                    | EdgeKind::DependsOn
                                    | EdgeKind::SharesKernel
                                    | EdgeKind::InterceptsSyscalls
                            )
                    })
                    .map(|e| e.to.as_str());
                cur = next;
            } else {
                break;
            }
        }
        out
    }
}

impl Default for Graph {
    fn default() -> Self {
        Self::new()
    }
}
