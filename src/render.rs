use crate::parser::parse_graph;

pub fn render_graph_typst(source: &str) -> Result<String, String> {
    let _graph = parse_graph(source)?;
    Ok("#box[]".to_string())
}

pub fn render_graph_svg(source: &str) -> Result<String, String> {
    let _graph = parse_graph(source)?;
    Ok("<svg></svg>".to_string())
}
