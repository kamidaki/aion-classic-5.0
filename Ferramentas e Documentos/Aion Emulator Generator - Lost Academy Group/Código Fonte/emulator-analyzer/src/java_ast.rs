use eg_core::{EgError, EgResult};
use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use tree_sitter::{Node, Parser};

static IO_CALL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"\b(read(?:UC|UH|DF|C|H|D|Q|F|S|B)|write(?:DF|Appearance|DyeInfo|NameId|C|H|D|Q|F|S|B))\s*\(([^)]*)\)",
    )
    .expect("valid regex")
});

static SERVICE_CALL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b([A-Z][A-Za-z0-9_]*(?:Service|Controller|DAO|Manager|Engine|Handler))(?:\.getInstance\(\))?\.([a-zA-Z0-9_]+)\s*\(")
        .expect("valid regex")
});

static LOCAL_VAR_DECL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b([A-Z][A-Za-z0-9_]*)\s+([a-z][A-Za-z0-9_]*)\s*=\s*")
        .expect("valid regex")
});

static NEW_PACKET_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\bnew\s+((?:SM|S)_[A-Za-z0-9_]+)\s*\(").expect("valid regex")
});

static SUPER_OPCODE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\bsuper\s*\(\s*(0x[0-9a-fA-F]+|\d+|[A-Z][A-Za-z0-9_.]*)\s*\)")
        .expect("valid regex")
});

static VALIDATION_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\bif\s*\(([^)]{3,100})\)").expect("valid regex")
});

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketIoCall {
    pub method: String,
    pub line: usize,
    #[serde(default)]
    pub field_hint: String,
    #[serde(default)]
    pub conditional: bool,
    #[serde(default)]
    pub inside_loop: bool,
    #[serde(default)]
    pub fixed_arg: Option<usize>,
}

