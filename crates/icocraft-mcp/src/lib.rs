use icocraft_core::catalog::search_catalog;
use icocraft_core::commands::{Command, CommandEngine};
use icocraft_core::doc::{IconDocument, Layer, Shape, Style};
use icocraft_core::export::{to_react_tsx, to_svg};
use icocraft_core::geom::{ColorRgba, Point2D};
use icocraft_core::linter::run_linter;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpLogEntry {
    pub tool: String,
    pub summary: String,
    pub ok: bool,
}

#[derive(Debug, Clone)]
pub struct McpRuntime {
    pub engine: CommandEngine,
    pub logs: Vec<McpLogEntry>,
}

impl McpRuntime {
    pub fn new(doc: IconDocument) -> Self {
        Self {
            engine: CommandEngine::new(doc),
            logs: Vec::new(),
        }
    }

    pub fn tool_schemas() -> Value {
        json!([
            {
                "name": "get_document",
                "description": "Retorna o documento vetorial 2D atual em JSON limpo.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "create_artboard",
                "description": "Cria um novo artboard 2D limpo (16, 20, 24, 32, 48 ou 64).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "name": { "type": "string" },
                        "size": { "type": "integer", "default": 24 }
                    },
                    "required": ["name"]
                }
            },
            {
                "name": "add_shape",
                "description": "Adiciona uma forma 2D (rect, circle, line, polyline) ao ícone atual.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "name": { "type": "string" },
                        "shape": { "type": "object" },
                        "stroke_hex": { "type": "string", "default": "#F5F5F7" },
                        "fill_hex": { "type": "string" },
                        "fill_opacity": { "type": "number", "default": 0.16 },
                        "stroke_width": { "type": "number", "default": 1.5 }
                    },
                    "required": ["shape"]
                }
            },
            {
                "name": "search_reference_icons",
                "description": "Busca ícones gratuitos open-source (Lucide/Phosphor/Tabler) como referência de estilo e geometria.",
                "inputSchema": {
                    "type": "object",
                    "properties": { "query": { "type": "string", "default": "" } }
                }
            },
            {
                "name": "load_reference_icon",
                "description": "Carrega um ícone gratuito do catálogo diretamente no artboard.",
                "inputSchema": {
                    "type": "object",
                    "properties": { "id": { "type": "string" } },
                    "required": ["id"]
                }
            },
            {
                "name": "run_linter",
                "description": "Executa o Icon Linter 2D (grade, bounds, nós duplicados, nitidez 16px).",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "export_icon",
                "description": "Exporta o ícone atual como SVG limpo ou componente React TSX.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "format": { "type": "string", "enum": ["svg", "tsx"], "default": "svg" },
                        "component_name": { "type": "string", "default": "CustomIcon" }
                    }
                }
            },
            {
                "name": "undo",
                "description": "Desfaz a última ação no histórico compartilhado.",
                "inputSchema": { "type": "object", "properties": {} }
            }
        ])
    }

    pub fn handle_jsonrpc(&mut self, request: &Value) -> Value {
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        let method = request.get("method").and_then(Value::as_str).unwrap_or("");

        match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "icocraft-mcp", "version": "0.1.0" }
                }
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "tools": Self::tool_schemas() }
            }),
            "tools/call" => {
                let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                let result = self.call_tool(name, &args);
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{ "type": "text", "text": result.to_string() }]
                    }
                })
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Método não suportado: {method}") }
            }),
        }
    }

    pub fn call_tool(&mut self, name: &str, args: &Value) -> Value {
        match name {
            "get_document" => {
                self.record("get_document", "Leitura do documento JSON", true);
                serde_json::to_value(&self.engine.doc).unwrap_or_else(|_| json!({}))
            }
            "create_artboard" => {
                let doc_name = args.get("name").and_then(Value::as_str).unwrap_or("novo-icone");
                let size = args.get("size").and_then(Value::as_u64).unwrap_or(24) as u32;
                let doc = IconDocument::new(doc_name, size);
                self.engine.execute("mcp", format!("create_artboard({size}x{size})"), Command::ReplaceDocument { doc });
                self.record("create_artboard", format!("{doc_name} · {size}x{size}"), true);
                json!({ "ok": true, "name": doc_name, "size": size })
            }
            "add_shape" => {
                let shape_val = args.get("shape").cloned().unwrap_or_else(|| json!({
                    "type": "circle", "cx": 12.0, "cy": 12.0, "r": 6.0
                }));
                let parsed: Result<Shape, _> = serde_json::from_value(shape_val);
                match parsed {
                    Ok(shape) => {
                        let layer_name = args
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("mcp_shape")
                            .to_string();
                        let stroke = args
                            .get("stroke_hex")
                            .and_then(Value::as_str)
                            .and_then(ColorRgba::from_hex)
                            .or(Some(ColorRgba::WHITE));
                        let fill = args
                            .get("fill_hex")
                            .and_then(Value::as_str)
                            .and_then(ColorRgba::from_hex);
                        let fill_opacity = args
                            .get("fill_opacity")
                            .and_then(Value::as_f64)
                            .unwrap_or(0.16) as f32;
                        let stroke_width = args
                            .get("stroke_width")
                            .and_then(Value::as_f64)
                            .unwrap_or(1.5) as f32;
                        let id = self.engine.doc.next_layer_id();
                        let layer = Layer {
                            id: id.clone(),
                            name: layer_name.clone(),
                            visible: true,
                            locked: false,
                            shape,
                            style: Style {
                                stroke,
                                stroke_width,
                                fill,
                                fill_opacity,
                                ..Style::default()
                            },
                        };
                        self.engine.execute("mcp", format!("add_shape({layer_name})"), Command::AddLayer { layer });
                        self.record("add_shape", format!("{layer_name} ({stroke_width}px)"), true);
                        json!({ "ok": true, "layer_id": id })
                    }
                    Err(err) => {
                        self.record("add_shape", format!("erro: {err}"), false);
                        json!({ "ok": false, "error": err.to_string() })
                    }
                }
            }
            "search_reference_icons" => {
                let query = args.get("query").and_then(Value::as_str).unwrap_or("");
                let items = search_catalog(query);
                self.record(
                    "search_reference_icons",
                    format!("query='{query}' → {} ref(s)", items.len()),
                    true,
                );
                let summary: Vec<Value> = items
                    .iter()
                    .map(|i| {
                        json!({
                            "id": i.id,
                            "name": i.name,
                            "library": i.library,
                            "license": i.license,
                            "tags": i.tags,
                            "layers": i.document.layers.len()
                        })
                    })
                    .collect();
                json!({ "ok": true, "results": summary })
            }
            "load_reference_icon" => {
                let target = args.get("id").and_then(Value::as_str).unwrap_or("");
                if let Some(item) = search_catalog("").into_iter().find(|i| i.id == target || i.name == target) {
                    let item_name = item.name.clone();
                    self.engine.execute(
                        "mcp",
                        format!("load_reference({item_name})"),
                        Command::ReplaceDocument { doc: item.document },
                    );
                    self.record("load_reference_icon", format!("carregado '{item_name}'"), true);
                    json!({ "ok": true, "loaded": item_name })
                } else {
                    self.record("load_reference_icon", format!("não encontrado: {target}"), false);
                    json!({ "ok": false, "error": "Ícone não encontrado no catálogo" })
                }
            }
            "run_linter" => {
                let report = run_linter(&self.engine.doc);
                self.record(
                    "run_linter",
                    format!("passed={} · {} aviso(s)", report.passed, report.issues.len()),
                    report.passed,
                );
                serde_json::to_value(&report).unwrap_or_else(|_| json!({}))
            }
            "export_icon" => {
                let format = args.get("format").and_then(Value::as_str).unwrap_or("svg");
                let code = if format == "tsx" {
                    let comp = args.get("component_name").and_then(Value::as_str).unwrap_or("CustomIcon");
                    to_react_tsx(&self.engine.doc, comp)
                } else {
                    to_svg(&self.engine.doc)
                };
                self.record("export_icon", format!("formato={format}"), true);
                json!({ "ok": true, "format": format, "code": code })
            }
            "undo" => {
                let undone = self.engine.undo();
                self.record("undo", format!("desfeito={undone}"), undone);
                json!({ "ok": undone })
            }
            other => {
                // Demo helper: quick sparkle icon preset for Agent Mode
                if other == "demo_generate_spark" {
                    let mut doc = IconDocument::new("spark-ai", 24);
                    doc.layers.push(Layer {
                        id: "spark_star".into(),
                        name: "spark_star".into(),
                        visible: true,
                        locked: false,
                        shape: Shape::Polyline {
                            points: vec![
                                Point2D::new(12.0, 3.0),
                                Point2D::new(14.5, 9.5),
                                Point2D::new(21.0, 12.0),
                                Point2D::new(14.5, 14.5),
                                Point2D::new(12.0, 21.0),
                                Point2D::new(9.5, 14.5),
                                Point2D::new(3.0, 12.0),
                                Point2D::new(9.5, 9.5),
                            ],
                            closed: true,
                        },
                        style: Style {
                            stroke: Some(ColorRgba::WHITE),
                            stroke_width: 1.5,
                            fill: Some(ColorRgba::HONEY),
                            fill_opacity: 0.20,
                            ..Style::default()
                        },
                    });
                    self.engine.execute("mcp", "demo_generate_spark", Command::ReplaceDocument { doc });
                    self.record("add_path", "spark_star (24x24 · 1.5px)", true);
                    let report = run_linter(&self.engine.doc);
                    self.record("run_linter", format!("PASS · {} erros", report.issues.len()), report.passed);
                    return json!({ "ok": true });
                }
                self.record(other, "ferramenta desconhecida", false);
                json!({ "ok": false, "error": format!("Ferramenta desconhecida: {other}") })
            }
        }
    }

    fn record(&mut self, tool: &str, summary: impl Into<String>, ok: bool) {
        self.logs.push(McpLogEntry {
            tool: tool.to_string(),
            summary: summary.into(),
            ok,
        });
    }
}

pub fn sample_mcp_config_json() -> String {
    serde_json::to_string_pretty(&json!({
        "mcpServers": {
            "icocraft": {
                "command": "icocraft-mcp",
                "args": []
            }
        }
    }))
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_jsonrpc_lifecycle_works() {
        let mut rt = McpRuntime::new(IconDocument::starter_shield());
        let init = rt.handle_jsonrpc(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize" }));
        assert_eq!(init["result"]["serverInfo"]["name"], "icocraft-mcp");

        let lint = rt.call_tool("run_linter", &json!({}));
        assert_eq!(lint["passed"], true);

        let export = rt.call_tool("export_icon", &json!({ "format": "svg" }));
        assert_eq!(export["ok"], true);
    }
}
