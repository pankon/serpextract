use log::{error, info};
use regex::Regex;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
};
use tracing_subscriber::Layer;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use walkdir::WalkDir;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Field {
    name: String,
    rust_type: String,
}

#[derive(Debug, Default)]
struct Interface {
    fields: Vec<Field>,
    includes: Vec<(String, PathBuf)>,
    defined_in: Vec<PathBuf>,
}

#[derive(Debug, Default)]
struct Mixin {
    fields: Vec<Field>,
    defined_in: Vec<PathBuf>,
}

#[derive(Debug, Default)]
struct FileModel {
    interfaces: Vec<(String, Interface)>,
    mixins: Vec<(String, Mixin)>,
    includes: Vec<(String, String, PathBuf)>,
}

#[derive(Debug, Default)]
struct Program {
    interfaces: BTreeMap<String, Interface>,
    mixins: BTreeMap<String, Mixin>,
    pending_includes: Vec<(String, String, PathBuf)>,
}

pub fn setup_tracing() {
    tracing_subscriber::registry()
        .with(
            // stdout layer, to view everything in the console
            tracing_subscriber::fmt::layer()
                .compact()
                .with_ansi(true)
                .with_filter(LevelFilter::INFO),
        )
        .init();
}

fn main() -> Result<(), String> {
    setup_tracing();
    let mut args = env::args_os().skip(1);

    let input_dir = PathBuf::from(
        args.next()
            .ok_or_else(|| "usage: webidl-to-rust INPUT_DIRECTORY OUTPUT.rs".to_owned())?,
    );

    let output_path = PathBuf::from(
        args.next()
            .ok_or_else(|| "usage: webidl-to-rust INPUT_DIRECTORY OUTPUT.rs".to_owned())?,
    );

    if args.next().is_some() {
        return Err("usage: webidl-to-rust INPUT_DIRECTORY OUTPUT.rs".to_owned());
    }

    let generated = convert_directory(&input_dir)?;
    fs::write(&output_path, generated)
        .map_err(|e| format!("could not write {}: {e}", output_path.display()))?;

    eprintln!("Generated {}", output_path.display());
    Ok(())
}

fn convert_directory(input_dir: &Path) -> Result<String, String> {
    let mut paths = Vec::new();

    for entry in WalkDir::new(input_dir) {
        let entry = entry.map_err(|e| format!("directory scan failed: {e}"))?;

        if entry.file_type().is_file()
            && entry
                .path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("idl"))
        {
            paths.push(entry.into_path());
        }
    }

    paths.sort();

    if paths.is_empty() {
        return Err(format!("no .idl files found under {}", input_dir.display()));
    }

    let mut program = Program::default();

    // Parse each source file separately. Merge only the extracted model.
    for path in paths {
        let source = fs::read_to_string(&path)
            .map_err(|e| format!("could not read {}: {e}", path.display()))?;

        info!("parsing: {:?}", path);
        let file_model = parse_one_file(&path, &source);
        match file_model {
            Ok(file_model) => {
                program.merge_file(file_model)?;
            }
            Err(e) => {
                error!("{}", e);
            }
        }
        info!("done: {:?}", path);
    }

    program.resolve_includes()?;
    Ok(program.generate_rust())
}

fn parse_one_file(path: &Path, source: &str) -> Result<FileModel, String> {
    // Validate each file with weedle before extracting the supported subset.
    weedle::parse(source).map_err(|e| format!("{}: invalid WebIDL: {e:?}", path.display()))?;

    // Remove comments so comment text cannot be mistaken for declarations.
    let line_comments = Regex::new(r"(?m)//[^\n]*").unwrap();
    let source = line_comments.replace_all(source, "");
    let block_comments = Regex::new(r"(?s)/\*.*?\*/").unwrap();
    let source = block_comments.replace_all(&source, "");

    let declaration_re = Regex::new(
        r"(?s)(?:\[[^\]]*\]\s*)?interface\s+(?:(mixin)\s+)?([A-Za-z_]\w*)\s*\{(.*?)\}\s*;",
    )
    .unwrap();

    let attribute_re = Regex::new(
        r"(?s)(?:\[[^\]]*\]\s*)?(?:readonly\s+)?attribute\s+([A-Za-z_][\w ]*?)\s+([A-Za-z_]\w*)\s*;",
    )
        .unwrap();

    let includes_re = Regex::new(r"\b([A-Za-z_]\w*)\s+includes\s+([A-Za-z_]\w*)\s*;").unwrap();

    let mut model = FileModel::default();

    for capture in declaration_re.captures_iter(&source) {
        let is_mixin = capture.get(1).is_some();
        let name = capture[2].to_owned();
        let body = &capture[3];
        let fields = parse_attributes(body, &attribute_re, path)?;

        if is_mixin {
            model.mixins.push((
                name,
                Mixin {
                    fields,
                    defined_in: vec![path.to_path_buf()],
                },
            ));
        } else {
            model.interfaces.push((
                name,
                Interface {
                    fields,
                    includes: Vec::new(),
                    defined_in: vec![path.to_path_buf()],
                },
            ));
        }
    }

    for capture in includes_re.captures_iter(&source) {
        model.includes.push((
            capture[1].to_owned(),
            capture[2].to_owned(),
            path.to_path_buf(),
        ));
    }

    Ok(model)
}

