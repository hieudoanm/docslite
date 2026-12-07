//! docslite — embedded document database in a single JSON file.
//!
//! ```text
//! docslite --db app.db.json insert users '{"name":"ada"}'
//! docslite --db app.db.json find users '{"age":{"$gte":30}}'
//! docslite --db app.db.json update users '{"name":"ada"}' '{"$set":{"city":"HN"}}'
//! docslite --db app.db.json remove users '{"name":"ada"}'
//! docslite --db app.db.json count users
//! ```

use std::io::{self, Read};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use docslite::{Db, parse_doc};
use serde_json::Value;

#[derive(Parser)]
#[command(
    name = "docslite",
    version,
    about = "Embedded document database: Mongo-ish queries on a single JSON file"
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
    /// List documents matching a filter (empty filter = all).
    Find {
        collection: String,
        #[arg(default_value = "{}")]
        filter: String,
    },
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
    /// Rewrite the DB file in place (`.docslite` files become the binary format).
    Compact,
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

fn run(cli: Cli, db: PathBuf) -> io::Result<()> {
    let mut db = Db::open(db)?;
    match cli.command {
        Commands::Insert { collection, doc } => {
            let id = db.insert(&collection, read_json(&doc)?)?;
            println!("{id}");
        }
        Commands::Find { collection, filter } => {
            let docs = db.find(&collection, &read_json(&filter)?);
            println!("{}", serde_json::to_string_pretty(&docs).unwrap());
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
        Commands::Remove { collection, filter } => {
            let n = db.remove(&collection, &read_json(&filter)?)?;
            println!("{n}");
        }
        Commands::Count { collection, filter } => {
            println!("{}", db.count(&collection, &read_json(&filter)?));
        }
        Commands::Compact => db.compact()?,
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let Some(db) = cli.db.clone() else {
        eprintln!("error: --db <file> is required");
        return ExitCode::from(2);
    };
    match run(cli, db) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
