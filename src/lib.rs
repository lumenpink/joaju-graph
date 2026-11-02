//! # Joaju Graph
//!
//! Connected graphs, flowcharts, UML and cloud architecture diagrams for Typst and SVG output.

/// Canonical SemVer version of the crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod parser;
pub mod render;

pub use parser::parse_graph;
pub use render::{render_graph_svg, render_graph_typst};
