use crate::parser::{ArrowStyle, GraphDiagram, NodeShape};
use std::collections::HashMap;
use std::fmt::Write;

pub fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

pub fn render_graph_svg(source: &str) -> Result<String, String> {
    let diagram = crate::parser::parse_graph(source)?;
    render_diagram_svg(&diagram)
}

pub fn render_graph_typst(source: &str) -> Result<String, String> {
    let svg = render_graph_svg(source)?;
    let mut escaped_svg = String::with_capacity(svg.len() + 32);
    for c in svg.chars() {
        match c {
            '\\' => escaped_svg.push_str("\\\\"),
            '"' => escaped_svg.push_str("\\\""),
            _ => escaped_svg.push(c),
        }
    }

    Ok(format!(
        "#align(center)[#box(width: 95%)[#image.decode(\"{}\", width: 100%, fit: \"contain\")]]\n",
        escaped_svg
    ))
}

fn render_diagram_svg(diagram: &GraphDiagram) -> Result<String, String> {
    if diagram.nodes.is_empty() {
        return Ok(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 60"><text x="50" y="30" text-anchor="middle" fill="#94a3b8">Grafo Vazio</text></svg>"##.to_string());
    }

    let is_lr = diagram.direction.eq_ignore_ascii_case("LR");
    let node_w = 120.0;
    let node_h = 40.0;
    let rank_gap = 60.0;
    let node_gap = 40.0;
    let margin = 40.0;

    // Topological layer / rank assignment
    let mut in_degrees: HashMap<String, usize> = HashMap::new();
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();

    for n in &diagram.nodes {
        in_degrees.insert(n.id.clone(), 0);
        adj.insert(n.id.clone(), Vec::new());
    }

    for e in &diagram.edges {
        *in_degrees.entry(e.to.clone()).or_insert(0) += 1;
        adj.entry(e.from.clone()).or_default().push(e.to.clone());
    }

    let mut ranks: HashMap<String, usize> = HashMap::new();
    let mut queue: std::collections::VecDeque<String> = std::collections::VecDeque::new();

    for (id, &deg) in &in_degrees {
        if deg == 0 {
            ranks.insert(id.clone(), 0);
            queue.push_back(id.clone());
        }
    }

    while let Some(curr) = queue.pop_front() {
        let curr_rank = ranks.get(&curr).copied().unwrap_or(0);
        if let Some(neighbors) = adj.get(&curr) {
            for next in neighbors {
                let next_rank = ranks.entry(next.clone()).or_insert(0);
                if *next_rank < curr_rank + 1 {
                    *next_rank = curr_rank + 1;
                    queue.push_back(next.clone());
                }
            }
        }
    }

    // Default any disconnected/cycle nodes
    for n in &diagram.nodes {
        ranks.entry(n.id.clone()).or_insert(0);
    }

    // Group nodes by layer
    let mut layers: HashMap<usize, Vec<String>> = HashMap::new();
    let mut max_rank = 0;
    for n in &diagram.nodes {
        let r = ranks.get(&n.id).copied().unwrap_or(0);
        if r > max_rank {
            max_rank = r;
        }
        layers.entry(r).or_default().push(n.id.clone());
    }

    // Calculate node coordinates (center X and Y)
    let mut pos_map: HashMap<String, (f64, f64)> = HashMap::new();
    let max_width;
    let max_height;

    if is_lr {
        // Horizontal: rank determines X, order in layer determines Y
        let total_ranks = max_rank + 1;
        let mut max_nodes_in_col = 1;
        for nodes in layers.values() {
            if nodes.len() > max_nodes_in_col {
                max_nodes_in_col = nodes.len();
            }
        }

        max_width =
            margin * 2.0 + (total_ranks as f64) * node_w + ((total_ranks - 1) as f64) * rank_gap;
        max_height = margin * 2.0
            + (max_nodes_in_col as f64) * node_h
            + ((max_nodes_in_col - 1) as f64) * node_gap;

        for r in 0..=max_rank {
            if let Some(nodes) = layers.get(&r) {
                let col_x = margin + (r as f64) * (node_w + rank_gap) + node_w / 2.0;
                let layer_total_h =
                    (nodes.len() as f64) * node_h + ((nodes.len() - 1) as f64) * node_gap;
                let start_y = (max_height - layer_total_h) / 2.0 + node_h / 2.0;

                for (i, id) in nodes.iter().enumerate() {
                    let y = start_y + (i as f64) * (node_h + node_gap);
                    pos_map.insert(id.clone(), (col_x, y));
                }
            }
        }
    } else {
        // Vertical (TD): rank determines Y, order in layer determines X
        let total_ranks = max_rank + 1;
        let mut max_nodes_in_row = 1;
        for nodes in layers.values() {
            if nodes.len() > max_nodes_in_row {
                max_nodes_in_row = nodes.len();
            }
        }

        max_width = margin * 2.0
            + (max_nodes_in_row as f64) * node_w
            + ((max_nodes_in_row - 1) as f64) * node_gap;
        max_height =
            margin * 2.0 + (total_ranks as f64) * node_h + ((total_ranks - 1) as f64) * rank_gap;

        for r in 0..=max_rank {
            if let Some(nodes) = layers.get(&r) {
                let row_y = margin + (r as f64) * (node_h + rank_gap) + node_h / 2.0;
                let layer_total_w =
                    (nodes.len() as f64) * node_w + ((nodes.len() - 1) as f64) * node_gap;
                let start_x = (max_width - layer_total_w) / 2.0 + node_w / 2.0;

                for (i, id) in nodes.iter().enumerate() {
                    let x = start_x + (i as f64) * (node_w + node_gap);
                    pos_map.insert(id.clone(), (x, row_y));
                }
            }
        }
    }

    let mut svg = String::new();
    writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}" width="100%" style="font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif; background-color: #ffffff;">"##,
        max_width, max_height
    ).unwrap();

    // Defs: markers
    writeln!(
        svg,
        r##"  <defs>
    <marker id="arrow-head" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M 0 1 L 10 5 L 0 9 z" fill="#334155" />
    </marker>
  </defs>"##
    ).unwrap();

    // Edges
    for e in &diagram.edges {
        if let (Some(&(x1, y1)), Some(&(x2, y2))) = (pos_map.get(&e.from), pos_map.get(&e.to)) {
            let dash = match e.style {
                ArrowStyle::Dotted => r##"stroke-dasharray="4 3""##,
                _ => "",
            };

            writeln!(
                svg,
                r##"  <line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#334155" stroke-width="1.5" marker-end="url(#arrow-head)" {} />"##,
                x1, y1, x2, y2, dash
            ).unwrap();

            // Edge label
            if let Some(ref lbl) = e.label {
                let mid_x = (x1 + x2) / 2.0;
                let mid_y = (y1 + y2) / 2.0;
                let lbl_escaped = escape_xml(lbl);
                let text_w = (lbl.len() as f64) * 7.0 + 12.0;

                writeln!(
                    svg,
                    r##"  <rect x="{}" y="{}" width="{}" height="18" rx="3" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.8" />"##,
                    mid_x - text_w / 2.0, mid_y - 9.0, text_w
                ).unwrap();
                writeln!(
                    svg,
                    r##"  <text x="{}" y="{}" font-size="10.5" fill="#334155" text-anchor="middle" dominant-baseline="middle">{}</text>"##,
                    mid_x, mid_y, lbl_escaped
                ).unwrap();
            }
        }
    }

    // Nodes
    for n in &diagram.nodes {
        if let Some(&(cx, cy)) = pos_map.get(&n.id) {
            let left = cx - node_w / 2.0;
            let top = cy - node_h / 2.0;
            let label_esc = escape_xml(&n.label);

            match n.shape {
                NodeShape::Rectangle => {
                    writeln!(
                        svg,
                        r##"  <rect x="{}" y="{}" width="{}" height="{}" rx="4" fill="#f8fafc" stroke="#475569" stroke-width="1.5" />"##,
                        left, top, node_w, node_h
                    ).unwrap();
                }
                NodeShape::Diamond => {
                    let d_half_w = node_w / 2.0 + 5.0;
                    let d_half_h = node_h / 2.0 + 5.0;
                    writeln!(
                        svg,
                        r##"  <polygon points="{},{} {},{} {},{} {},{}" fill="#fef3c7" stroke="#d97706" stroke-width="1.5" />"##,
                        cx, cy - d_half_h,
                        cx + d_half_w, cy,
                        cx, cy + d_half_h,
                        cx - d_half_w, cy
                    ).unwrap();
                }
                NodeShape::Database => {
                    writeln!(
                        svg,
                        r##"  <rect x="{}" y="{}" width="{}" height="{}" rx="6" fill="#e0f2fe" stroke="#0284c7" stroke-width="1.5" />"##,
                        left, top, node_w, node_h
                    ).unwrap();
                    writeln!(
                        svg,
                        r##"  <ellipse cx="{}" cy="{}" rx="{}" ry="5" fill="#bae6fd" stroke="#0284c7" stroke-width="1.2" />"##,
                        cx, top + 6.0, node_w / 2.0 - 2.0
                    ).unwrap();
                }
                NodeShape::Circle => {
                    let r = node_h / 2.0 + 2.0;
                    writeln!(
                        svg,
                        r##"  <circle cx="{}" cy="{}" r="{}" fill="#f1f5f9" stroke="#64748b" stroke-width="1.5" />"##,
                        cx, cy, r
                    ).unwrap();
                }
            }

            writeln!(
                svg,
                r##"  <text x="{}" y="{}" font-size="11.5" font-weight="600" fill="#0f172a" text-anchor="middle" dominant-baseline="middle">{}</text>"##,
                cx, cy, label_esc
            ).unwrap();
        }
    }

    writeln!(svg, "</svg>").unwrap();
    Ok(svg)
}
