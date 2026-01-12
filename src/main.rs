use std::collections::HashMap;
use std::io::Error;
use std::{env, fs};

use crate::text_term::{CtrlKey, KeyInfo, MOD_ALT, MOD_CTRL, MOD_META, build_text_term};
pub mod text_term;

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

fn parse_text(text: &String) -> Atom {
    let lines: Vec<Box<Atom>> = text
        .split("\n")
        .map(|x| {
            Box::new(Atom {
                dir: Direction::Horizontal,
                attribs: None,
                data: Some(x.to_string()),
                layout: None,
            })
        })
        .collect();
    Atom {
        dir: Direction::Vertical,
        attribs: None,
        data: None,
        layout: Some(lines),
    }
}

fn print_atom(at: &Atom) {
    match &(at.data) {
        Some(text) => print!("{}", text),
        None => {
            match &(at.layout) {
                None => None,
                Some(layout) => Some({
                    layout.iter().for_each(|ati| {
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
    let mut tt = build_text_term();
    println!("{:?} {:?}", tt.get_size(), &tt.get_abs_cur_pos());
    println!("{tt:?}");
    let mut c: Result<KeyInfo, Error> = tt.get_key();
    println!("First key!");
    let mut exit: bool = false;
    while exit == false {
        match &c {
            Ok(key) => {
                tt.put_text(&String::from("Key:"));
                match key.ctrl_key {
                    CtrlKey::Unknown => {
                        let not_impl = &key.text;
                        println!("Not implemented: {not_impl}")
                    }
                    CtrlKey::Left => tt.put_text(&String::from("<left>")),
                    CtrlKey::Right => tt.put_text(&String::from("<right>")),
                    CtrlKey::Up => tt.put_text(&String::from("<up>")),
                    CtrlKey::Down => tt.put_text(&String::from("<down>")),
                    CtrlKey::Bsp => tt.put_text(&String::from("<bsp>")),
                    CtrlKey::Esc => return,
                    CtrlKey::None => {
                        if key.modifiers & MOD_CTRL != 0 {
                            tt.put_text(&String::from("^"));
                        } else if key.modifiers & MOD_ALT != 0 {
                            tt.put_text(&String::from("A-"));
                        } else if key.modifiers & MOD_META != 0 {
                            tt.put_text(&String::from("M-"));
                        }
                        tt.put_text(&key.text);
                    }
                }
                c = tt.get_key();
            }
            Err(e) => {
                println!("Error: {e}");
                exit = true;
            }
        }
    }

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
