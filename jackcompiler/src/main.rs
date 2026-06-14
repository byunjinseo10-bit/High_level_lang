use std::fs;
mod parser;
mod tokenizer;

use crate::parser::*;
use crate::tokenizer::*;

fn main() {
    let mut arg = std::env::args();
    arg.next();
    let output_filename = format!("output.xml");
    let mut code = "<tokens>\n".to_string();
    let mut tokens = Vec::<Tokens>::new();
    for args in arg {
        let jackcode = fs::read_to_string(args).unwrap();

        let mut jackcode = jackcode.chars().peekable();
        let mut buffer = "".to_string();

        default_state(&mut jackcode, &mut buffer, &mut tokens);
    }
    txml(&mut code, &mut tokens);
    //code = format!("{code}</tokens>");
    //let _ = fs::write(output_filename, code.trim());
    let mut code = String::new();
    parser(&mut code, tokens);
    let _ = fs::write(output_filename, code.trim());
}

fn txml(code: &mut String, tokens: &mut Vec<Tokens>) {
    for token in tokens {
        match token {
            Tokens::Keyword(token) => *code = format!("{code}<keyword> {token} </keyword>\n"),
            Tokens::Symbol(token) => *code = format!("{code}<symbol> {token} </symbol>\n"),
            Tokens::IntegerConstant(token) => {
                *code = format!("{code}<integerConstant> {token} </integerConstant>\n")
            }
            Tokens::StringConstant(token) => {
                *code = format!("{code}<stringConstant> {token} </stringConstant>\n")
            }
            Tokens::Identifier(token) => {
                *code = format!("{code}<identifier> {token} </identifier>\n")
            }
        }
    }
}
