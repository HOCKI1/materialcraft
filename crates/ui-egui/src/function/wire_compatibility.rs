use super::library::FunctionLibraryDrag;
use super::search_wire::SearchWire;
use crate::MaterialCraftApp;
use materialcraft_engine::core::{FunctionGraph, FunctionNode, Graph, ValueType};
use materialcraft_engine::nodes::function::{definition, graph_ports};
use std::collections::BTreeSet;

fn type_dimensions(kind: ValueType) -> u8 {
    match kind {
        ValueType::Boolean | ValueType::Integer | ValueType::Float | ValueType::String => 1,
        ValueType::Integer2 | ValueType::Float2 => 2,
        ValueType::Integer3 | ValueType::Float3 => 3,
        ValueType::Integer4 | ValueType::Float4 => 4,
    }
}

fn is_float(kind: ValueType) -> bool {
    matches!(kind, ValueType::Float | ValueType::Float2 | ValueType::Float3 | ValueType::Float4)
}

fn is_integer(kind: ValueType) -> bool {
    matches!(kind, ValueType::Integer | ValueType::Integer2 | ValueType::Integer3 | ValueType::Integer4)
}

fn is_numeric(kind: ValueType) -> bool {
    is_float(kind) || is_integer(kind)
}

fn resolve_node_output_type(graph: &FunctionGraph, id: u32, visited: &mut BTreeSet<u32>) -> Option<ValueType> {
    if !visited.insert(id) {
        return None;
    }

    let node = graph.node(id)?;
    if node.type_code != 0 {
        return ValueType::from_code(node.type_code);
    }
    if let Some(instance) = &node.instance {
        return instance.outputs.first().and_then(|port| ValueType::from_code(port.type_code));
    }

    let fixed = match node.op.as_str() {
        "const_bool" | "get_bool" | "and" | "or" | "not" | "eq" | "noteq" | "gt" | "gteq" | "lr" | "lreq" | "isdefined" => Some(ValueType::Boolean),
        "const_string" | "get_string" => Some(ValueType::String),
        "const_int1" | "get_integer1" | "toint1" | "iswizzle1" => Some(ValueType::Integer),
        "const_int2" | "get_integer2" | "toint2" | "iswizzle2" | "ivector2" => Some(ValueType::Integer2),
        "const_int3" | "get_integer3" | "toint3" | "iswizzle3" | "ivector3" => Some(ValueType::Integer3),
        "const_int4" | "get_integer4" | "toint4" | "iswizzle4" | "ivector4" => Some(ValueType::Integer4),
        "const_float1" | "get_float1" | "tofloat" | "swizzle1" | "samplelum" | "atan2" | "dot" => Some(ValueType::Float),
        "const_float2" | "get_float2" | "tofloat2" | "swizzle2" | "vector2" | "cartesian" => Some(ValueType::Float2),
        "const_float3" | "get_float3" | "tofloat3" | "swizzle3" | "vector3" => Some(ValueType::Float3),
        "const_float4" | "get_float4" | "tofloat4" | "swizzle4" | "vector4" | "samplecol" => Some(ValueType::Float4),
        _ => None,
    };
    if fixed.is_some() {
        return fixed;
    }

    let slots: &[usize] = match node.op.as_str() {
        "ifelse" => &[1, 2],
        "sequence" => &[1],
        "while" => &[2, 0],
        "add" | "sub" | "mul" | "div" | "mod" | "min" | "max" | "lerp" | "rand" => &[0, 1],
        _ => &[0],
    };
    for &slot in slots {
        if let Some(source) = node.inputs.get(slot).copied().flatten()
            && let Some(kind) = resolve_node_output_type(graph, source, visited)
        {
            return Some(kind);
        }
    }
    None
}

