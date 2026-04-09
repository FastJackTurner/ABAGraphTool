use graph::make_graph;
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    make_graph(
        &args[0] as &str,
        &args[1] as &str,
        &args[2] as &str,
        &args[3] as &str,
    )
}
