use super::{GraphCamera, NodeSearch};
use crate::{MaterialCraftApp, i18n::tr, theme::Tokens};
use egui::{Pos2, Ui};
use egui_phosphor::regular as icon;
use materialcraft_engine::{
    core::{NodeId, ValueType},
    nodes::{NodeDefinition, PortKind, output_port_value_type},
};
use serde_json::json;

/// The search popup's area
pub(super) fn area() -> egui::Id {
    egui::Id::unique("node-search")
}

pub(super) fn open_search(app: &mut MaterialCraftApp, ctx: &egui::Context, at: Pos2, connect: Option<(NodeId, String)>) {
    if crate::shell::modality::Modality::capture(app, ctx).is_blocked() {
        return;
    }
    app.graph.search = Some(NodeSearch { at, text: String::new(), sel: 0, connect, connect_to: None, focus: true });
}

/// The search for a node whose output feeds input `to` (a wire dragged off it onto empty canvas)
pub(super) fn open_search_to(app: &mut MaterialCraftApp, ctx: &egui::Context, at: Pos2, to: (NodeId, String)) {
    open_search(app, ctx, at, None);
    if let Some(search) = app.graph.search.as_mut() {
        search.connect_to = Some(to);
    }
}

/// Catalog entries matching `text` (label or id contains every word)
pub(super) fn matches(text: &str) -> Vec<&'static NodeDefinition> {
    let words: Vec<String> = text.split_whitespace().map(str::to_ascii_lowercase).collect();
    let mut v: Vec<_> = materialcraft_engine::nodes::catalog()
        .iter()
        .filter(|d| d.id != "graph_instance")
        .filter(|d| {
            let hay = format!("{} {} {}", d.label.to_ascii_lowercase(), d.id, d.category.to_ascii_lowercase());
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .collect();
    if let Some(w) = words.first() {
        v.sort_by_key(|d| !d.label.to_ascii_lowercase().starts_with(w.as_str()));
    }
    v
}

#[derive(Clone, Copy, Debug)]
enum TargetInputConstraint {
    Value(ValueType),
    Passthrough,
    Image(PortKind),
}

fn source_output_constraint(app: &MaterialCraftApp, from_node: NodeId, from_port: &str) -> Option<(PortKind, Option<ValueType>)> {
    let graph = app.session.graph().ok()?;
    let node = graph.node(from_node).ok()?;
    let value_type = output_port_value_type(graph, from_node, from_port).ok().flatten();
    let kind = if value_type.is_some() {
        PortKind::Value
    } else {
        materialcraft_engine::eval::ports(&app.session.pkg, graph, node).1.into_iter().find(|port| port.id == from_port).map_or(PortKind::Any, |port| port.kind)
    };
    Some((kind, value_type))
}

fn target_input_constraint(app: &MaterialCraftApp, to_node: NodeId, to_port: &str) -> Option<TargetInputConstraint> {
    let graph = app.session.graph().ok()?;
    let node = graph.node(to_node).ok()?;
    let expected_value = node
        .input_values
        .get(to_port)
        .copied()
        .or_else(|| node.instance.as_ref()?.inputs.iter().find(|port| port.identifier == to_port).and_then(|port| ValueType::from_code(port.type_code)));
    if let Some(expected) = expected_value {
        return Some(TargetInputConstraint::Value(expected));
    }
    if matches!(node.def.as_str(), "output" | "dot") {
        return Some(TargetInputConstraint::Passthrough);
    }
    let kind =
        materialcraft_engine::eval::ports(&app.session.pkg, graph, node).0.into_iter().find(|port| port.id == to_port).map_or(PortKind::Any, |port| port.kind);
    Some(TargetInputConstraint::Image(kind))
}

fn accepts_source(definition: &NodeDefinition, source_kind: PortKind, source_value: Option<ValueType>) -> bool {
    if source_kind == PortKind::Value {
        return matches!(definition.id, "dot" | "output")
            || (definition.id == "value_processor" && source_value.is_none_or(|value_type| value_type == ValueType::Float));
    }
    definition.inputs.iter().any(|input| source_kind.connects_to(input.kind))
}

fn feeds_target(definition: &NodeDefinition, constraint: TargetInputConstraint) -> bool {
    match constraint {
        TargetInputConstraint::Value(expected) => definition.id == "input_value" || (definition.id == "value_processor" && expected == ValueType::Float),
        TargetInputConstraint::Passthrough => !definition.outputs.is_empty(),
        TargetInputConstraint::Image(target_kind) => definition.outputs.iter().any(|output| output.kind.connects_to(target_kind)),
    }
}

/// Catalog entries matching `search.text` and compatible with any wire being dragged.
pub(super) fn filtered_matches(app: &MaterialCraftApp, search: &NodeSearch) -> Vec<&'static NodeDefinition> {
    let mut list = matches(&search.text);
    if let Some((from_node, from_port)) = &search.connect
        && let Some((source_kind, source_value)) = source_output_constraint(app, *from_node, from_port)
    {
        list.retain(|definition| accepts_source(definition, source_kind, source_value));
    }
    if let Some((to_node, to_port)) = &search.connect_to
        && let Some(constraint) = target_input_constraint(app, *to_node, to_port)
    {
        list.retain(|definition| feeds_target(definition, constraint));
    }
    list
}