fn operation_accepts(op: &str, slot: usize, sibling: Option<ValueType>, candidate: ValueType) -> bool {
    let matches_sibling = |kind: ValueType| sibling.is_none_or(|other| other == kind);
    match op {
        "and" | "or" | "not" => candidate == ValueType::Boolean,
        "tofloat" => candidate == ValueType::Integer,
        "tofloat2" => candidate == ValueType::Integer2,
        "tofloat3" => candidate == ValueType::Integer3,
        "tofloat4" => candidate == ValueType::Integer4,
        "toint1" => candidate == ValueType::Float,
        "toint2" => candidate == ValueType::Float2,
        "toint3" => candidate == ValueType::Float3,
        "toint4" => candidate == ValueType::Float4,
        "swizzle1" | "swizzle2" | "swizzle3" | "swizzle4" => is_float(candidate),
        "iswizzle1" | "iswizzle2" | "iswizzle3" | "iswizzle4" => is_integer(candidate),
        "vector2" | "vector3" | "vector4" => {
            let count = op.chars().last().and_then(|c| c.to_digit(10)).unwrap_or(1) as u8;
            let dim = type_dimensions(candidate);
            is_float(candidate) && dim < count && sibling.is_none_or(|other| type_dimensions(other) + dim == count)
        }
        "ivector2" | "ivector3" | "ivector4" => {
            let count = op.chars().last().and_then(|c| c.to_digit(10)).unwrap_or(1) as u8;
            let dim = type_dimensions(candidate);
            is_integer(candidate) && dim < count && sibling.is_none_or(|other| type_dimensions(other) + dim == count)
        }
        "samplelum" | "samplecol" | "atan2" => candidate == ValueType::Float2,
        "cartesian" => candidate == ValueType::Float,
        "mulscalar" => {
            if slot == 1 {
                candidate == ValueType::Float
            } else {
                is_float(candidate)
            }
        }
        "add" | "sub" | "mul" | "div" | "mod" | "min" | "max" => is_numeric(candidate) && matches_sibling(candidate),
        "neg" | "abs" => is_numeric(candidate),
        "dot" | "pow" => is_float(candidate) && matches_sibling(candidate),
        "floor" | "ceil" | "cos" | "sin" | "tan" | "sqrt" | "log" | "exp" | "log2" | "pow2" | "rand" => is_float(candidate),
        "lerp" => {
            if slot == 2 {
                candidate == ValueType::Float || matches_sibling(candidate)
            } else {
                is_float(candidate) && matches_sibling(candidate)
            }
        }
        "eq" | "noteq" => matches_sibling(candidate),
        "gt" | "gteq" | "lr" | "lreq" => matches!(candidate, ValueType::Float | ValueType::Integer | ValueType::Boolean) && matches_sibling(candidate),
        "ifelse" => slot != 0 || candidate == ValueType::Boolean,
        "while" => slot != 1 || candidate == ValueType::Boolean,
        "set" | "passthrough" | "sequence" => true,
        _ => true,
    }
}

fn operation_can_output(op: &str, candidate: ValueType) -> bool {
    match op {
        "const_bool" | "get_bool" | "and" | "or" | "not" | "eq" | "noteq" | "gt" | "gteq" | "lr" | "lreq" | "isdefined" => candidate == ValueType::Boolean,
        "const_string" | "get_string" => candidate == ValueType::String,
        "const_int1" | "get_integer1" | "toint1" | "iswizzle1" => candidate == ValueType::Integer,
        "const_int2" | "get_integer2" | "toint2" | "iswizzle2" | "ivector2" => candidate == ValueType::Integer2,
        "const_int3" | "get_integer3" | "toint3" | "iswizzle3" | "ivector3" => candidate == ValueType::Integer3,
        "const_int4" | "get_integer4" | "toint4" | "iswizzle4" | "ivector4" => candidate == ValueType::Integer4,
        "const_float1" | "get_float1" | "tofloat" | "swizzle1" | "samplelum" | "atan2" | "dot" => candidate == ValueType::Float,
        "const_float2" | "get_float2" | "tofloat2" | "swizzle2" | "vector2" | "cartesian" => candidate == ValueType::Float2,
        "const_float3" | "get_float3" | "tofloat3" | "swizzle3" | "vector3" => candidate == ValueType::Float3,
        "const_float4" | "get_float4" | "tofloat4" | "swizzle4" | "vector4" | "samplecol" => candidate == ValueType::Float4,
        "neg" | "abs" | "add" | "sub" | "mul" | "div" | "mod" | "min" | "max" => is_numeric(candidate),
        "mulscalar" | "floor" | "ceil" | "cos" | "sin" | "tan" | "sqrt" | "log" | "exp" | "log2" | "pow2" | "pow" | "lerp" | "rand" => is_float(candidate),
        "set" | "passthrough" | "ifelse" | "sequence" | "while" => true,
        _ => true,
    }
}

