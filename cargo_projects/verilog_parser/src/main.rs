use std::fs;

#[derive(Debug)]
struct Module {
    name: String,
    ports: Vec<String>,
    wires: Vec<String>,
    instances: Vec<Instance>,
}

#[derive(Debug)]
struct Instance {
    cell_type: String,
    name: String,
    connections: Vec<String>,
}

fn main() {
    let content = fs::read_to_string("netlist.v")
        .expect("Failed to read netlist");

    let module = parse_verilog(&content);

    println!("{:#?}", module);
}

/* ---------------- PARSER ---------------- */

fn parse_verilog(text: &str) -> Module {
    let mut module = Module {
        name: String::new(),
        ports: vec![],
        wires: vec![],
        instances: vec![],
    };

    for line in text.lines() {
        let line = line.trim();

        if line.starts_with("module") {
            parse_module_header(line, &mut module);
        } else if line.starts_with("wire") {
            parse_wires(line, &mut module);
        } else if is_gate_instance(line) {
            module.instances.push(parse_instance(line));
        }
    }

    module
}

/* ---------------- HELPERS ---------------- */

fn parse_module_header(line: &str, module: &mut Module) {
    // module simple_and (a, b, y);
    let parts: Vec<&str> = line.split_whitespace().collect();
    module.name = parts[1].to_string();

    if let Some(start) = line.find('(') {
        if let Some(end) = line.find(')') {
            let ports = &line[start + 1..end];
            module.ports = ports
                .split(',')
                .map(|p| p.trim().to_string())
                .collect();
        }
    }
}

fn parse_wires(line: &str, module: &mut Module) {
    // wire n1, n2;
    let wire_list = line
        .replace("wire", "")
        .replace(";", "");

    module.wires.extend(
        wire_list
            .split(',')
            .map(|w| w.trim().to_string())
    );
}

fn is_gate_instance(line: &str) -> bool {
    let gates = ["and", "or", "nand", "nor", "xor", "xnor", "not", "buf"];
    gates.iter().any(|g| line.starts_with(g))
}

fn parse_instance(line: &str) -> Instance {
    // and U1 (n1, a, b);
    let line = line.replace(";", "");
    let parts: Vec<&str> = line.split_whitespace().collect();

    let cell_type = parts[0].to_string();
    let name = parts[1].to_string();

    let conn_start = line.find('(').unwrap();
    let conn_end = line.find(')').unwrap();

    let connections = line[conn_start + 1..conn_end]
        .split(',')
        .map(|c| c.trim().to_string())
        .collect();

    Instance {
        cell_type,
        name,
        connections,
    }
}
