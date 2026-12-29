//! docslite — embedded document database in a single file.
//!
//! ```text
//! docslite --db app.docslite insert users '{"name":"ada"}'
//! docslite --db app.docslite find users '{"age":{"$gte":30}}' --projection '{"name":1}'
//! docslite --db app.docslite update users '{"name":"ada"}' '{"$set":{"city":"HN"}}'
//! docslite --db app.docslite remove users '{"name":"ada"}'
//! docslite --db app.docslite count users
//! docslite --db app.docslite export backup.json
//! docslite --db app.docslite import backup.json
//! ```

mod figlet;

use std::io::{self, Read};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use docslite::{
    Db, FindOpts, generate_json_schema, json_to_xml, parse_doc, validate_json_schema, xml_to_json,
    xml_to_json_with_options,
};
use serde_json::Value;

mod studio;

#[derive(Parser)]
#[command(
    name = "docslite",
    version,
    about = "Embedded document database: Mongo-ish queries on a single file"
)]
struct Cli {
    /// Path to the database file (created on first write).
    #[arg(short, long, global = true)]
    db: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Insert a document (JSON string or - for stdin); prints its _id.
    Insert { collection: String, doc: String },
    /// Insert an array of documents (JSON string or - for stdin); prints _ids.
    InsertMany { collection: String, docs: String },
    /// List documents matching a filter (empty filter = all).
    Find {
        collection: String,
        #[arg(default_value = "{}")]
        filter: String,
        /// Sort spec as a JSON object, e.g. '{"total": -1, "name": 1}'.
        #[arg(long)]
        sort: Option<String>,
        #[arg(long)]
        skip: Option<usize>,
        #[arg(long)]
        limit: Option<usize>,
        /// Projection as JSON, e.g. '{"name": 1}' or '{"secret": 0}'.
        #[arg(long)]
        projection: Option<String>,
    },
    /// Print the first document matching the filter (or null).
    FindOne {
        collection: String,
        #[arg(default_value = "{}")]
        filter: String,
        #[arg(long)]
        projection: Option<String>,
    },
    /// Print the sorted unique values of a (dotted) field.
    Distinct { collection: String, field: String },
    /// Update the first document matching the filter.
    Update {
        collection: String,
        filter: String,
        update: String,
    },
    /// Update every document matching the filter.
    UpdateMany {
        collection: String,
        filter: String,
        update: String,
    },
    /// Update the first match, or insert a doc built from the filter + update.
    /// Prints the new _id, or null when an existing doc was updated.
    Upsert {
        collection: String,
        filter: String,
        update: String,
    },
    /// Replace the first document matching the filter wholesale.
    ReplaceOne {
        collection: String,
        filter: String,
        doc: String,
    },
    /// Delete documents matching the filter (empty filter = all).
    Remove {
        collection: String,
        #[arg(default_value = "{}")]
        filter: String,
    },
    /// Count documents matching the filter.
    Count {
        collection: String,
        #[arg(default_value = "{}")]
        filter: String,
    },
    /// List collection names.
    Collections,
    /// Drop a whole collection.
    Drop { collection: String },
    /// Export the whole database as JSON to stdout or a file (`-` = stdout).
    /// With --jsonl, writes one document per line with a "_collection" field.
    Export {
        out: Option<String>,
        #[arg(long)]
        jsonl: bool,
    },
    /// Import a JSON export, merging by _id. Reads a file or `-` for stdin.
    Import { input: String },
    /// Convert JSON to XML. Input is a file, inline JSON, or `-` for stdin.
    JsonToXml {
        input: String,
        /// Root XML element name.
        #[arg(long, default_value = "root")]
        root: String,
        /// Write to a file instead of stdout (`-` = stdout).
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Convert XML to JSON. Input is a file, inline XML, or `-` for stdin.
    XmlToJson {
        input: String,
        /// Keep all XML text and attributes as strings instead of inferring scalars.
        #[arg(long)]
        no_infer: bool,
        /// Write to a file instead of stdout (`-` = stdout).
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Generate a JSON Schema from a JSON document. Input is a file, inline JSON, or `-`.
    SchemaGenerate {
        input: String,
        /// Write to a file instead of stdout (`-` = stdout).
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Validate a JSON document against a JSON Schema; prints a JSON report.
    SchemaValidate { schema: String, document: String },
    /// Rewrite the DB file in place (`.docslite` files become the binary format).
    Compact,
    /// Serve a local web UI to browse and edit the database.
    Studio {
        #[arg(long, default_value = "7700")]
        port: u16,
    },
}

fn read_json(arg: &str) -> io::Result<Value> {
    let text = if arg == "-" {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        buf
    } else {
        arg.to_owned()
    };
    parse_doc(text.trim())
}

fn read_text(arg: &str) -> io::Result<String> {
    if arg == "-" {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        Ok(buf)
    } else {
        std::fs::read_to_string(arg)
    }
}

fn looks_inline_document(arg: &str) -> bool {
    let text = arg.trim_start();
    matches!(
        text.chars().next(),
        Some('{' | '[' | '<' | '"' | '-' | '0'..='9')
    ) || matches!(text, "true" | "false" | "null")
}

fn read_document(arg: &str) -> io::Result<String> {
    if arg == "-" {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        return Ok(buf);
    }
    match std::fs::read_to_string(arg) {
        Ok(text) => Ok(text),
        Err(_) if looks_inline_document(arg) => Ok(arg.to_owned()),
        Err(e) => Err(e),
    }
}

fn write_output(text: &str, output: Option<&str>) -> io::Result<()> {
    match output {
        None | Some("-") => print!("{text}"),
        Some(path) => std::fs::write(path, text)?,
    }
    Ok(())
}

fn requires_db(command: &Commands) -> bool {
    !matches!(
        command,
        Commands::JsonToXml { .. }
            | Commands::XmlToJson { .. }
            | Commands::SchemaGenerate { .. }
            | Commands::SchemaValidate { .. }
    )
}

fn print_json(v: &Value) {
    println!("{}", serde_json::to_string_pretty(v).unwrap());
}

fn sort_spec(v: &Value) -> Vec<(String, bool)> {
    v.as_object()
        .map(|obj| {
            obj.iter()
                .map(|(k, dir)| {
                    let asc = dir.as_i64().map(|n| n >= 0).unwrap_or(true);
                    (k.clone(), asc)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn find_opts(
    sort: &Option<String>,
    skip: Option<usize>,
    limit: Option<usize>,
    projection: &Option<String>,
) -> io::Result<FindOpts> {
    Ok(FindOpts {
        sort: match sort {
            Some(s) => sort_spec(&read_json(s)?),
            None => vec![],
        },
        skip: skip.unwrap_or(0),
        limit,
        projection: projection.as_deref().map(read_json).transpose()?,
    })
}

fn run_utility(command: Commands) -> io::Result<()> {
    match command {
        Commands::JsonToXml {
            input,
            root,
            output,
        } => {
            let json = parse_doc(read_document(&input)?.trim())?;
            write_output(&json_to_xml(&json, &root)?, output.as_deref())
        }
        Commands::XmlToJson {
            input,
            no_infer,
            output,
        } => {
            let xml = read_document(&input)?;
            let json = if no_infer {
                xml_to_json_with_options(&xml, false)?
            } else {
                xml_to_json(&xml)?
            };
            let text = format!("{}\n", serde_json::to_string_pretty(&json).unwrap());
            write_output(&text, output.as_deref())
        }
        Commands::SchemaGenerate { input, output } => {
            let json = parse_doc(read_document(&input)?.trim())?;
            let schema = generate_json_schema(&json);
            let text = format!("{}\n", serde_json::to_string_pretty(&schema).unwrap());
            write_output(&text, output.as_deref())
        }
        Commands::SchemaValidate { schema, document } => {
            let schema = parse_doc(read_document(&schema)?.trim())?;
            let document = parse_doc(read_document(&document)?.trim())?;
            print_json(&validate_json_schema(&schema, &document)?);
            Ok(())
        }
        _ => unreachable!("database command passed to run_utility"),
    }
}

fn run(cli: Cli, db_path: Option<PathBuf>) -> io::Result<()> {
    if !requires_db(&cli.command) {
        return run_utility(cli.command);
    }
    let db_path = db_path
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "--db <file> is required"))?;
    let mut db = Db::open(db_path)?;
    match cli.command {
        Commands::JsonToXml { .. }
        | Commands::XmlToJson { .. }
        | Commands::SchemaGenerate { .. }
        | Commands::SchemaValidate { .. } => unreachable!("utility command requires no database"),
        Commands::Insert { collection, doc } => {
            let id = db.insert(&collection, read_json(&doc)?)?;
            println!("{id}");
        }
        Commands::InsertMany { collection, docs } => {
            let v = read_json(&docs)?;
            let arr = v.as_array().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "expected a JSON array")
            })?;
            print_json(&Value::Array(
                db.insert_many(&collection, arr.clone())?
                    .into_iter()
                    .map(Value::String)
                    .collect(),
            ));
        }
        Commands::Find {
            collection,
            filter,
            sort,
            skip,
            limit,
            projection,
        } => {
            let docs = db.find_opts(
                &collection,
                &read_json(&filter)?,
                &find_opts(&sort, skip, limit, &projection)?,
            );
            print_json(&Value::Array(docs));
        }
        Commands::FindOne {
            collection,
            filter,
            projection,
        } => {
            let opts = find_opts(&None, None, Some(1), &projection)?;
            let doc = db
                .find_opts(&collection, &read_json(&filter)?, &opts)
                .into_iter()
                .next()
                .unwrap_or(Value::Null);
            print_json(&doc);
        }
        Commands::Distinct { collection, field } => {
            print_json(&Value::Array(db.distinct(&collection, &field)));
        }
        Commands::Update {
            collection,
            filter,
            update,
        } => {
            let n = db.update(&collection, &read_json(&filter)?, &read_json(&update)?)? as usize;
            println!("{n}");
        }
        Commands::UpdateMany {
            collection,
            filter,
            update,
        } => {
            let n = db.update_many(&collection, &read_json(&filter)?, &read_json(&update)?)?;
            println!("{n}");
        }
        Commands::Upsert {
            collection,
            filter,
            update,
        } => match db.upsert(&collection, &read_json(&filter)?, &read_json(&update)?)? {
            Some(id) => println!("{id}"),
            None => println!("updated"),
        },
        Commands::ReplaceOne {
            collection,
            filter,
            doc,
        } => {
            let n = db.replace_one(&collection, &read_json(&filter)?, read_json(&doc)?)? as usize;
            println!("{n}");
        }
        Commands::Remove { collection, filter } => {
            let n = db.remove(&collection, &read_json(&filter)?)?;
            println!("{n}");
        }
        Commands::Count { collection, filter } => {
            println!("{}", db.count(&collection, &read_json(&filter)?));
        }
        Commands::Collections => {
            print_json(&Value::Array(
                db.collections().into_iter().map(Value::from).collect(),
            ));
        }
        Commands::Drop { collection } => {
            println!("{}", db.drop_collection(&collection)?);
        }
        Commands::Export { out, jsonl } => {
            if jsonl {
                let mut text = String::new();
                for (name, docs) in db.export().as_object().into_iter().flatten() {
                    for doc in docs.as_array().into_iter().flatten() {
                        let mut doc = doc.clone();
                        if let Some(obj) = doc.as_object_mut() {
                            obj.insert("_collection".into(), Value::from(name.clone()));
                        }
                        text.push_str(&serde_json::to_string(&doc).unwrap());
                        text.push('\n');
                    }
                }
                match out.as_deref() {
                    None | Some("-") => print!("{text}"),
                    Some(path) => std::fs::write(path, text)?,
                }
            } else {
                let json = serde_json::to_string_pretty(&db.export())
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                match out.as_deref() {
                    None | Some("-") => println!("{json}"),
                    Some(path) => std::fs::write(path, format!("{json}\n"))?,
                }
            }
        }
        Commands::Import { input } => {
            let text = read_text(&input)?;
            let data = parse_doc(text.trim())?;
            println!("{}", db.import(&data)?);
        }
        Commands::Compact => db.compact()?,
        Commands::Studio { port } => studio::run(db, port)?,
    }
    Ok(())
}

fn main() -> ExitCode {
    eprintln!("{}", figlet::self_banner());
    let cli = Cli::parse();
    if requires_db(&cli.command) && cli.db.is_none() {
        eprintln!("error: --db <file> is required for database commands");
        return ExitCode::from(2);
    }
    let db = cli.db.clone();
    match run(cli, db) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