fn instance_graph<'a>(app: &'a MaterialCraftApp, package: &str, graph: &str) -> Option<&'a Graph> {
    app.session
        .pkg
        .dependencies
        .get(package)
        .or_else(|| app.session.library.packages.get(package))
        .and_then(|pkg| pkg.graph_by_name(graph))
        .map(|(_, found)| found)
}

fn target_accepts(graph: &FunctionGraph, node: &FunctionNode, slot: usize, candidate: ValueType) -> bool {
    if let Some(instance) = &node.instance {
        return instance.inputs.get(slot).and_then(|port| ValueType::from_code(port.type_code)) == Some(candidate);
    }

    let sibling_slot = match (node.op.as_str(), slot) {
        ("lerp", 2) => node.inputs.first().copied().flatten().or_else(|| node.inputs.get(1).copied().flatten()),
        (
            "vector2" | "vector3" | "vector4" | "ivector2" | "ivector3" | "ivector4" | "add" | "sub" | "mul" | "div" | "mod" | "min" | "max" | "dot" | "pow"
            | "lerp" | "eq" | "noteq" | "gt" | "gteq" | "lr" | "lreq",
            0 | 1,
        ) => node.inputs.get(usize::from(slot == 0)).copied().flatten(),
        _ => None,
    };
    let sibling = sibling_slot.and_then(|id| resolve_node_output_type(graph, id, &mut BTreeSet::new()));
    operation_accepts(&node.op, slot, sibling, candidate)
}

/// First compatible input slot of `entry` for a wire pulled from `from_node`'s output.
pub(super) fn compatible_input_slot(app: &MaterialCraftApp, graph: &FunctionGraph, from_node: u32, entry: &FunctionLibraryDrag) -> Option<usize> {
    let from_type = resolve_node_output_type(graph, from_node, &mut BTreeSet::new());
    match entry {
        FunctionLibraryDrag::Operation(op) => {
            let def = definition(op)?;
            if def.inputs.is_empty() {
                return None;
            }
            let Some(from_type) = from_type else {
                return Some(0);
            };
            if operation_accepts(op, 0, None, from_type) {
                Some(0)
            } else if op == "ifelse" && def.inputs.len() > 1 && operation_accepts(op, 1, None, from_type) {
                Some(1)
            } else {
                None
            }
        }
        FunctionLibraryDrag::Instance { package, graph: graph_name } => {
            let target = instance_graph(app, package, graph_name)?;
            let (inputs, _) = graph_ports(target).ok()?;
            if inputs.is_empty() {
                return None;
            }
            match from_type {
                Some(from_type) => inputs.iter().position(|port| port.type_code == from_type as u32),
                None => Some(0),
            }
        }
    }
}

pub(super) fn compatible_with_wire(app: &MaterialCraftApp, graph: &FunctionGraph, wire: SearchWire, entry: &FunctionLibraryDrag) -> bool {
    match wire {
        SearchWire::From(from_node) => compatible_input_slot(app, graph, from_node, entry).is_some(),
        SearchWire::To(to_node, slot) => {
            let Some(target) = graph.node(to_node) else {
                return true;
            };
            match entry {
                FunctionLibraryDrag::Operation(op) => {
                    ValueType::ALL.into_iter().any(|vt| operation_can_output(op, vt) && target_accepts(graph, target, slot, vt))
                }
                FunctionLibraryDrag::Instance { package, graph: graph_name } => {
                    let Some(source) = instance_graph(app, package, graph_name) else {
                        return false;
                    };
                    let Ok((_, outputs)) = graph_ports(source) else {
                        return false;
                    };
                    outputs.first().and_then(|port| ValueType::from_code(port.type_code)).is_some_and(|vt| target_accepts(graph, target, slot, vt))
                }
            }
        }
    }
}
