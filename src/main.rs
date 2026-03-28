use clap::Parser;
use concept_language::{Chord, Root, Sentence};
use std::io::{self, BufRead, Write};

/// Concept Language CLI
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Chord notation (e.g. "C△ ●●● ◯") or Base64-encoded sentence
    input: Vec<String>,

    /// Explicitly decode the input
    #[arg(short, long)]
    decode: bool,

    /// List all root notes and dimensions
    #[arg(short, long)]
    list: bool,

    /// Show language statistics
    #[arg(short, long)]
    info: bool,

    /// Interactive REPL chord builder
    #[arg(short, long)]
    repl: bool,
}

fn main() {
    let args = Args::parse();

    if args.list {
        cmd_list();
    } else if args.info {
        cmd_info();
    } else if args.repl {
        cmd_interactive();
    } else if !args.input.is_empty() {
        let input: String = args.input.join(" ");

        // Auto-detect decode: if no spaces and no symbols like △ ● ◯
        let looks_like_notation = input.contains(' ')
            || input.contains('△')
            || input.contains('●')
            || input.contains('◯')
            || input.contains('|');

        if args.decode || !looks_like_notation {
            cmd_decode(&input);
        } else {
            cmd_encode(&input);
        }
    } else {
        // No arguments and no flags: print help
        use clap::CommandFactory;
        let mut cmd = Args::command();
        cmd.print_help().unwrap();
        println!();
    }
}

fn cmd_encode(input: &str) {
    if input.contains('|') {
        match Sentence::from_notation(input) {
            Some(sentence) => {
                let encoded = sentence.encode_base64();
                println!("Notation:  {}", sentence.notation());
                println!("Encoded:   {}", encoded);
                println!("Chords:    {}", sentence.len());
                println!("Bits:      {:.1}", sentence.total_bits());
                println!();
                println!("{}", sentence.meaning());
            }
            None => eprintln!("Failed to parse sentence notation: {input}"),
        }
    } else {
        match Chord::from_notation(input) {
            Some(chord) => {
                let encoded = chord.encode();
                let sentence = Sentence::new(vec![chord]);
                println!("Notation:  {}", chord.notation());
                println!("Encoded:   {} (u16: {})", sentence.encode_base64(), encoded);
                println!();
                println!("Meaning:   {}", chord.meaning());
                println!("Freqs:     {:?} Hz", chord.frequencies());
                println!("Beats:     {:?}", chord.beat_offsets());
            }
            None => eprintln!("Failed to parse chord notation: {input}"),
        }
    }
}

fn cmd_decode(encoded: &str) {
    match Sentence::decode_base64(encoded) {
        Some(sentence) => {
            println!("Notation:  {}", sentence.notation());
            println!("Chords:    {}", sentence.len());
            println!("Bits:      {:.1}", sentence.total_bits());
            println!();
            println!("{}", sentence.meaning());
        }
        None => eprintln!("Failed to decode/parse: {encoded}"),
    }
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
        println!("  {:3} — {}", root.note(), root.domain());
    }
    println!();

    println!("QUALITIES (emotional valence):");
    println!("  TYPE   | SYM | MEANING");
    println!("  -------|-----|-------------------------");
    println!("  maj    |  △  | positive, affirming");
    println!("  min    |  −  | negative, difficult");
    println!("  maj7   |  △7 | hopeful, open");
    println!("  hd     |  ø  | uncertain, incomplete");
    println!();

    println!("URGENCIES (tense/rhythm):");
    println!("  TYPE   | SYM | MEANING");
    println!("  -------|-----|-------------------------");
    println!("  past   | ●○○ | past / memory");
    println!("  pres   | ●●○ | present, calm");
    println!("  urgent | ●●● | present, urgent");
    println!("  fut    | ●○● | future / imagined");
    println!();

    println!("REGISTERS (perspective):");
    println!("  TYPE   | SYM | MEANING");
    println!("  -------|-----|-------------------------");
    println!("  self   |  ◯  | self (I)");
    println!("  you    |  ◉  | you (directed)");
    println!("  we     |  ●  | we / shared");
    println!("  world  |  ▪  | collective / world");
}

fn cmd_interactive() {
    println!("Interactive Chord Builder");
    println!("================================");
    println!("Type a chord notation (e.g. C maj urgent self) or 'quit' to exit.");
    println!("Commands: list, clear, show, play, help, quit");
    println!();

    let stdin = io::stdin();
    let mut sentence = Sentence::new(vec![]);

    loop {
        if sentence.is_empty() {
            print!("chord> ");
        } else {
            print!("chord [{}]> ", sentence.len());
        }
        io::stdout().flush().unwrap();

        let mut line = String::new();
        if stdin.lock().read_line(&mut line).is_err() || line.is_empty() {
            break;
        }
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        match line {
            "quit" | "exit" | "q" => break,
            "list" | "l" => cmd_list(),
            "clear" | "c" => {
                sentence = Sentence::new(vec![]);
                println!("Sentence cleared.");
            }
            "show" | "s" => {
                if sentence.is_empty() {
                    println!("(empty sentence)");
                } else {
                    println!("Sentence: {}", sentence.notation());
                    println!("Encoded:  {}", sentence.encode_base64());
                    println!();
                    println!("{}", sentence.meaning());
                }
            }
            "play" | "p" => {
                if sentence.is_empty() {
                    println!("(empty sentence — add chords first)");
                } else {
                    println!("Sentence: {}", sentence.notation());
                    println!("Encoded:  {}", sentence.encode_base64());
                    println!("(Audio playback available in web demo)");
                }
            }
            "help" | "h" | "?" => {
                println!("Type a chord notation or paste a Base64 string to add to the sentence.");
                println!("  Notation Example: C maj urgent self  (or Canonical: C△ ●●● ◯)");
                println!("  Base64 Example:   ADwBvA");
                println!();
                println!("Commands:");
                println!("  list, l    — Show all dimensions");
                println!("  show, s    — Show current sentence");
                println!("  clear, c   — Clear sentence");
                println!("  quit, q    — Exit");
            }
            _ => {
                // Try parsing as a single chord
                if let Some(chord) = Chord::from_notation(line) {
                    println!("  → (Chord) {}", chord.meaning());
                    sentence.push(chord);
                    println!(
                        "    Sentence ({} chords): {}",
                        sentence.len(),
                        sentence.notation()
                    );
                }
                // Try decoding as a Base64 sentence/chord
                else if let Some(decoded) = Sentence::decode_base64(line) {
                    println!("  → (Base64) Decoded {} chord(s)", decoded.len());
                    for chord in decoded.chords {
                        println!("    + {}", chord.meaning());
                        sentence.push(chord);
                    }
                    println!(
                        "    Sentence ({} chords): {}",
                        sentence.len(),
                        sentence.notation()
                    );
                }
                // Try parsing as a multi-chord notation sentence
                else if let Some(noted) = Sentence::from_notation(line) {
                    println!("  → (Notation) Parsed {} chord(s)", noted.len());
                    for chord in noted.chords {
                        println!("    + {}", chord.meaning());
                        sentence.push(chord);
                    }
                    println!(
                        "    Sentence ({} chords): {}",
                        sentence.len(),
                        sentence.notation()
                    );
                } else {
                    eprintln!("  Could not parse or decode: {line}");
                    eprintln!(
                        "  Try notation (C△ ●●● ◯) or Base64 (ADwBvA). Type 'help' for info."
                    );
                }
            }
        }
    }

    if !sentence.is_empty() {
        println!();
        println!("Final sentence: {}", sentence.notation());
        println!("Encoded:        {}", sentence.encode_base64());
    }
}
