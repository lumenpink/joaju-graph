use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeShape {
    Rectangle, // [Texto]
    Diamond,   // {Decisão}
    Database,  // [(Banco de Dados)]
    Circle,    // ((Início/Fim))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub shape: NodeShape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowStyle {
    Directed,      // -> ou -->
    Dotted,        // -.->
    Bidirectional, // <->
}

#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub style: ArrowStyle,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GraphDiagram {
    pub title: Option<String>,
    pub direction: String, // "TD", "LR"
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

/// Parses a node token into its ID, Label, and Shape.
/// Examples:
/// - `A[(Banco PostgreSQL)]`
/// - `B{Decisão}`
/// - `D((Fim))`
/// - `A[Início do Processo]`
/// - `SimpleNode`
pub fn parse_node_token(token: &str) -> (String, String, NodeShape) {
    let t = token.trim();

    // Database: id[(label)]
    if let Some(open) = t.find("[(") {
        if let Some(close) = t.rfind(")]") {
            let id = t[..open].trim().to_string();
            let label = t[open + 2..close].trim().to_string();
            return (id, label, NodeShape::Database);
        }
    }

    // Circle: id((label))
    if let Some(open) = t.find("((") {
        if let Some(close) = t.rfind("))") {
            let id = t[..open].trim().to_string();
            let label = t[open + 2..close].trim().to_string();
            return (id, label, NodeShape::Circle);
        }
    }

    // Diamond: id{label}
    if let Some(open) = t.find('{') {
        if let Some(close) = t.rfind('}') {
            let id = t[..open].trim().to_string();
            let label = t[open + 1..close].trim().to_string();
            return (id, label, NodeShape::Diamond);
        }
    }

    // Rectangle: id[label]
    if let Some(open) = t.find('[') {
        if let Some(close) = t.rfind(']') {
            let id = t[..open].trim().to_string();
            let label = t[open + 1..close].trim().to_string();
            return (id, label, NodeShape::Rectangle);
        }
    }

    (t.to_string(), t.to_string(), NodeShape::Rectangle)
}

pub fn parse_graph(source: &str) -> Result<GraphDiagram, String> {
    let mut title: Option<String> = None;
    let mut direction = "TD".to_string();
    let mut node_map: HashMap<String, Node> = HashMap::new();
    let mut node_order: Vec<String> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();

    let register_node = |node_map: &mut HashMap<String, Node>,
                         node_order: &mut Vec<String>,
                         id: String,
                         label: String,
                         shape: NodeShape| {
        if let Some(existing) = node_map.get_mut(&id) {
            // Update label/shape if non-trivial
            if existing.label == existing.id && label != id {
                existing.label = label;
                existing.shape = shape;
            }
        } else {
            node_map.insert(
                id.clone(),
                Node {
                    id: id.clone(),
                    label,
                    shape,
                },
            );
            node_order.push(id);
        }
    };

    for line in source.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("%%") || t.starts_with("//") {
            continue;
        }

        // Header / Direction
        let lower = t.to_lowercase();
        if lower.starts_with("flowchart") || lower.starts_with("graph") {
            let parts: Vec<&str> = t.split_whitespace().collect();
            if parts.len() >= 2 {
                direction = parts[1].to_uppercase();
            }
            continue;
        }

        if let Some(t_title) = t.strip_prefix("title ") {
            title = Some(t_title.trim().to_string());
            continue;
        }

        // Arrow patterns with optional label:
        // `-.->`, `<-->`, `-->`, `->`
        let arrow_patterns = [
            ("-.->", ArrowStyle::Dotted),
            ("<-->", ArrowStyle::Bidirectional),
            ("-->", ArrowStyle::Directed),
            ("->", ArrowStyle::Directed),
        ];

        let mut matched_edge = false;
        for (pattern, style) in arrow_patterns {
            if let Some((left, right)) = t.split_once(pattern) {
                let (from_id, from_label, from_shape) = parse_node_token(left);
                register_node(
                    &mut node_map,
                    &mut node_order,
                    from_id.clone(),
                    from_label,
                    from_shape,
                );

                // Right side may contain: `|label| target` or `: "label" target` or `target: "label"`
                let (edge_label, target_str) = if right.trim().starts_with('|') {
                    if let Some(end_bar) = right.trim()[1..].find('|') {
                        let lbl = right.trim()[1..=end_bar].trim().to_string();
                        let tgt = right.trim()[end_bar + 2..].trim();
                        (Some(lbl), tgt)
                    } else {
                        (None, right.trim())
                    }
                } else if let Some((tgt, lbl)) = right.split_once(':') {
                    let cleaned_lbl = lbl
                        .trim()
                        .trim_matches('"')
                        .trim_matches('\'')
                        .trim()
                        .to_string();
                    (Some(cleaned_lbl), tgt.trim())
                } else {
                    (None, right.trim())
                };

                let (to_id, to_label, to_shape) = parse_node_token(target_str);
                register_node(
                    &mut node_map,
                    &mut node_order,
                    to_id.clone(),
                    to_label,
                    to_shape,
                );

                edges.push(Edge {
                    from: from_id,
                    to: to_id,
                    label: edge_label,
                    style,
                });
                matched_edge = true;
                break;
            }
        }

        if matched_edge {
            continue;
        }

        // Single isolated node declaration
        let (id, label, shape) = parse_node_token(t);
        if !id.is_empty() {
            register_node(&mut node_map, &mut node_order, id, label, shape);
        }
    }

    let nodes = node_order
        .into_iter()
        .filter_map(|id| node_map.remove(&id))
        .collect();

    Ok(GraphDiagram {
        title,
        direction,
        nodes,
        edges,
    })
}