fn best_output_for_target(app: &MaterialCraftApp, added: NodeId, constraint: Option<TargetInputConstraint>) -> Option<String> {
    let graph = app.session.graph().ok()?;
    let node = graph.node(added).ok()?;
    let outputs = materialcraft_engine::eval::ports(&app.session.pkg, graph, node).1;
    let preferred = match constraint {
        Some(TargetInputConstraint::Value(_)) => outputs.iter().find(|output| output.kind == PortKind::Value),
        Some(TargetInputConstraint::Image(target_kind)) => {
            outputs.iter().find(|output| output.kind == target_kind).or_else(|| outputs.iter().find(|output| output.kind.connects_to(target_kind)))
        }
        Some(TargetInputConstraint::Passthrough) | None => None,
    };
    preferred.or_else(|| outputs.first()).map(|output| output.id.clone())
}

pub(super) fn show(app: &mut MaterialCraftApp, ui: &mut Ui, cam: &GraphCamera) {
    let blocked = crate::shell::modality::Modality::capture(app, ui.ctx()).is_blocked();
    let Some(mut s) = app.graph.search.take() else { return };

    let tk = Tokens::get(ui.ctx());
    let screen = cam.to_screen(s.at);
    let mut close = false;
    let mut pick: Option<&'static str> = None;
    egui::Area::new(area()).fixed_pos(screen).order(egui::Order::Foreground).show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_width(260.0);
            if blocked {
                ui.disable();
                s.focus = true;
            }
            let mut reveal_selection = s.focus;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(icon::MAGNIFYING_GLASS).color(tk.text_dim));
                let r = ui.add(egui::TextEdit::singleline(&mut s.text).hint_text(tr("Search nodes...")).desired_width(220.0));
                crate::widgets::name(&r, egui::Role::SearchInput, "Search nodes");
                if s.focus && !blocked {
                    r.request_focus();
                    s.focus = false;
                }
                if r.changed() {
                    s.sel = 0;
                    reveal_selection = true;
                }
            });
            let list = filtered_matches(app, &s);
            let (up, down, enter) = ui.input(|i| {
                let pressed = |key| !blocked && i.key_pressed(key);
                (pressed(egui::Key::ArrowUp), pressed(egui::Key::ArrowDown), pressed(egui::Key::Enter))
            });
            let esc = !blocked && crate::framework::escape_pressed(ui.ctx());
            s.sel = s.sel.min(list.len().saturating_sub(1));
            if down {
                s.sel = (s.sel + 1).min(list.len().saturating_sub(1));
            }
            if up {
                s.sel = s.sel.saturating_sub(1);
            }
            if esc {
                close = true;
            }
            if enter && let Some(d) = list.get(s.sel) {
                pick = Some(d.id);
            }
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                for (i, d) in list.iter().enumerate() {
                    let r = ui.add(
                        egui::Button::selectable(i == s.sel, format!("{}   ", d.label))
                            .min_size(egui::vec2(ui.available_width(), 0.0))
                            .right_text(egui::RichText::new(d.group()).size(10.0).color(tk.text_dim)),
                    );
                    if i == s.sel && (up || down || reveal_selection) {
                        r.scroll_to_me(None);
                    }
                    if r.clicked() {
                        pick = Some(d.id);
                    }
                }
                if list.is_empty() {
                    ui.label(egui::RichText::new(tr("No matching node")).color(tk.text_dim));
                }
            });
        });
    });
    let clicked_out = !blocked
        && ui.input(|i| i.pointer.any_pressed())
        && ui.ctx().pointer_interact_pos().is_some_and(|p| !ui.ctx().layer_id_at(p).is_some_and(|l| l.id == area()));
    if let Some(def) = pick.filter(|_| !crate::shell::modality::Modality::capture(app, ui.ctx()).is_blocked()) {
        let mut p = json!({"def": def, "at": [s.at.x, s.at.y - 20.0]});
        if let Some((n, port)) = s.connect {
            p["connectFrom"] = json!({"node": n.0, "port": port});
        }
        let target_constraint = s.connect_to.as_ref().and_then(|(to, port)| target_input_constraint(app, *to, port));
        if def == "input_value"
            && let Some(TargetInputConstraint::Value(expected)) = target_constraint
            && expected != ValueType::Float
        {
            p["params"] = json!({"default": expected.default_value()});
        }
        let added = app.run("graph.node.add", p).and_then(|result| result.get("id").and_then(serde_json::Value::as_u64)).map(NodeId);
        if let (Some(id), Some((to, port))) = (added, s.connect_to)
            && let Some(output) = best_output_for_target(app, id, target_constraint)
        {
            app.run("graph.connect", json!({"from": id.0, "fromPort": output, "to": to.0, "toPort": port}));
        }
        crate::framework::focus_canvas(ui.ctx());
    } else if !close && !clicked_out {
        app.graph.search = Some(s);
    } else if close {
        crate::framework::focus_canvas(ui.ctx());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::frames::Frames;
    use egui::{Event, Key, Modifiers, PointerButton, vec2};
    use materialcraft_engine::new_session;

    fn app() -> MaterialCraftApp {
        MaterialCraftApp::headless(new_session(), crate::UiState::default())
    }

    fn ids_from_output(app: &MaterialCraftApp, node: NodeId, port: &str) -> Vec<&'static str> {
        let search = NodeSearch { at: Pos2::ZERO, text: String::new(), sel: 0, connect: Some((node, port.into())), connect_to: None, focus: false };
        filtered_matches(app, &search).into_iter().map(|definition| definition.id).collect()
    }

    fn ids_to_input(app: &MaterialCraftApp, node: NodeId, port: &str) -> Vec<&'static str> {
        let search = NodeSearch { at: Pos2::ZERO, text: String::new(), sel: 0, connect: None, connect_to: Some((node, port.into())), focus: false };
        filtered_matches(app, &search).into_iter().map(|definition| definition.id).collect()
    }

    #[test]
    fn output_wire_search_shows_only_compatible_nodes() {
        let mut app = app();
        let gray = NodeId(app.run("graph.node.add", json!({"def": "perlin_noise"})).unwrap()["id"].as_u64().unwrap());
        let color = NodeId(app.run("graph.node.add", json!({"def": "normal"})).unwrap()["id"].as_u64().unwrap());
        let float_val = NodeId(app.run("graph.node.add", json!({"def": "input_value"})).unwrap()["id"].as_u64().unwrap());
        let int_val =
            NodeId(app.run("graph.node.add", json!({"def": "input_value", "params": {"default": {"t": "int", "v": 3}}})).unwrap()["id"].as_u64().unwrap());
        let dot_val = NodeId(app.run("graph.node.add", json!({"def": "dot", "connectFrom": {"node": float_val.0}})).unwrap()["id"].as_u64().unwrap());

        let from_gray = ids_from_output(&app, gray, "output");
        assert!(from_gray.contains(&"normal"));
        assert!(from_gray.contains(&"gradient_map"));
        assert!(from_gray.contains(&"blur"));
        assert!(from_gray.contains(&"blend"));
        assert!(from_gray.contains(&"output"));
        assert!(from_gray.contains(&"dot"));
        assert!(!from_gray.contains(&"uniform"));
        assert!(!from_gray.contains(&"perlin_noise"));
        assert!(!from_gray.contains(&"hsl"));
        assert!(!from_gray.contains(&"grayscale_conversion"));
        assert!(!from_gray.contains(&"input_value"));

        let from_color = ids_from_output(&app, color, "output");
        assert!(from_color.contains(&"hsl"));
        assert!(from_color.contains(&"grayscale_conversion"));
        assert!(from_color.contains(&"blur"));
        assert!(from_color.contains(&"output"));
        assert!(!from_color.contains(&"normal"));
        assert!(!from_color.contains(&"gradient_map"));
        assert!(!from_color.contains(&"uniform"));

        let from_float = ids_from_output(&app, float_val, "output");
        assert_eq!(from_float, vec!["value_processor", "output", "dot"]);
        assert_eq!(ids_from_output(&app, dot_val, "output"), vec!["value_processor", "output", "dot"]);

        let from_int = ids_from_output(&app, int_val, "output");
        assert_eq!(from_int, vec!["output", "dot"]);
    }

    #[test]
    fn input_wire_search_shows_only_compatible_nodes() {
        let mut app = app();
        let normal = NodeId(app.run("graph.node.add", json!({"def": "normal"})).unwrap()["id"].as_u64().unwrap());
        let hsl = NodeId(app.run("graph.node.add", json!({"def": "hsl"})).unwrap()["id"].as_u64().unwrap());
        let value_proc = NodeId(app.run("graph.node.add", json!({"def": "value_processor"})).unwrap()["id"].as_u64().unwrap());
        let output = NodeId(app.run("graph.node.add", json!({"def": "output"})).unwrap()["id"].as_u64().unwrap());

        let to_gray = ids_to_input(&app, normal, "input");
        assert!(to_gray.contains(&"perlin_noise"));
        assert!(to_gray.contains(&"uniform"));
        assert!(to_gray.contains(&"grayscale_conversion"));
        assert!(to_gray.contains(&"bevel"));
        assert!(!to_gray.contains(&"hsl"));
        assert!(!to_gray.contains(&"normal"));
        assert!(!to_gray.contains(&"input_value"));
        assert!(!to_gray.contains(&"output"));

        let to_color = ids_to_input(&app, hsl, "input");
        assert!(to_color.contains(&"normal"));
        assert!(to_color.contains(&"uniform"));
        assert!(to_color.contains(&"bevel"));
        assert!(!to_color.contains(&"perlin_noise"));
        assert!(!to_color.contains(&"grayscale_conversion"));
        assert!(!to_color.contains(&"input_value"));
        assert!(!to_color.contains(&"output"));

        let to_value = ids_to_input(&app, value_proc, "value1");
        assert_eq!(to_value, vec!["value_processor", "input_value"]);

        let to_output = ids_to_input(&app, output, "input");
        assert!(to_output.contains(&"uniform"));
        assert!(to_output.contains(&"input_value"));
        assert!(!to_output.contains(&"output"));
    }

    #[test]
    fn input_wire_pick_connects_matching_output_port_on_multi_output_nodes() {
        let mut frames = Frames::new(new_session());
        let hsl = NodeId(frames.app.run("graph.node.add", json!({"def": "hsl", "at": [320, 0]})).unwrap()["id"].as_u64().unwrap());
        frames.app.ui.frame_all = true;
        frames.run(Vec::new(), Modifiers::NONE);
        let input = frames.app.graph.ports.iter().find(|p| p.node == hsl && !p.output && p.port == "input").unwrap().pos;
        let drop = input + vec2(-120.0, 40.0);

        frames.run(vec![Event::PointerMoved(input)], Modifiers::NONE);
        frames.run(vec![Event::PointerButton { pos: input, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }], Modifiers::NONE);
        frames.run(vec![Event::PointerMoved(drop)], Modifiers::NONE);
        frames.run(vec![Event::PointerButton { pos: drop, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }], Modifiers::NONE);
        frames.run(Vec::new(), Modifiers::NONE);
        assert!(frames.app.graph.search.is_some());

        frames.run(
            vec![Event::Text("bevel".into()), Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }],
            Modifiers::NONE,
        );
        let graph = frames.app.session.graph().unwrap();
        let conn = graph.input_of(hsl, "input").unwrap();
        assert_eq!(conn.from_port, "normal");
    }
}