fn parse_attributes(body: &str, attribute_re: &Regex, path: &Path) -> Result<Vec<Field>, String> {
    let mut fields = Vec::new();

    for capture in attribute_re.captures_iter(body) {
        let webidl_type = capture[1].trim();
        let name = to_snake_case(&capture[2]);
        let rust_type = rust_type(webidl_type).ok_or_else(|| {
            format!(
                "{}: unsupported attribute type `{webidl_type}` on `{}`",
                path.display(),
                &capture[2]
            )
        })?;

        add_field(&mut fields, Field { name, rust_type }, path)?;
    }

    Ok(fields)
}

impl Program {
    fn merge_file(&mut self, file: FileModel) -> Result<(), String> {
        for (name, incoming) in file.interfaces {
            match self.interfaces.get_mut(&name) {
                Some(existing) => {
                    // Combine members from repeated declarations.
                    for field in incoming.fields {
                        add_field(&mut existing.fields, field, &incoming.defined_in[0])?;
                    }
                    existing.defined_in.extend(incoming.defined_in);
                }
                None => {
                    self.interfaces.insert(name, incoming);
                }
            }
        }

        for (name, incoming) in file.mixins {
            match self.mixins.get_mut(&name) {
                Some(existing) => {
                    for field in incoming.fields {
                        add_field(&mut existing.fields, field, &incoming.defined_in[0])?;
                    }
                    existing.defined_in.extend(incoming.defined_in);
                }
                None => {
                    self.mixins.insert(name, incoming);
                }
            }
        }

        // Save these until all files have been parsed: the target interface and
        // included mixin may be declared in different files.
        self.pending_includes.extend(file.includes);
        Ok(())
    }

    fn resolve_includes(&mut self) -> Result<(), String> {
        for (interface_name, mixin_name, source) in &self.pending_includes {
            if !self.interfaces.contains_key(interface_name) {
                error!(
                    "{}: includes statement refers to unknown interface `{interface_name}`",
                    source.display()
                );
                continue;
            }

            if !self.mixins.contains_key(mixin_name) {
                error!(
                    "{}: interface `{interface_name}` includes missing mixin `{mixin_name}`",
                    source.display()
                );
                continue;
            }

            let interface = self.interfaces.get_mut(interface_name).unwrap();
            interface
                .includes
                .push((mixin_name.clone(), source.clone()));
        }

        for interface in self.interfaces.values_mut() {
            let mut applied = BTreeSet::new();

            for (mixin_name, include_source) in &interface.includes {
                if !applied.insert(mixin_name.clone()) {
                    continue;
                }

                let mixin = self.mixins.get(mixin_name);
                if mixin.is_none() {
                    error!("{}: missing mixin `{mixin_name}`", include_source.display());
                    continue;
                }
                let mixin = mixin.unwrap();

                for field in &mixin.fields {
                    add_field(
                        &mut interface.fields,
                        field.clone(),
                        mixin
                            .defined_in
                            .first()
                            .map_or(Path::new("<unknown>"), PathBuf::as_path),
                    )?;
                }
            }
        }

        Ok(())
    }

    fn generate_rust(&self) -> String {
        let mut output = String::from("// Generated from WebIDL. Do not edit.\n\n");

        for (name, interface) in &self.interfaces {
            output.push_str("#[derive(Debug, Clone, Default)]\n");
            output.push_str(&format!("pub struct {name} {{\n"));

            for field in &interface.fields {
                output.push_str(&format!("    pub {}: {},\n", field.name, field.rust_type));
            }

            output.push_str("}\n\n");
        }

        output
    }
}

fn add_field(fields: &mut Vec<Field>, incoming: Field, source: &Path) -> Result<(), String> {
    if let Some(existing) = fields.iter().find(|field| field.name == incoming.name) {
        if existing.rust_type != incoming.rust_type {
            return Err(format!(
                "{}: conflicting types for field `{}`: `{}` versus `{}`",
                source.display(),
                incoming.name,
                existing.rust_type,
                incoming.rust_type
            ));
        }

        // Same field and type: treat it as a duplicate declaration.
        return Ok(());
    }

    fields.push(incoming);
    Ok(())
}

fn rust_type(webidl_type: &str) -> Option<String> {
    let ty = match webidl_type.trim() {
        "DOMString" | "USVString" | "ByteString" => "String",
        "boolean" => "bool",
        "byte" => "i8",
        "octet" => "u8",
        "short" => "i16",
        "unsigned short" => "u16",
        "long" => "i32",
        "unsigned long" => "u32",
        "long long" => "i64",
        "unsigned long long" => "u64",
        "float" => "f32",
        "double" | "unrestricted double" => "f64",
        _ => return None,
    };

    Some(ty.to_owned())
}

fn to_snake_case(name: &str) -> String {
    let mut result = String::new();

    for (index, ch) in name.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if index > 0 {
                result.push('_');
            }
            result.push(ch.to_ascii_lowercase());
        } else {
            result.push(ch);
        }
    }

    result
}