impl PacketIoCall {
    /// Returns `(min_bytes, max_bytes)` for this single IO call (`None` max = variable/unbounded).
    pub fn byte_bounds(&self) -> (usize, Option<usize>) {
        let base: (usize, Option<usize>) = match self.method.as_str() {
            "readC" | "readUC" | "writeC" => (1, Some(1)),
            "readH" | "readUH" | "writeH" => (2, Some(2)),
            "readD" | "readF" | "writeD" | "writeF" | "writeDyeInfo" => (4, Some(4)),
            "readQ" | "readDF" | "writeQ" | "writeDF" | "writeNameId" => (8, Some(8)),
            "writeAppearance" => (67, Some(67)),
            "readS" | "writeS" => {
                if let Some(fixed_chars) = self.fixed_arg {
                    let b = fixed_chars.saturating_mul(2).saturating_add(2);
                    (b, Some(b))
                } else {
                    (2, None) // UTF-16LE null terminator minimum 2 bytes
                }
            }
            "readB" | "writeB" => {
                if let Some(n) = self.fixed_arg {
                    (n, Some(n))
                } else {
                    (0, None)
                }
            }
            _ => (0, None),
        };
        if self.inside_loop {
            (0, None)
        } else if self.conditional {
            (0, base.1)
        } else {
            base
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaMethodInfo {
    pub name: String,
    pub start_line: usize,
    pub end_line: usize,
    pub is_empty_body: bool,
    pub is_stub: bool,
    #[serde(default)]
    pub is_abstract: bool,
    #[serde(default)]
    pub is_static: bool,
    #[serde(default)]
    pub is_override: bool,
    pub io_calls: Vec<PacketIoCall>,
    #[serde(default)]
    pub delegates_io_helper: bool,
    #[serde(default)]
    pub services_called: Vec<String>,
    #[serde(default)]
    pub sent_packets: Vec<String>,
    #[serde(default)]
    pub validations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaTypeInfo {
    pub kind: String, // class | interface | enum | record | annotation
    pub name: String,
    /// Relative qualified name inside the package (e.g. `Outer.Inner`)
    #[serde(default)]
    pub qualified_in_package: String,
    pub superclass: Option<String>,
    #[serde(default)]
    pub interfaces: Vec<String>,
    #[serde(default)]
    pub is_abstract: bool,
    pub annotations: Vec<String>,
    pub start_line: usize,
    pub methods: Vec<JavaMethodInfo>,
    #[serde(default)]
    pub static_int_constants: BTreeMap<String, i64>,
    #[serde(default)]
    pub static_members: Vec<String>,
    #[serde(default)]
    pub enum_constants: Vec<String>,
    #[serde(default)]
    pub super_opcode_arg: Option<String>,
    #[serde(default)]
    pub sent_packets_all: Vec<String>,
    #[serde(default)]
    pub doc_summary: String,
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
    #[serde(default)]
    pub static_imports: Vec<String>,
    pub types: Vec<JavaTypeInfo>,
    pub todos: Vec<TodoMarker>,
    pub syntax_error_count: usize,
    pub line_count: usize,
    pub uses_compact_main: bool,
    #[serde(default)]
    pub uses_jep513_flexible_constructor: bool,
}

/// Parses a Java 25 source file using `tree-sitter-java` AST with:
/// - Full `@interface`, `record`, `enum`, nested types, `abstract` modifiers, multi-declarator constants
/// - Narrow JEP 513 flexible constructor verification (never hides real syntax errors)
/// - Control-flow-aware packet IO extraction and 1-hop service/packet flow extraction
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
    let mut static_imports = Vec::new();
    let mut types = Vec::new();
    let mut todos = Vec::new();
    let mut syntax_error_count = 0usize;
    let mut uses_compact_main = false;

    walk_top_level(
        root,
        bytes,
        &mut package_name,
        &mut imports,
        &mut static_imports,
        &mut types,
        &mut todos,
        &mut syntax_error_count,
        &mut uses_compact_main,
    );

    // Narrow JEP 513 flexible constructor check (EGM P1-2):
    // Only discount syntax errors if hoisting `super(...)`/`this(...)` to the top of constructors
    // makes tree-sitter-java reparse the file with ZERO errors!
    let mut uses_jep513_flexible_constructor = false;
    if syntax_error_count > 0 {
        if let Some(normalized) = try_hoist_jep513_constructors(source) {
            if let Some(reparse_tree) = parser.parse(&normalized, None) {
                if !reparse_tree.root_node().has_error() {
                    syntax_error_count = 0;
                    uses_jep513_flexible_constructor = true;
                }
            }
        }
    }

    Ok(JavaFileAst {
        relative_path: relative_path.to_string(),
        package_name,
        imports,
        static_imports,
        types,
        todos,
        syntax_error_count,
        line_count: source.lines().count(),
        uses_compact_main,
        uses_jep513_flexible_constructor,
    })
}

/// Narrow JEP 513 rewriter used strictly to verify whether syntax errors stem solely from
/// Java 25 flexible constructor bodies (`prologue; super(...);`).
fn try_hoist_jep513_constructors(source: &str) -> Option<String> {
    if !source.contains("super(") && !source.contains("this(") {
        return None;
    }
    let lines: Vec<&str> = source.lines().collect();
    let mut out: Vec<String> = lines.iter().map(|s| (*s).to_string()).collect();
    let mut modified = false;

    for i in 0..lines.len() {
        let t = lines[i].trim();
        if (t.starts_with("super(") || t.starts_with("this(")) && t.ends_with(");") {
            // Look backwards up to 15 lines for an opening constructor brace `{`
            let mut brace_line = None;
            for j in (i.saturating_sub(15)..i).rev() {
                let lt = lines[j].trim();
                if lt.ends_with('{') && !lt.starts_with("if") && !lt.starts_with("for") && !lt.starts_with("while") && !lt.starts_with("try") && !lt.starts_with("catch") {
                    brace_line = Some(j);
                    break;
                }
            }
            if let Some(bl) = brace_line {
                if i > bl + 1 {
                    let call_line = out.remove(i);
                    out.insert(bl + 1, call_line);
                    modified = true;
                }
            }
        }
    }
    if modified {
        Some(out.join("\n"))
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
fn walk_top_level(
    node: Node<'_>,
    bytes: &[u8],
    package_name: &mut Option<String>,
    imports: &mut Vec<String>,
    static_imports: &mut Vec<String>,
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
            let txt = node_text(node, bytes).trim();
            let rest = txt.trim_start_matches("import").trim();
            let is_static = rest.starts_with("static ") || rest.starts_with("static\t");
            let cleaned = rest
                .trim_start_matches("static")
                .trim_end_matches(';')
                .trim()
                .to_string();
            if !cleaned.is_empty() {
                if is_static {
                    static_imports.push(cleaned);
                } else {
                    imports.push(cleaned);
                }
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
        | "record_declaration"
        | "annotation_type_declaration" => {
            extract_type_recursive(
                node,
                bytes,
                None,
                types,
                todos,
                syntax_errors,
                uses_compact_main,
            );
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
            static_imports,
            types,
            todos,
            syntax_errors,
            uses_compact_main,
        );
    }
}

fn extract_type_recursive(
    node: Node<'_>,
    bytes: &[u8],
    parent_qual: Option<&str>,
    out_types: &mut Vec<JavaTypeInfo>,
    todos: &mut Vec<TodoMarker>,
    syntax_errors: &mut usize,
    uses_compact_main: &mut bool,
) {
    let kind = match node.kind() {
        "class_declaration" => "class",
        "interface_declaration" => "interface",
        "enum_declaration" => "enum",
        "record_declaration" => "record",
        "annotation_type_declaration" => "annotation",
        _ => "type",
    }
    .to_string();

    let Some(name) = node
        .child_by_field_name("name")
        .map(|n| node_text(n, bytes).to_string())
    else {
        return;
    };

    let qualified_in_package = match parent_qual {
        Some(p) => format!("{p}.{name}"),
        None => name.clone(),
    };

    let superclass = node
        .child_by_field_name("superclass")
        .map(|n| {
            node_text(n, bytes)
                .trim()
                .trim_start_matches("extends")
                .trim()
                .split('<')
                .next()
                .unwrap_or("")
                .trim()
                .to_string()
        })
        .filter(|s| !s.is_empty());

    let mut interfaces = Vec::new();
    if let Some(ifaces) = node.child_by_field_name("interfaces") {
        let raw = node_text(ifaces, bytes)
            .trim()
            .trim_start_matches("implements")
            .trim();
        for part in raw.split(',') {
            let clean = part.trim().split('<').next().unwrap_or("").trim();
            if !clean.is_empty() {
                interfaces.push(clean.to_string());
            }
        }
    }

    let mut annotations = Vec::new();
    let mut is_abstract = kind == "interface" || kind == "annotation";
    let mut methods = Vec::new();
    let mut static_int_constants = BTreeMap::new();
    let mut static_members = Vec::new();
    let mut enum_constants = Vec::new();
    let mut super_opcode_arg = None;
    let mut sent_packets_all = Vec::new();
    let mut nested_nodes = Vec::new();

    // Capture any immediate preceding doc comment for context
    let doc_summary = node
        .prev_sibling()
        .filter(|s| s.kind() == "block_comment" || s.kind() == "line_comment")
        .map(|s| {
            node_text(s, bytes)
                .lines()
                .map(|l| l.trim().trim_start_matches("/**").trim_start_matches("/*").trim_end_matches("*/").trim_start_matches('*').trim_start_matches("//").trim())
                .filter(|l| !l.is_empty() && !l.starts_with('@'))
                .take(3)
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(240)
                .collect::<String>()
        })
        .unwrap_or_default();

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "modifiers" {
            let mtxt = node_text(child, bytes);
            if mtxt.split_whitespace().any(|w| w == "abstract") {
                is_abstract = true;
            }
            let mut mcur = child.walk();
            for m in child.children(&mut mcur) {
                if m.kind() == "annotation" || m.kind() == "marker_annotation" {
                    annotations.push(node_text(m, bytes).trim().to_string());
                }
            }
        } else if matches!(
            child.kind(),
            "class_body"
                | "interface_body"
                | "enum_body"
                | "record_declaration_body"
                | "annotation_type_body"
        ) {
            extract_body_members(
                child,
                bytes,
                &mut methods,
                &mut static_int_constants,
                &mut static_members,
                &mut enum_constants,
                &mut super_opcode_arg,
                &mut sent_packets_all,
                &mut nested_nodes,
                todos,
                syntax_errors,
                uses_compact_main,
            );
        }
    }

    sent_packets_all.sort();
    sent_packets_all.dedup();

    out_types.push(JavaTypeInfo {
        kind,
        name,
        qualified_in_package: qualified_in_package.clone(),
        superclass,
        interfaces,
        is_abstract,
        annotations,
        start_line: node.start_position().row + 1,
        methods,
        static_int_constants,
        static_members,
        enum_constants,
        super_opcode_arg,
        sent_packets_all,
        doc_summary,
    });

    // Recurse into nested classes/interfaces/enums/records/annotations
    for nested in nested_nodes {
        extract_type_recursive(
            nested,
            bytes,
            Some(&qualified_in_package),
            out_types,
            todos,
            syntax_errors,
            uses_compact_main,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn extract_body_members<'a>(
    body: Node<'a>,
    bytes: &[u8],
    methods: &mut Vec<JavaMethodInfo>,
    static_int_constants: &mut BTreeMap<String, i64>,
    static_members: &mut Vec<String>,
    enum_constants: &mut Vec<String>,
    super_opcode_arg: &mut Option<String>,
    sent_packets_all: &mut Vec<String>,
    nested_nodes: &mut Vec<Node<'a>>,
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
            "class_declaration"
            | "interface_declaration"
            | "enum_declaration"
            | "record_declaration"
            | "annotation_type_declaration" => {
                nested_nodes.push(child);
            }
            "enum_body_declarations" => {
                extract_body_members(
                    child,
                    bytes,
                    methods,
                    static_int_constants,
                    static_members,
                    enum_constants,
                    super_opcode_arg,
                    sent_packets_all,
                    nested_nodes,
                    todos,
                    syntax_errors,
                    uses_compact_main,
                );
            }
            "enum_constant" => {
                if let Some(n) = child.child_by_field_name("name") {
                    let cname = node_text(n, bytes).trim().to_string();
                    if !cname.is_empty() {
                        enum_constants.push(cname.clone());
                        static_members.push(cname);
                    }
                }
            }
            "field_declaration" | "constant_declaration" => {
                let raw = node_text(child, bytes);
                let is_static = child.kind() == "constant_declaration"
                    || raw.contains("static ")
                    || raw.contains("static\t");
                let is_int_like = raw.contains("int ") || raw.contains("short ") || raw.contains("byte ");
                // Iterate ALL comma-separated variable_declarator children (EGM R1: CM_USER_CLASSIC_HAIRSTYLE.java:22)
                let mut fcur = child.walk();
                for fc in child.children(&mut fcur) {
                    if fc.kind() == "variable_declarator" {
                        if let Some(name_node) = fc.child_by_field_name("name") {
                            let fname = node_text(name_node, bytes).trim().to_string();
                            if !fname.is_empty() && is_static {
                                static_members.push(fname.clone());
                                if is_int_like {
                                    if let Some(val_node) = fc.child_by_field_name("value") {
                                        let vtxt = node_text(val_node, bytes).trim();
                                        if let Some(parsed) = parse_java_int_literal(vtxt) {
                                            static_int_constants.insert(fname, parsed);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            "constructor_declaration" => {
                if let Some(b) = child.child_by_field_name("body") {
                    let btxt = node_text(b, bytes);
                    if super_opcode_arg.is_none() {
                        if let Some(cap) = SUPER_OPCODE_RE.captures(btxt) {
                            *super_opcode_arg = Some(cap[1].to_string());
                        }
                    }
                    for cap in NEW_PACKET_RE.captures_iter(btxt) {
                        sent_packets_all.push(cap[1].to_string());
                    }
                    collect_comments_in_subtree(b, bytes, todos, syntax_errors);
                }
            }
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

                let mut is_abstract = false;
                let mut is_static = false;
                let mut is_override = false;
                let mut mcur = child.walk();
                for mc in child.children(&mut mcur) {
                    if mc.kind() == "modifiers" {
                        let mt = node_text(mc, bytes);
                        if mt.split_whitespace().any(|w| w == "abstract") {
                            is_abstract = true;
                        }
                        if mt.split_whitespace().any(|w| w == "static") {
                            is_static = true;
                        }
                        if mt.contains("@Override") {
                            is_override = true;
                        }
                    }
                }
                if is_static {
                    static_members.push(mname.clone());
                }

                let body_node = child.child_by_field_name("body");
                let (
                    is_empty_body,
                    is_stub,
                    io_calls,
                    delegates_io_helper,
                    services_called,
                    sent_packets,
                    validations,
                ) = if let Some(b) = body_node {
                    let btxt = node_text(b, bytes);
                    let inner = btxt
                        .trim()
                        .trim_start_matches('{')
                        .trim_end_matches('}')
                        .trim();
                    let empty = !is_abstract
                        && (inner.is_empty()
                            || inner
                                .lines()
                                .all(|l| l.trim().is_empty() || l.trim().starts_with("//")));
                    let stub = inner.contains("UnsupportedOperationException")
                        || inner.contains("NotImplemented")
                        || (inner.contains("TODO") && inner.lines().count() <= 4);

                    let mut calls = Vec::new();
                    let mut delegates_io = false;
                    if matches!(
                        mname.as_str(),
                        "readImpl" | "writeImpl" | "writePlayerInfo" | "writeItemInfo"
                    ) {
                        extract_packet_io_ast(b, bytes, false, false, &mut calls, &mut delegates_io);
                    }

                    // 1-hop local variable type map + service calls + sent SM_* packets
                    let mut local_types: HashMap<String, String> = HashMap::new();
                    for cap in LOCAL_VAR_DECL_RE.captures_iter(btxt) {
                        local_types.insert(cap[2].to_string(), cap[1].to_string());
                    }

                    let mut services = Vec::new();
                    for cap in SERVICE_CALL_RE.captures_iter(btxt) {
                        let sig = format!("{}.{}()", &cap[1], &cap[2]);
                        if !services.contains(&sig) {
                            services.push(sig);
                        }
                    }
                    // Also check 1-hop calls on local Service/Controller variables
                    for (var, ty) in &local_types {
                        if ty.ends_with("Service")
                            || ty.ends_with("Controller")
                            || ty.ends_with("DAO")
                            || ty.ends_with("Manager")
                        {
                            let pat = format!("{var}.");
                            if let Some(pos) = btxt.find(&pat) {
                                let after = &btxt[pos + pat.len()..];
                                let meth: String = after
                                    .chars()
                                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                                    .collect();
                                if !meth.is_empty() {
                                    let sig = format!("{ty}.{meth}()");
                                    if !services.contains(&sig) {
                                        services.push(sig);
                                    }
                                }
                            }
                        }
                    }

                    let mut sent = Vec::new();
                    for cap in NEW_PACKET_RE.captures_iter(btxt) {
                        let pkt = cap[1].to_string();
                        if !sent.contains(&pkt) {
                            sent.push(pkt.clone());
                        }
                        sent_packets_all.push(pkt);
                    }

                    let mut vals = Vec::new();
                    if matches!(mname.as_str(), "runImpl" | "writeImpl") {
                        for cap in VALIDATION_RE.captures_iter(btxt).take(8) {
                            let cond = cap[1].split_whitespace().collect::<Vec<_>>().join(" ");
                            if !cond.is_empty() && !vals.contains(&cond) {
                                vals.push(cond);
                            }
                        }
                    }

                    collect_comments_in_subtree(b, bytes, todos, syntax_errors);
                    (empty, stub, calls, delegates_io, services, sent, vals)
                } else {
                    (false, false, Vec::new(), false, Vec::new(), Vec::new(), Vec::new())
                };

                methods.push(JavaMethodInfo {
                    name: mname,
                    start_line: child.start_position().row + 1,
                    end_line: child.end_position().row + 1,
                    is_empty_body,
                    is_stub,
                    is_abstract,
                    is_static,
                    is_override,
                    io_calls,
                    delegates_io_helper,
                    services_called,
                    sent_packets,
                    validations,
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

/// Control-flow-sensitive AST walk for `readImpl` / `writeImpl` extracting packet field IO calls
/// with `conditional`, `inside_loop`, field assignment hint, and helper delegation flags.
fn extract_packet_io_ast(
    node: Node<'_>,
    bytes: &[u8],
    in_cond: bool,
    in_loop: bool,
    out: &mut Vec<PacketIoCall>,
    delegates_helper: &mut bool,
) {
    let kind = node.kind();
    let next_cond = in_cond
        || matches!(
            kind,
            "if_statement" | "switch_expression" | "switch_statement" | "ternary_expression"
        );
    let next_loop = in_loop
        || matches!(
            kind,
            "for_statement" | "enhanced_for_statement" | "while_statement" | "do_statement"
        );

    if kind == "method_invocation" {
        let txt = node_text(node, bytes);
        if txt.starts_with("super.read") || txt.starts_with("super.write") || txt.contains("InfoBlob") || txt.contains("writeBuffer") {
            *delegates_helper = true;
        }
        if let Some(cap) = IO_CALL_RE.captures(txt) {
            let method = cap[1].to_string();
            let args_raw = cap[2].trim();
            let fixed_arg = extract_fixed_numeric_arg(&method, args_raw);

            // Try to infer field/variable name from parent assignment or argument
            let field_hint = infer_io_field_hint(node, bytes, &method, args_raw);

            out.push(PacketIoCall {
                method,
                line: node.start_position().row + 1,
                field_hint,
                conditional: next_cond,
                inside_loop: next_loop,
                fixed_arg,
            });
            return;
        }
    }

    let mut cursor = node.walk();
    for ch in node.children(&mut cursor) {
        extract_packet_io_ast(ch, bytes, next_cond, next_loop, out, delegates_helper);
    }
}

fn extract_fixed_numeric_arg(method: &str, args_raw: &str) -> Option<usize> {
    if args_raw.is_empty() {
        return None;
    }
    if method == "readB" || method == "readS" {
        return parse_java_int_literal(args_raw).and_then(|v| usize::try_from(v).ok());
    }
    if method == "writeS" {
        // writeS(text, fixedLen)
        let parts: Vec<&str> = args_raw.split(',').collect();
        if parts.len() == 2 {
            return parse_java_int_literal(parts[1].trim()).and_then(|v| usize::try_from(v).ok());
        }
    }
    None
}

fn infer_io_field_hint(node: Node<'_>, bytes: &[u8], method: &str, args_raw: &str) -> String {
    if method.starts_with("write") && !args_raw.is_empty() {
        return args_raw.chars().take(48).collect();
    }
    if let Some(parent) = node.parent() {
        let ptxt = node_text(parent, bytes);
        if let Some((lhs, _)) = ptxt.split_once('=') {
            let cleaned = lhs
                .trim()
                .split_whitespace()
                .last()
                .unwrap_or("")
                .trim_start_matches("this.")
                .to_string();
            if !cleaned.is_empty() {
                return cleaned;
            }
        }
    }
    String::new()
}

pub fn parse_java_int_literal(raw: &str) -> Option<i64> {
    let clean = raw
        .trim()
        .trim_end_matches(['L', 'l'])
        .replace('_', "");
    if let Some(hex) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
        i64::from_str_radix(hex, 16).ok()
    } else if let Some(neg_hex) = clean.strip_prefix("-0x").or_else(|| clean.strip_prefix("-0X")) {
        i64::from_str_radix(neg_hex, 16).ok().map(|v| -v)
    } else {
        clean.parse::<i64>().ok()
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
    fn parses_java25_compact_main_record_annotations_constants_and_jep513() {
        let src = r#"
package com.aionemu.gameserver.network.aion.clientpackets;

import static com.aionemu.gameserver.model.DialogAction.SETPRO1;
import com.aionemu.gameserver.network.aion.AionClientPacket;

public @interface AIName { String value(); }

public class CM_SAMPLE extends AionClientPacket {
    public static final int REGISTER = 0x194, DELETE = 0x195, CHANGE = 0x199;
    record Payload(int id, String name) {}
    public enum Mode { FAST, SLOW }

    public CM_SAMPLE(int opcode) {
        if (opcode < 0)
            throw new IllegalArgumentException();
        super(opcode);
    }

    static void main() {}

    @Override
    protected void readImpl() {
        int id = readD();
        String name = readS();
    }

    @Override
    protected void runImpl() {
        PlayerService svc = PlayerService.getInstance();
        svc.applyItem(id);
        sendPacket(new SM_SYSTEM_MESSAGE(100));
    }
}
"#;
        let ast = parse_java_source("CM_SAMPLE.java", src).unwrap();
        assert_eq!(ast.syntax_error_count, 0, "JEP 513 flexible constructor must not report false syntax error");
        assert!(ast.uses_jep513_flexible_constructor);
        assert!(ast.uses_compact_main);
        assert_eq!(ast.static_imports, vec!["com.aionemu.gameserver.model.DialogAction.SETPRO1"]);

        // Annotation @interface, outer class, nested record, nested enum = 4 types
        assert!(ast.types.iter().any(|t| t.kind == "annotation" && t.name == "AIName"));
        assert!(ast.types.iter().any(|t| t.kind == "enum" && t.qualified_in_package == "CM_SAMPLE.Mode" && t.enum_constants.contains(&"FAST".to_string())));

        let sample = ast.types.iter().find(|t| t.name == "CM_SAMPLE").unwrap();
        assert_eq!(sample.static_int_constants.get("REGISTER"), Some(&0x194));
        assert_eq!(sample.static_int_constants.get("DELETE"), Some(&0x195));
        assert_eq!(sample.static_int_constants.get("CHANGE"), Some(&0x199));

        let read_m = sample.methods.iter().find(|m| m.name == "readImpl").unwrap();
        assert_eq!(read_m.io_calls.len(), 2);
        assert_eq!(read_m.io_calls[0].field_hint, "id");

        let run_m = sample.methods.iter().find(|m| m.name == "runImpl").unwrap();
        assert!(run_m.services_called.iter().any(|s| s.contains("PlayerService")));
        assert!(run_m.sent_packets.contains(&"SM_SYSTEM_MESSAGE".to_string()));
    }
}
