use std::{env, fs};
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
enum Direction {
    Horizontal,
    Vertical,
}

#[derive(Debug, PartialEq)]
struct Atom {
    dir: Direction,
    attribs: Option<HashMap<String, String>>,
    data: Option<String>,
    layout: Option<Vec<Box<Atom>>>,
}

fn parse_text(text:&String) -> Atom {
    let lines:Vec<Box<Atom>>  = text
        .split("\n")
        .map(|x|
            Box::new(Atom {dir:Direction::Horizontal,
                attribs: None,
                data:Some(x.to_string()),
                layout:None}))
        .collect();    
    Atom {dir: Direction::Vertical,
        attribs: None,
        data: None,
        layout: Some(lines) }
}

fn print_atom(at:&Atom) {
    match &(at.data) {
        Some(text) => print!("{}", text),
        None => {
            match &(at.layout) {
                None => None,
                Some(layout) => Some({
                    layout
                        .iter()
                        .for_each( |ati| {
                            if at.dir == Direction::Vertical {
                                println!();
                            }
                            print_atom(ati);
                        });
                }),
            };
        }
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
