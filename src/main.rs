use human_language::{Chord, Root, Sentence};
use std::env;
use std::io::{self, BufRead, Write};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        return;
    }

    match args[1].as_str() {
        "encode" => cmd_encode(&args[2..]),
        "decode" => cmd_decode(&args[2..]),
        "describe" => cmd_describe(&args[2..]),
        "info" => cmd_info(),
        "interactive" => cmd_interactive(),
        "list" => cmd_list(),
        "help" | "--help" | "-h" => print_usage(),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            print_usage();
        }
    }
}

fn print_usage() {
    println!(
        r#"human — Concept Language encoder/decoder

USAGE:
    human <command> [args]

COMMANDS:
    encode <notation>    Encode a chord or sentence notation to compact form
                         Example: human encode "C△ ●●● ◯"
                         Example: human encode "C△ ●●● ◯ | D− ●●○ ●"

    decode <encoded>     Decode a Base64-encoded sentence
                         Example: human decode "AAg"

    describe <notation>  Show the semantic meaning of a chord or sentence
                         Example: human describe "C△ ●●● ◯"

    info                 Show language statistics and dimension tables

    list                 List all root notes and dimensions

    interactive          Interactive REPL chord builder

    help                 Show this help message
"#
    );
}

fn cmd_encode(args: &[String]) {
    if args.is_empty() {
        eprintln!("Usage: human encode \"C△ ●●● ◯\"");
        return;
    }

    let input = args.join(" ");

    // Try as sentence (contains |)
    if input.contains('|') {
        match Sentence::from_notation(&input) {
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
        // Single chord
        match Chord::from_notation(&input) {
            Some(chord) => {
                let encoded = chord.encode();
                let sentence = Sentence::new(vec![chord]);
                println!("Notation:  {}", chord.notation());
                println!("Encoded:   {} (u16: {})", sentence.encode_base64(), encoded);
                println!("Meaning:   {}", chord.meaning());
                println!("Freqs:     {:?}", chord.frequencies());
            }
            None => eprintln!("Failed to parse chord notation: {input}"),
        }
    }
}

fn cmd_decode(args: &[String]) {
    if args.is_empty() {
        eprintln!("Usage: human decode <base64>");
        return;
    }

    let encoded = &args[0];
    match Sentence::decode_base64(encoded) {
        Some(sentence) => {
            println!("Notation:  {}", sentence.notation());
            println!("Chords:    {}", sentence.len());
            println!("Bits:      {:.1}", sentence.total_bits());
            println!();
            println!("{}", sentence.meaning());
        }
        None => eprintln!("Failed to decode: {encoded}"),
    }
}

fn cmd_describe(args: &[String]) {
    if args.is_empty() {
        eprintln!("Usage: human describe \"C△ ●●● ◯\"");
        return;
    }

    let input = args.join(" ");

    if input.contains('|') {
        match Sentence::from_notation(&input) {
            Some(sentence) => {
                for (i, chord) in sentence.chords.iter().enumerate() {
                    println!("Chord {}:  {}", i + 1, chord.notation());
                    println!("  Domain:     {}", chord.root.domain());
                    println!("  Valence:    {}", chord.quality.label());
                    println!("  Urgency:    {}", chord.urgency.label());
                    println!("  Perspective: {}", chord.register.label());
                    println!("  Frequencies: {:?} Hz", chord.frequencies());
                    println!();
                }
            }
            None => eprintln!("Failed to parse: {input}"),
        }
    } else {
        match Chord::from_notation(&input) {
            Some(chord) => {
                println!("Chord:       {}", chord.notation());
                println!("Domain:      {}", chord.root.domain());
                println!("Valence:     {}", chord.quality.label());
                println!("Urgency:     {}", chord.urgency.label());
                println!("Perspective: {}", chord.register.label());
                println!("Frequencies: {:?} Hz", chord.frequencies());
                println!("Beats:       {:?}", chord.beat_offsets());
                println!();
                println!("Meaning: {}", chord.meaning());
            }
            None => eprintln!("Failed to parse: {input}"),
        }
    }
}

fn cmd_info() {
    println!("Human — Concept Language");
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
    for q in human_language::Quality::ALL {
        println!("  {:3} — {}", q.symbol(), q.label());
    }
    println!();

    println!("URGENCIES (tense/rhythm):");
    for u in human_language::Urgency::ALL {
        println!("  {} — {}", u.symbol(), u.label());
    }
    println!();

    println!("REGISTERS (perspective):");
    for r in human_language::Register::ALL {
        println!("  {} — {}", r.symbol(), r.label());
    }
}

fn cmd_interactive() {
    println!("Human Interactive Chord Builder");
    println!("================================");
    println!("Type a chord notation (e.g. C△ ●●● ◯) or 'quit' to exit.");
    println!("Commands: encode, decode, describe, list, help");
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
                println!("Type a chord notation to add it to the current sentence.");
                println!("  Example: C△ ●●● ◯");
                println!();
                println!("Commands:");
                println!("  list/l     — Show all dimensions");
                println!("  show/s     — Show current sentence");
                println!("  clear/c    — Clear sentence");
                println!("  quit/q     — Exit");
            }
            _ => {
                if let Some(chord) = Chord::from_notation(line) {
                    println!("  → {} ", chord.meaning());
                    sentence.push(chord);
                    println!(
                        "  Sentence ({} chords): {}",
                        sentence.len(),
                        sentence.notation()
                    );
                } else {
                    eprintln!("  Could not parse: {line}");
                    eprintln!("  Try notation like: C△ ●●● ◯  (see 'list' for options)");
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
