use eg_core::{EgError, EgResult};
use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Parser};

static IO_CALL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b(read(?:C|UC|H|UH|D|Q|F|DF|S|B)|write(?:C|H|D|Q|F|DF|S|B))\s*\(")
        .expect("valid regex")
});

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketIoCall {
    pub method: String,
    pub line: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaMethodInfo {
    pub name: String,
    pub start_line: usize,
    pub end_line: usize,
    pub is_empty_body: bool,
    pub is_stub: bool,
    pub io_calls: Vec<PacketIoCall>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaTypeInfo {
    pub kind: String, // class | interface | enum | record
    pub name: String,
    pub superclass: Option<String>,
    pub annotations: Vec<String>,
    pub start_line: usize,
    pub methods: Vec<JavaMethodInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoMarker {
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaFileAst {
    pub relative_path: String,
    pub package_name: Option<String>,
    pub imports: Vec<String>,
    pub types: Vec<JavaTypeInfo>,
    pub todos: Vec<TodoMarker>,
    pub syntax_error_count: usize,
    pub line_count: usize,
    pub uses_compact_main: bool,
}

/// Parses a Java 25 source file using `tree-sitter-java` AST + comment/serialization extraction.
pub fn parse_java_source(relative_path: &str, source: &str) -> EgResult<JavaFileAst> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_java::LANGUAGE.into())
        .map_err(|e| EgError::EmulatorAnalysis(format!("Falha ao configurar tree-sitter-java: {e}")))?;

    let tree = parser.parse(source, None).ok_or_else(|| {
        EgError::EmulatorAnalysis(format!("tree-sitter retornou árvore nula para {relative_path}"))
    })?;

    let bytes = source.as_bytes();
    let root = tree.root_node();

    let mut package_name = None;
    let mut imports = Vec::new();
    let mut types = Vec::new();
    let mut todos = Vec::new();
    let mut syntax_error_count = 0usize;
    let mut uses_compact_main = false;

    walk_top_level(
        root,
        bytes,
        &mut package_name,
        &mut imports,
        &mut types,
        &mut todos,
        &mut syntax_error_count,
        &mut uses_compact_main,
    );

    Ok(JavaFileAst {
        relative_path: relative_path.to_string(),
        package_name,
        imports,
        types,
        todos,
        syntax_error_count,
        line_count: source.lines().count(),
        uses_compact_main,
    })
}

#[allow(clippy::too_many_arguments)]
fn walk_top_level(
    node: Node<'_>,
    bytes: &[u8],
    package_name: &mut Option<String>,
    imports: &mut Vec<String>,
    types: &mut Vec<JavaTypeInfo>,
    todos: &mut Vec<TodoMarker>,
    syntax_errors: &mut usize,
    uses_compact_main: &mut bool,
) {
    if node.is_error() || node.is_missing() {
        *syntax_errors += 1;
    }

    match node.kind() {
        "package_declaration" => {
            let txt = node_text(node, bytes);
            let cleaned = txt
                .trim()
                .trim_start_matches("package")
                .trim_end_matches(';')
                .trim()
                .to_string();
            if !cleaned.is_empty() {
                *package_name = Some(cleaned);
            }
        }
        "import_declaration" => {
            let txt = node_text(node, bytes);
            let cleaned = txt
                .trim()
                .trim_start_matches("import")
                .trim()
                .trim_start_matches("static")
                .trim_end_matches(';')
                .trim()
                .to_string();
            if !cleaned.is_empty() {
                imports.push(cleaned);
            }
        }
        "line_comment" | "block_comment" => {
            let txt = node_text(node, bytes);
            let upper = txt.to_ascii_uppercase();
            if upper.contains("TODO") || upper.contains("FIXME") || upper.contains("HACK") {
                todos.push(TodoMarker {
                    line: node.start_position().row + 1,
                    text: txt.trim().chars().take(160).collect(),
                });
            }
        }
        "class_declaration"
        | "interface_declaration"
        | "enum_declaration"
        | "record_declaration" => {
            if let Some(ti) = extract_type(node, bytes, todos, syntax_errors, uses_compact_main) {
                types.push(ti);
            }
            return;
        }
        _ => {}
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_top_level(
            child,
            bytes,
            package_name,
            imports,
            types,
            todos,
            syntax_errors,
            uses_compact_main,
        );
    }
}

fn extract_type(
    node: Node<'_>,
    bytes: &[u8],
    todos: &mut Vec<TodoMarker>,
    syntax_errors: &mut usize,
    uses_compact_main: &mut bool,
) -> Option<JavaTypeInfo> {
    let kind = match node.kind() {
        "class_declaration" => "class",
        "interface_declaration" => "interface",
        "enum_declaration" => "enum",
        "record_declaration" => "record",
        _ => "type",
    }
    .to_string();

    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(n, bytes).to_string())?;

    let superclass = node
        .child_by_field_name("superclass")
        .map(|n| {
            node_text(n, bytes)
                .trim()
                .trim_start_matches("extends")
                .trim()
                .to_string()
        })
        .filter(|s| !s.is_empty());

    let mut annotations = Vec::new();
    let mut methods = Vec::new();

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "modifiers" {
            let mut mcur = child.walk();
            for m in child.children(&mut mcur) {
                if m.kind() == "annotation" || m.kind() == "marker_annotation" {
                    annotations.push(node_text(m, bytes).trim().to_string());
                }
            }
        } else if matches!(
            child.kind(),
            "class_body" | "interface_body" | "enum_body" | "record_declaration_body"
        ) {
            extract_body_members(child, bytes, &mut methods, todos, syntax_errors, uses_compact_main);
        }
    }

    Some(JavaTypeInfo {
        kind,
        name,
        superclass,
        annotations,
        start_line: node.start_position().row + 1,
        methods,
    })
}

