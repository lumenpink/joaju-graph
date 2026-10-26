use joaju_graph::parser::{parse_graph, ArrowStyle, NodeShape};

#[test]
fn test_parse_flowchart_shapes_and_edges() {
    let source = r#"
    flowchart TD
    A[Início do Processo] --> B{Decisão}
    B -->|Sim| C[(Banco PostgreSQL)]
    B -->|Não| D((Fim))
    "#;

    let diag = parse_graph(source).expect("Should parse flowchart");
    assert_eq!(diag.direction, "TD");
    assert_eq!(diag.nodes.len(), 4);

    let node_a = diag.nodes.iter().find(|n| n.id == "A").unwrap();
    assert_eq!(node_a.label, "Início do Processo");
    assert_eq!(node_a.shape, NodeShape::Rectangle);

    let node_b = diag.nodes.iter().find(|n| n.id == "B").unwrap();
    assert_eq!(node_b.label, "Decisão");
    assert_eq!(node_b.shape, NodeShape::Diamond);

    let node_c = diag.nodes.iter().find(|n| n.id == "C").unwrap();
    assert_eq!(node_c.label, "Banco PostgreSQL");
    assert_eq!(node_c.shape, NodeShape::Database);

    let node_d = diag.nodes.iter().find(|n| n.id == "D").unwrap();
    assert_eq!(node_d.label, "Fim");
    assert_eq!(node_d.shape, NodeShape::Circle);

    assert_eq!(diag.edges.len(), 3);
    assert_eq!(diag.edges[0].from, "A");
    assert_eq!(diag.edges[0].to, "B");
    assert_eq!(diag.edges[0].label, None);
    assert_eq!(diag.edges[0].style, ArrowStyle::Directed);

    assert_eq!(diag.edges[1].from, "B");
    assert_eq!(diag.edges[1].to, "C");
    assert_eq!(diag.edges[1].label, Some("Sim".to_string()));

    assert_eq!(diag.edges[2].from, "B");
    assert_eq!(diag.edges[2].to, "D");
    assert_eq!(diag.edges[2].label, Some("Não".to_string()));
}

#[test]
fn test_parse_direction_lr_and_d2_arrow() {
    let source = r#"
    graph LR
    API -> DB: "conexão pool"
    API -.-> Cache
    "#;

    let diag = parse_graph(source).expect("Should parse LR graph");
    assert_eq!(diag.direction, "LR");
    assert_eq!(diag.nodes.len(), 3);
    assert_eq!(diag.edges.len(), 2);
    assert_eq!(diag.edges[0].label, Some("conexão pool".to_string()));
    assert_eq!(diag.edges[1].style, ArrowStyle::Dotted);
}
