use crate::analyzer::MavenProjectInfo;
use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaticDataImportEntry {
    pub file: String,
    pub single_root_tag: bool,
    pub exists: bool,
    pub is_dir: bool,
    pub xml_file_count: usize,
    pub has_europe_variant: bool,
    pub has_xsd: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StaticDataInventory {
    pub root_xml_found: bool,
    pub total_xml_files: usize,
    pub total_xsd_files: usize,
    pub imports: Vec<StaticDataImportEntry>,
    pub missing_imports: Vec<String>,
    pub domain_file_counts: BTreeMap<String, usize>,
}

pub fn scan_static_data(emulator_root: &Path) -> StaticDataInventory {
    let sd_root = emulator_root.join("data").join("static_data");
    if !sd_root.is_dir() {
        return StaticDataInventory::default();
    }

    let mut total_xml_files = 0usize;
    let mut total_xsd_files = 0usize;
    let mut domain_file_counts: BTreeMap<String, usize> = BTreeMap::new();

    for entry in WalkDir::new(&sd_root).into_iter().flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        let ext = entry
            .path()
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext == "xml" {
            total_xml_files += 1;
            let rel = entry.path().strip_prefix(&sd_root).unwrap_or(entry.path());
            let domain = rel
                .components()
                .next()
                .map(|c| c.as_os_str().to_string_lossy().to_string())
                .unwrap_or_else(|| "root".to_string());
            *domain_file_counts.entry(domain).or_insert(0) += 1;
        } else if ext == "xsd" {
            total_xsd_files += 1;
        }
    }

    let root_xml = sd_root.join("static_data.xml");
    let mut imports = Vec::new();
    let mut missing_imports = Vec::new();
    let root_xml_found = root_xml.is_file();

    if root_xml_found {
        if let Ok(content) = std::fs::read_to_string(&root_xml) {
            let mut reader = Reader::from_str(&content);
            let mut buf = Vec::new();
            loop {
                match reader.read_event_into(&mut buf) {
                    Ok(Event::Empty(e)) | Ok(Event::Start(e)) => {
                        if e.name().as_ref().eq_ignore_ascii_case(b"import") {
                            let mut file = None;
                            let mut single_root_tag = false;
                            for attr in e.attributes().flatten() {
                                let k = String::from_utf8_lossy(attr.key.as_ref());
                                let v = attr.unescape_value().unwrap_or_default().into_owned();
                                if k == "file" {
                                    file = Some(v);
                                } else if k == "singleRootTag" {
                                    single_root_tag = v.eq_ignore_ascii_case("true");
                                }
                            }
                            if let Some(f) = file {
                                let target = sd_root.join(&f);
                                let exists = target.exists();
                                let is_dir = target.is_dir();
                                let xml_file_count = if is_dir {
                                    WalkDir::new(&target)
                                        .into_iter()
                                        .flatten()
                                        .filter(|x| {
                                            x.file_type().is_file()
                                                && x.path()
                                                    .extension()
                                                    .and_then(|ex| ex.to_str())
                                                    .map(|ex| ex.eq_ignore_ascii_case("xml"))
                                                    .unwrap_or(false)
                                        })
                                        .count()
                                } else if exists {
                                    1
                                } else {
                                    0
                                };
                                let has_europe_variant = if !is_dir && f.ends_with(".xml") {
                                    let eu = f.trim_end_matches(".xml").to_string() + "_europe.xml";
                                    sd_root.join(eu).is_file()
                                } else {
                                    false
                                };
                                let has_xsd = if !is_dir && f.ends_with(".xml") {
                                    let xsd = f.trim_end_matches(".xml").to_string() + ".xsd";
                                    sd_root.join(xsd).is_file()
                                } else {
                                    false
                                };
                                if !exists {
                                    missing_imports.push(f.clone());
                                }
                                imports.push(StaticDataImportEntry {
                                    file: f,
                                    single_root_tag,
                                    exists,
                                    is_dir,
                                    xml_file_count,
                                    has_europe_variant,
                                    has_xsd,
                                });
                            }
                        }
                    }
                    Ok(Event::Eof) | Err(_) => break,
                    _ => {}
                }
                buf.clear();
            }
        }
    }

    StaticDataInventory {
        root_xml_found,
        total_xml_files,
        total_xsd_files,
        imports,
        missing_imports,
        domain_file_counts,
    }
}

pub fn parse_maven_pom(emulator_root: &Path) -> MavenProjectInfo {
    let mut info = MavenProjectInfo::default();
    let pom_path = emulator_root.join("pom.xml");
    let parent_pom = emulator_root.parent().map(|p| p.join("pom.xml"));

    if let Some(ref pp) = parent_pom {
        if pp.is_file() {
            if let Ok(txt) = std::fs::read_to_string(pp) {
                extract_pom_fields(&txt, &mut info, true);
            }
        }
    }
    if pom_path.is_file() {
        info.pom_found = true;
        if let Ok(txt) = std::fs::read_to_string(&pom_path) {
            extract_pom_fields(&txt, &mut info, false);
        }
    }
    info
}

fn extract_pom_fields(xml: &str, info: &mut MavenProjectInfo, is_parent: bool) {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    let mut cur_dep_group = String::new();
    let mut cur_dep_art = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if tag == "dependency" {
                    cur_dep_group.clear();
                    cur_dep_art.clear();
                }
                stack.push(tag);
            }
            Ok(Event::Text(e)) => {
                let val = e.unescape().unwrap_or_default().trim().to_string();
                if val.is_empty() {
                    continue;
                }
                let path = stack.join("/");
                match path.as_str() {
                    "project/groupId" if !is_parent || info.group_id.is_empty() => {
                        info.group_id = val;
                    }
                    "project/artifactId" if !is_parent => {
                        info.artifact_id = val;
                    }
                    "project/version" if !is_parent || info.version.is_empty() => {
                        info.version = val;
                    }
                    "project/parent/version" if info.version.is_empty() => {
                        info.version = val;
                    }
                    "project/properties/maven.compiler.release" => {
                        info.java_release = val;
                    }
                    "project/build/finalName" if !is_parent => {
                        info.final_name = val;
                    }
                    "project/dependencies/dependency/groupId" => {
                        cur_dep_group = val;
                    }
                    "project/dependencies/dependency/artifactId" => {
                        cur_dep_art = val;
                    }
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if tag == "dependency" && !cur_dep_group.is_empty() && !cur_dep_art.is_empty() {
                    let coord = format!("{cur_dep_group}:{cur_dep_art}");
                    if !info.dependencies.contains(&coord) {
                        info.dependencies.push(coord);
                    }
                }
                stack.pop();
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
}
