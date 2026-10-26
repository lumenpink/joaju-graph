//! # Joaju Graph
//!
//! Connected graphs, flowcharts, UML and cloud architecture diagrams for Typst and SVG output.

pub mod parser;
pub mod render;

pub use parser::parse_graph;
pub use render::{render_graph_svg, render_graph_typst};
