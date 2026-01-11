use std::{env, fs};

#[derive(Debug, Clone, PartialEq)]
enum Direction {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone)]
struct Atom {
    dir: Direction,
    data: Option<String>,
    layout: Option<Vec<Box<Atom>>>,
}

fn parse_text(text:&String) -> Atom {
    let lines:Vec<Box<Atom>>  = text
        .split("\n")
        .map(|x|
            Box::new(Atom {dir:Direction::Horizontal, data:Some(x.to_string()), layout:None}))
        .collect();    
    Atom {dir: Direction::Vertical, data: None, layout: Some(lines) }
}

fn print_atom(at:&Atom) {
    let atc = at.clone();
    if at.data != None {
        print!("{}", atc.data.unwrap());
    } else {
        atc.layout.unwrap().iter().for_each( |ati| {
            if atc.dir == Direction::Vertical {
                println!();
            }
            print_atom(ati);
        });
        
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Argument <filename> required!");
    } else {
        let filename = &args[1];
        let text = fs::read_to_string(filename).expect("File not found");
        let at = parse_text(&text);
        print_atom(&at);
    }
}
