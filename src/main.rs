use clap::{Parser, Subcommand};
use concept_language::{Chord, Quality, Register, Root, Sentence, Urgency};
use std::io::{self, Write};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Input notation or Base64 (positional shortcut)
    input: Option<String>,
    /*
    #[arg(num_args = 1..)]
    input: Vec<String>,
    */
    /// Output sound to WAV file
    #[arg(short = 'o', long)]
    wav_out: Option<String>,

    /// Read sound from WAV file
    #[arg(short = 'i', long)]
    wav_in: Option<String>,

    /// Start interactive REPL
    #[arg(short, long)]
    repl: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Show info about the language
    Info,
    /// List all concept domains and emotional qualities
    List,
    /// Encode notation to Base64
    Encode {
        /// Notation (e.g. "C min past we")
        notation: String,
    },
    /// Decode Base64 to notation
    Decode {
        /// Base64 string
        encoded: String,
    },
    /// Interactive builder (REPL)
    Repl,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    if cli.repl {
        cmd_interactive();
        return Ok(());
    }

    if let Some(wav_path) = &cli.wav_in {
        concept_language::wav::decode_wav(wav_path);
        return Ok(());
    }

    match &cli.command {
        Some(Commands::Info) => cmd_info(),
        Some(Commands::List) => cmd_list(),
        Some(Commands::Encode { notation }) => {
            if let Some(s) = Sentence::from_notation(notation) {
                println!("Notation:  {}", s.notation());
                println!("Encoded:   {}", s.encode_base64());
                println!("Bits:      {:.1}", s.total_bits());
                if let Some(out) = &cli.wav_out {
                    s.to_wav(out)?;
                    println!("Saved to:  {}", out);
                }
            } else {
                eprintln!("Invalid notation: {notation}");
            }
        }
        Some(Commands::Decode { encoded }) => {
            if let Some(s) = Sentence::decode_base64(encoded) {
                println!("Base64:    {}", encoded);
                println!("Notation:  {}", s.notation());
                println!("\nMeaning:\n{}", s.meaning());
            } else {
                eprintln!("Invalid Base64: {encoded}");
            }
        }
        Some(Commands::Repl) => cmd_interactive(),
        None => {
            /*
            // VARIADIC / UNQUOTED LOGIC (Commented out):
            if !cli.input.is_empty() {
                let input = cli.input.join(" ");
                // Try decoding as Base64 first
                if let Some(s) = Sentence::decode_base64(&input) {
                    println!("Decoded Base64: {}", input);
                    println!("Notation:  {}", s.notation());
                    println!("\nMeaning:\n{}", s.meaning());
                    if let Some(out) = &cli.wav_out {
                        s.to_wav(out)?;
                        println!("Saved to:  {}", out);
                    }
                } else if let Some(s) = Sentence::from_notation(&input) {
                    println!("Notation:  {}", s.notation());
                    println!("Chords:    {}", s.len());
                    println!("Bits:      {:.1}", s.total_bits());
                    println!("\nMeaning:\n{}", s.meaning());
                    if let Some(out) = &cli.wav_out {
                        s.to_wav(out)?;
                        println!("Saved to:  {}", out);
                    } else {
                        println!("Encoded:   {}", s.encode_base64());
                    }
                } else {
                    eprintln!("Could not parse input as Base64 or Notation: {input}");
                }
            } else {
                cmd_info();
                println!("\nUse --help for usage.");
            }
            */

            // SMART PARSER (Prioritizes Notation):
            if let Some(input) = &cli.input {
                if let Some(s) = Sentence::from_notation(input) {
                    println!("Notation:  {}", s.notation());
                    println!("Chords:    {}", s.len());
                    println!("Bits:      {:.1}", s.total_bits());
                    println!("\nMeaning:\n{}", s.meaning());
                    if let Some(out) = &cli.wav_out {
                        s.to_wav(out)?;
                        println!("Saved to:  {}", out);
                    } else {
                        println!("Encoded:   {}", s.encode_base64());
                    }
                } else if let Some(s) = Sentence::decode_base64(input) {
                    println!("Decoded Base64: {}", input);
                    println!("Notation:  {}", s.notation());
                    println!("\nMeaning:\n{}", s.meaning());
                    if let Some(out) = &cli.wav_out {
                        s.to_wav(out)?;
                        println!("Saved to:  {}", out);
                    }
                } else {
                    eprintln!("Could not parse input as Notation or Base64: {input}");
                }
            } else {
                cmd_info();
                println!("\nUse --help for usage.");
            }
        }
    }

    Ok(())
}

fn cmd_info() {
    println!("Concept Language");
    println!("================================");
    println!();
    println!("Each chord encodes a complete thought across 4 simultaneous dimensions.");
    println!();
    println!("Dimensions:");
    println!("  Root notes (concept domain):  12");
    println!("  Qualities (emotional valence): 4");
    println!("  Urgencies (tense/rhythm):      4");
    println!("  Registers (perspective):       4");
    println!();
    println!("Total unique chords: 768");
    println!("Bits per chord:      {:.2}", Chord::bits());
    println!("Encoding:            10 bits → u16 → Base64");
}

fn cmd_list() {
    println!("ROOT NOTES (concept domains):");
    for root in Root::ALL {
        println!("  {:3} — {}", root.symbol(), root.meaning());
    }
    println!();

    println!("QUALITIES (emotional valence):");
    println!("  TYPE   | SYM | MEANING");
    println!("  -------|-----|-------------------------");
    for q in Quality::ALL {
        println!("  {:6} |  {}  | {}", q.alias(), q.symbol(), q.meaning());
    }
    println!();

    println!("URGENCIES (tense/rhythm):");
    println!("  TYPE   | SYM | MEANING");
    println!("  -------|-----|-------------------------");
    for u in Urgency::ALL {
        println!("  {:6} | {} | {}", u.alias(), u.dots(), u.meaning());
    }
    println!();

    println!("REGISTERS (perspective):");
    println!("  TYPE   | SYM | MEANING");
    println!("  -------|-----|-------------------------");
    for r in Register::ALL {
        println!("  {:6} |  {}  | {}", r.alias(), r.symbol(), r.meaning());
    }
}

fn cmd_interactive() {
    println!("Interactive Chord Builder");
    println!("================================");
    println!("Type a chord notation (e.g. C pos now self) or 'quit' to exit.");
    println!("Commands: list, help, quit");

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input == "quit" || input == "exit" {
            break;
        }
        if input == "list" {
            cmd_list();
            continue;
        }
        if input == "help" {
            println!("Type dimension aliases (e.g., 'C pos now self') to build a chord.");
            continue;
        }

        if let Some(s) = Sentence::from_notation(input) {
            println!("  Notation: {}", s.notation());
            println!("  Encoded:  {}", s.encode_base64());
            println!("  Meaning:  {}", s.meaning());
        } else {
            println!("  Invalid input.");
        }
    }
}
