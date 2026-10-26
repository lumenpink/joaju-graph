use joaju_graph::{render_graph_svg, render_graph_typst};

#[test]
fn test_render_svg_flowchart() {
    let source = r#"
    flowchart TD
    A[Início] --> B{Decisão}
    B -->|Sim| C[(Banco)]
    "#;

    let svg = render_graph_svg(source).expect("SVG rendering should succeed");
    assert!(svg.starts_with("<svg"), "Must start with <svg");
    assert!(svg.contains("Início"), "Must contain node A label");
    assert!(svg.contains("Decisão"), "Must contain node B label");
    assert!(svg.contains("Banco"), "Must contain node C label");
    assert!(
        svg.contains("polygon"),
        "Must contain polygon for diamond shape"
    );
    assert!(svg.contains("Sim"), "Must contain edge label");
}

#[test]
fn test_render_typst_output() {
    let source = r#"
    flowchart TD
    A --> B
    "#;

    let typst = render_graph_typst(source).expect("Typst rendering should succeed");
    assert!(typst.contains("#box") || typst.contains("#grid") || typst.contains("#image"));
}
