use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EntityNodeKind {
    Quest,
    Instance,
    Npc,
    Item,
    Skill,
    Map,
    Zone,
    TeleportLoc,
    GoodsList,
    Spawn,
    QuestHandler,
    InstanceHandler,
    DllClass,
}

impl EntityNodeKind {
    pub fn domain_name(&self) -> &'static str {
        match self {
            Self::Quest => "quests",
            Self::Instance => "instance_data",
            Self::Npc => "npcs",
            Self::Item => "items",
            Self::Skill => "skills",
            Self::Map => "maps",
            Self::Zone => "regions",
            Self::TeleportLoc => "teleports",
            Self::GoodsList => "shops",
            Self::Spawn => "spawns",
            Self::QuestHandler => "quest_steps",
            Self::InstanceHandler => "instance_behaviors",
            Self::DllClass => "reverse_engineering",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeKey {
    pub kind: EntityNodeKind,
    pub id: String,
}

impl NodeKey {
    pub fn numeric(kind: EntityNodeKind, id: u64) -> Self {
        Self {
            kind,
            id: id.to_string(),
        }
    }

    pub fn named(kind: EntityNodeKind, name: impl Into<String>) -> Self {
        Self {
            kind,
            id: name.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DependencyEdgeKind {
    StartsAtNpc,
    EndsAtNpc,
    IntermediateNpc,
    RequiresItem,
    ConsumesItem,
    RewardsItem,
    DropsFromNpc,
    KillsNpc,
    RequiresQuest,
    UnlocksQuest,
    InMap,
    InZone,
    HandledByJava,
    HandledByXml,
    BackedByDllEvidence,
    TeleportsToMap,
    ShopSellsItem,
    PortalToMap,
    SpawnsNpc,
    InstanceBoss,
    InstancePortal,
    HandlerUsesNpc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyEdge {
    pub from: NodeKey,
    pub to: NodeKey,
    pub kind: DependencyEdgeKind,
    pub source_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrokenReference {
    pub from: NodeKey,
    pub missing_target: NodeKey,
    pub edge_kind: DependencyEdgeKind,
    pub source_file: String,
    pub severity: String, // "CRITICAL" | "HIGH" | "MEDIUM"
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateIdFinding {
    pub domain: String,
    pub entity_id: String,
    pub occurrences: usize,
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactAnalysis {
    pub target_nodes: Vec<NodeKey>,
    pub direct_dependents: Vec<NodeKey>,
    pub transitive_dependents: Vec<NodeKey>,
    pub affected_domains: Vec<String>,
    pub summary: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DependencyGraphReport {
    pub total_nodes: usize,
    pub total_edges: usize,
    pub nodes_by_kind: BTreeMap<String, usize>,
    pub broken_references: Vec<BrokenReference>,
    pub duplicate_ids: Vec<DuplicateIdFinding>,
    pub handler_xml_mismatches: Vec<String>,
}

/// Centralized cross-domain Dependency Graph (Section 7):
/// Maps Quests, Instances, NPCs, Items, Skills, Maps, Zones, Teleports, Shops, Spawns,
/// Java/XML Handlers, and DLL Reverse Engineering Evidence.
#[derive(Debug, Clone, Default)]
pub struct DependencyGraph {
    defined_nodes: HashSet<NodeKey>,
    node_labels: HashMap<NodeKey, String>,
    edges: Vec<DependencyEdge>,
    outgoing: HashMap<NodeKey, Vec<usize>>,
    incoming: HashMap<NodeKey, Vec<usize>>,
    duplicate_tracker: HashMap<(String, String), Vec<String>>,
    handler_xml_mismatches: Vec<String>,
}

impl DependencyGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an existing canonical entity in the graph (tracking duplicates when seen multiple times).
    pub fn register_node(
        &mut self,
        key: NodeKey,
        label: impl Into<String>,
        source_file: impl Into<String>,
    ) {
        let domain = key.kind.domain_name().to_string();
        let src = source_file.into();
        self.duplicate_tracker
            .entry((domain, key.id.clone()))
            .or_default()
            .push(src);
        self.defined_nodes.insert(key.clone());
        self.node_labels.entry(key).or_insert_with(|| label.into());
    }

    pub fn add_edge(
        &mut self,
        from: NodeKey,
        to: NodeKey,
        kind: DependencyEdgeKind,
        source_file: impl Into<String>,
    ) {
        let idx = self.edges.len();
        self.edges.push(DependencyEdge {
            from: from.clone(),
            to: to.clone(),
            kind,
            source_file: source_file.into(),
        });
        self.outgoing.entry(from).or_default().push(idx);
        self.incoming.entry(to).or_default().push(idx);
    }

    pub fn record_handler_mismatch(&mut self, msg: impl Into<String>) {
        self.handler_xml_mismatches.push(msg.into());
    }

    pub fn has_node(&self, key: &NodeKey) -> bool {
        self.defined_nodes.contains(key)
    }

    pub fn edges_from(&self, key: &NodeKey) -> Vec<&DependencyEdge> {
        self.outgoing
            .get(key)
            .map(|idxs| idxs.iter().map(|&i| &self.edges[i]).collect())
            .unwrap_or_default()
    }

    pub fn edges_to(&self, key: &NodeKey) -> Vec<&DependencyEdge> {
        self.incoming
            .get(key)
            .map(|idxs| idxs.iter().map(|&i| &self.edges[i]).collect())
            .unwrap_or_default()
    }

    /// Detects every broken cross-domain reference where an edge points to a missing node.
    pub fn detect_broken_references(&self, limit: usize) -> Vec<BrokenReference> {
        let mut out = Vec::new();
        for edge in &self.edges {
            // Skip DLL evidence & optional zone/handler targets that aren't required to be pre-defined
            if matches!(edge.kind, DependencyEdgeKind::BackedByDllEvidence) {
                continue;
            }
            if !self.defined_nodes.contains(&edge.to) {
                let (sev, desc) = match edge.kind {
                    DependencyEdgeKind::StartsAtNpc
                    | DependencyEdgeKind::EndsAtNpc
                    | DependencyEdgeKind::IntermediateNpc
                    | DependencyEdgeKind::DropsFromNpc
                    | DependencyEdgeKind::KillsNpc
                    | DependencyEdgeKind::HandlerUsesNpc => (
                        "HIGH",
                        format!(
                            "{:?} {} referencia NPC {} inexistente ({:?})",
                            edge.from.kind, edge.from.id, edge.to.id, edge.kind
                        ),
                    ),
                    DependencyEdgeKind::RequiresItem
                    | DependencyEdgeKind::ConsumesItem
                    | DependencyEdgeKind::RewardsItem
                    | DependencyEdgeKind::ShopSellsItem => (
                        "HIGH",
                        format!(
                            "{:?} {} referencia Item {} inexistente ({:?})",
                            edge.from.kind, edge.from.id, edge.to.id, edge.kind
                        ),
                    ),
                    DependencyEdgeKind::TeleportsToMap
                    | DependencyEdgeKind::PortalToMap
                    | DependencyEdgeKind::InMap => (
                        "CRITICAL",
                        format!(
                            "{:?} {} aponta para Mapa {} inexistente ({:?})",
                            edge.from.kind, edge.from.id, edge.to.id, edge.kind
                        ),
                    ),
                    DependencyEdgeKind::RequiresQuest | DependencyEdgeKind::UnlocksQuest => (
                        "MEDIUM",
                        format!(
                            "Quest {} referencia pré-requisito/cadeia Quest {} inexistente",
                            edge.from.id, edge.to.id
                        ),
                    ),
                    DependencyEdgeKind::SpawnsNpc | DependencyEdgeKind::InstanceBoss => (
                        "HIGH",
                        format!(
                            "Spawn/Instance {} referencia NPC {} inexistente",
                            edge.from.id, edge.to.id
                        ),
                    ),
                    _ => (
                        "MEDIUM",
                        format!(
                            "{:?} {} referencia {:?} {} inexistente",
                            edge.from.kind, edge.from.id, edge.to.kind, edge.to.id
                        ),
                    ),
                };
                out.push(BrokenReference {
                    from: edge.from.clone(),
                    missing_target: edge.to.clone(),
                    edge_kind: edge.kind,
                    source_file: edge.source_file.clone(),
                    severity: sev.into(),
                    description: desc,
                });
                if out.len() >= limit {
                    break;
                }
            }
        }
        out
    }

    pub fn detect_duplicate_ids(&self, limit: usize) -> Vec<DuplicateIdFinding> {
        let mut out = Vec::new();
        for ((domain, entity_id), sources) in &self.duplicate_tracker {
            if sources.len() > 1 {
                out.push(DuplicateIdFinding {
                    domain: domain.clone(),
                    entity_id: entity_id.clone(),
                    occurrences: sources.len(),
                    sources: sources.iter().take(5).cloned().collect(),
                });
                if out.len() >= limit {
                    break;
                }
            }
        }
        out.sort_by(|a, b| a.domain.cmp(&b.domain).then_with(|| a.entity_id.cmp(&b.entity_id)));
        out
    }

    /// Cycle-safe BFS reverse-dependency impact analysis before destructive removal or modification.
    pub fn analyze_impact(&self, targets: &[NodeKey], max_depth: usize) -> ImpactAnalysis {
        let target_set: HashSet<NodeKey> = targets.iter().cloned().collect();
        let mut direct_set: BTreeSet<NodeKey> = BTreeSet::new();
        let mut transitive_set: BTreeSet<NodeKey> = BTreeSet::new();
        let mut visited: HashSet<NodeKey> = target_set.clone();
        let mut queue: VecDeque<(NodeKey, usize)> = VecDeque::new();

        for t in targets {
            queue.push_back((t.clone(), 0));
        }

        while let Some((cur, depth)) = queue.pop_front() {
            if depth >= max_depth {
                continue;
            }
            if let Some(in_idxs) = self.incoming.get(&cur) {
                for &idx in in_idxs {
                    let dependent = &self.edges[idx].from;
                    if target_set.contains(dependent) {
                        continue;
                    }
                    if depth == 0 {
                        direct_set.insert(dependent.clone());
                    }
                    if visited.insert(dependent.clone()) {
                        transitive_set.insert(dependent.clone());
                        queue.push_back((dependent.clone(), depth + 1));
                    }
                }
            }
        }

        let mut domains: BTreeSet<String> = BTreeSet::new();
        for n in targets.iter().chain(transitive_set.iter()) {
            domains.insert(n.kind.domain_name().to_string());
        }

        let summary = format!(
            "{} alvo(s) -> {} dependente(s) direto(s), {} transitivo(s) em {} domínio(s): [{}]",
            targets.len(),
            direct_set.len(),
            transitive_set.len(),
            domains.len(),
            domains.iter().cloned().collect::<Vec<_>>().join(", ")
        );

        ImpactAnalysis {
            target_nodes: targets.to_vec(),
            direct_dependents: direct_set.into_iter().collect(),
            transitive_dependents: transitive_set.into_iter().collect(),
            affected_domains: domains.into_iter().collect(),
            summary,
        }
    }

    /// Computes which domains must be re-validated after mutating a given entity node.
    pub fn affected_domains_for_change(&self, node: &NodeKey) -> Vec<String> {
        self.analyze_impact(&[node.clone()], 3).affected_domains
    }

    pub fn build_report(&self) -> DependencyGraphReport {
        let mut nodes_by_kind: BTreeMap<String, usize> = BTreeMap::new();
        for n in &self.defined_nodes {
            *nodes_by_kind
                .entry(format!("{:?}", n.kind))
                .or_insert(0) += 1;
        }
        DependencyGraphReport {
            total_nodes: self.defined_nodes.len(),
            total_edges: self.edges.len(),
            nodes_by_kind,
            broken_references: self.detect_broken_references(250),
            duplicate_ids: self.detect_duplicate_ids(250),
            handler_xml_mismatches: self.handler_xml_mismatches.iter().take(200).cloned().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_broken_refs_duplicates_and_cycle_safe_impact() {
        let mut g = DependencyGraph::new();
        let q1 = NodeKey::numeric(EntityNodeKind::Quest, 1001);
        let q2 = NodeKey::numeric(EntityNodeKind::Quest, 1002);
        let npc_ok = NodeKey::numeric(EntityNodeKind::Npc, 203001);
        let npc_missing = NodeKey::numeric(EntityNodeKind::Npc, 999999);
        let item_missing = NodeKey::numeric(EntityNodeKind::Item, 199999999);

        g.register_node(q1.clone(), "Quest 1001", "quest_data.xml");
        g.register_node(q1.clone(), "Quest 1001 dup", "quest_data_dup.xml");
        g.register_node(q2.clone(), "Quest 1002", "quest_data.xml");
        g.register_node(npc_ok.clone(), "Polinia", "npc_templates.xml");

        g.add_edge(q1.clone(), npc_ok.clone(), DependencyEdgeKind::StartsAtNpc, "q1001.java");
        g.add_edge(q1.clone(), npc_missing, DependencyEdgeKind::EndsAtNpc, "q1001.java");
        g.add_edge(q1.clone(), item_missing, DependencyEdgeKind::RewardsItem, "quest_data.xml");
        // Mutual cycle q2 -> q1 -> q2 to test cycle safety
        g.add_edge(q2.clone(), q1.clone(), DependencyEdgeKind::RequiresQuest, "quest_data.xml");
        g.add_edge(q1.clone(), q2.clone(), DependencyEdgeKind::UnlocksQuest, "quest_data.xml");

        let broken = g.detect_broken_references(50);
        assert_eq!(broken.len(), 2);
        let dups = g.detect_duplicate_ids(50);
        assert_eq!(dups.len(), 1);
        assert_eq!(dups[0].entity_id, "1001");

        let impact = g.analyze_impact(&[q1.clone()], 4);
        assert_eq!(impact.direct_dependents, vec![q2.clone()]);
        assert!(impact.affected_domains.contains(&"quests".to_string()));
    }
}
