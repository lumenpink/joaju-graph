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
    Directed,     // -> ou -->
    Dotted,       // -.->
    Bidirectional,// <->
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

pub fn parse_graph(_source: &str) -> Result<GraphDiagram, String> {
    Ok(GraphDiagram {
        title: None,
        direction: "TD".to_string(),
        nodes: Vec::new(),
        edges: Vec::new(),
    })
}