fn extract_body_members(
    body: Node<'_>,
    bytes: &[u8],
    methods: &mut Vec<JavaMethodInfo>,
    todos: &mut Vec<TodoMarker>,
    syntax_errors: &mut usize,
    uses_compact_main: &mut bool,
) {
    let mut cursor = body.walk();
    for child in body.children(&mut cursor) {
        if child.is_error() || child.is_missing() {
            *syntax_errors += 1;
        }
        match child.kind() {
            "method_declaration" => {
                let mname = child
                    .child_by_field_name("name")
                    .map(|n| node_text(n, bytes).to_string())
                    .unwrap_or_else(|| "anonymous".to_string());
                let params_txt = child
                    .child_by_field_name("parameters")
                    .map(|n| node_text(n, bytes).trim().to_string())
                    .unwrap_or_default();
                if mname == "main" && params_txt == "()" {
                    *uses_compact_main = true;
                }
                let body_node = child.child_by_field_name("body");
                let (is_empty_body, is_stub, io_calls) = if let Some(b) = body_node {
                    let btxt = node_text(b, bytes);
                    let inner = btxt
                        .trim()
                        .trim_start_matches('{')
                        .trim_end_matches('}')
                        .trim();
                    let empty = inner.is_empty()
                        || inner
                            .lines()
                            .all(|l| l.trim().is_empty() || l.trim().starts_with("//"));
                    let stub = inner.contains("UnsupportedOperationException")
                        || inner.contains("NotImplemented")
                        || (inner.contains("TODO") && inner.lines().count() <= 4);

                    let mut calls = Vec::new();
                    if matches!(mname.as_str(), "readImpl" | "writeImpl" | "writePlayerInfo") {
                        let base_line = b.start_position().row + 1;
                        for (idx, line) in btxt.lines().enumerate() {
                            let trimmed = line.trim();
                            if trimmed.starts_with("//") || trimmed.starts_with('*') {
                                continue;
                            }
                            for cap in IO_CALL_RE.captures_iter(line) {
                                calls.push(PacketIoCall {
                                    method: cap[1].to_string(),
                                    line: base_line + idx,
                                });
                            }
                        }
                    }
                    collect_comments_in_subtree(b, bytes, todos, syntax_errors);
                    (empty, stub, calls)
                } else {
                    (false, false, Vec::new())
                };

                methods.push(JavaMethodInfo {
                    name: mname,
                    start_line: child.start_position().row + 1,
                    end_line: child.end_position().row + 1,
                    is_empty_body,
                    is_stub,
                    io_calls,
                });
            }
            "line_comment" | "block_comment" => {
                let txt = node_text(child, bytes);
                let upper = txt.to_ascii_uppercase();
                if upper.contains("TODO") || upper.contains("FIXME") || upper.contains("HACK") {
                    todos.push(TodoMarker {
                        line: child.start_position().row + 1,
                        text: txt.trim().chars().take(160).collect(),
                    });
                }
            }
            _ => {
                collect_comments_in_subtree(child, bytes, todos, syntax_errors);
            }
        }
    }
}

fn collect_comments_in_subtree(
    node: Node<'_>,
    bytes: &[u8],
    todos: &mut Vec<TodoMarker>,
    syntax_errors: &mut usize,
) {
    if node.is_error() || node.is_missing() {
        *syntax_errors += 1;
    }
    if node.kind() == "line_comment" || node.kind() == "block_comment" {
        let txt = node_text(node, bytes);
        let upper = txt.to_ascii_uppercase();
        if upper.contains("TODO") || upper.contains("FIXME") || upper.contains("HACK") {
            todos.push(TodoMarker {
                line: node.start_position().row + 1,
                text: txt.trim().chars().take(160).collect(),
            });
        }
        return;
    }
    let mut cursor = node.walk();
    for ch in node.children(&mut cursor) {
        collect_comments_in_subtree(ch, bytes, todos, syntax_errors);
    }
}

fn node_text<'a>(node: Node<'_>, bytes: &'a [u8]) -> &'a str {
    std::str::from_utf8(&bytes[node.byte_range()]).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_java25_compact_main_record_and_packet_io() {
        let src = r#"
package com.aionemu.gameserver.network.aion.clientpackets;

import com.aionemu.gameserver.network.aion.AionClientPacket;

@AIName("sample")
public class CM_SAMPLE extends AionClientPacket {
    record Payload(int id, String name) {}

    static void main() {}

    @Override
    protected void readImpl() {
        int id = readD();
        String name = readS();
    }

    @Override
    protected void runImpl() {
        // TODO implement handler
    }
}
"#;
        let ast = parse_java_source("CM_SAMPLE.java", src).unwrap();
        assert_eq!(
            ast.package_name.as_deref(),
            Some("com.aionemu.gameserver.network.aion.clientpackets")
        );
        assert!(ast.uses_compact_main);
        assert_eq!(ast.syntax_error_count, 0);
        assert_eq!(ast.types.len(), 1);
        let read_m = ast.types[0]
            .methods
            .iter()
            .find(|m| m.name == "readImpl")
            .unwrap();
        assert_eq!(read_m.io_calls.len(), 2);
        assert_eq!(read_m.io_calls[0].method, "readD");
        assert_eq!(read_m.io_calls[1].method, "readS");
        let run_m = ast.types[0]
            .methods
            .iter()
            .find(|m| m.name == "runImpl")
            .unwrap();
        assert!(run_m.is_empty_body);
        assert!(!ast.todos.is_empty());
    }
}
