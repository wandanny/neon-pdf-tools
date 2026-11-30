use clap::{Parser, Subcommand};
use neon_pdf_tools::{
    compress, decrypt, extract, inspect_pdf, merge, protect, ranges, rotate, split,
};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "neon-pdf-tools",
    version,
    about = "Local PDF toolkit. No uploads, no accounts."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write one PDF per page
    Split {
        input: PathBuf,
        /// Password for an encrypted source
        #[arg(long)]
        password: Option<String>,
    },
    /// Write selected pages into one PDF
    Extract {
        input: PathBuf,
        /// Pages to keep, for example 1-3,5,7-
        #[arg(long, short)]
        pages: String,
        #[arg(long)]
        password: Option<String>,
    },
    /// Concatenate PDFs in argument order
    Merge {
        inputs: Vec<PathBuf>,
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Set an absolute rotation on selected pages
    Rotate {
        input: PathBuf,
        #[arg(long, short)]
        pages: String,
        #[arg(long)]
        angle: i64,
        #[arg(long)]
        password: Option<String>,
    },
    /// Losslessly recompress streams and prune unused objects
    Compress {
        input: PathBuf,
        #[arg(long)]
        password: Option<String>,
    },
    /// Add AES-256 password protection
    Protect {
        input: PathBuf,
        #[arg(long)]
        password: String,
    },
    /// Remove password protection
    Decrypt {
        input: PathBuf,
        #[arg(long)]
        password: String,
    },
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.command {
        Command::Split { input, password } => {
            let files = split(&input, password.as_deref(), |done, total| {
                eprintln!("page {done} of {total}");
            })?;
            println!("Wrote {} files beside {input:?}", files.len());
            for file in files {
                println!("{}", file.display());
            }
        }
        Command::Extract {
            input,
            pages,
            password,
        } => {
            let count = inspect_pdf(&input, password.as_deref())?.pages;
            let selected =
                ranges::parse_ranges(&pages, count).map_err(|error| error.to_string())?;
            let output = extract(&input, &selected, password.as_deref())?;
            println!("{}", output.display());
        }
        Command::Merge { inputs, output } => {
            if inputs.is_empty() {
                return Err("Provide at least two input PDFs".to_owned());
            }
            let result = merge(&inputs)?;
            match output {
                Some(path) => {
                    std::fs::rename(&result, &path)
                        .map_err(|error| format!("Could not move output: {error}"))?;
                    println!("{}", path.display());
                }
                None => println!("{}", result.display()),
            }
        }
        Command::Rotate {
            input,
            pages,
            angle,
            password,
        } => {
            if !matches!(angle, 0 | 90 | 180 | 270) {
                return Err("Rotation must be 0, 90, 180 or 270 degrees".to_owned());
            }
            let count = inspect_pdf(&input, password.as_deref())?.pages;
            let selected =
                ranges::parse_ranges(&pages, count).map_err(|error| error.to_string())?;
            let output = rotate(&input, &selected, angle, password.as_deref())?;
            println!("{}", output.display());
        }
        Command::Compress { input, password } => {
            let (output, before, after) = compress(&input, password.as_deref())?;
            println!("{} bytes -> {} bytes", before, after);
            println!("{}", output.display());
        }
        Command::Protect { input, password } => {
            let output = protect(&input, &password)?;
            println!("{}", output.display());
        }
        Command::Decrypt { input, password } => {
            let output = decrypt(&input, &password)?;
            println!("{}", output.display());
        }
    }
    Ok(())
}
