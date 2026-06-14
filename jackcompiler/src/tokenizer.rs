use std::{ iter::Peekable, usize};
#[derive(Clone,Debug)]
pub enum Tokens {
    Keyword(String),
    Identifier(String),
    IntegerConstant(u16),
    StringConstant(String),
    Symbol(String),
}

fn is_keyboard(buffer: &String) -> bool {
    [
        "class",
        "constructor",
        "function",
        "method",
        "field",
        "static",
        "var",
        "int",
        "char",
        "boolean",
        "void",
        "true",
        "false",
        "null",
        "this",
        "let",
        "do",
        "if",
        "else",
        "while",
        "return",
    ]
    .contains(&buffer.as_str())
}

fn is_sym(buffer: &String) -> bool {
    [
        "{", "}", "(", ")", "[", "]", ".", ",", ";", "+", "-", "*", "/", "&", ",", "<", ">", "=",
        "~", "|",
    ]
    .contains(&buffer.as_str())
}


pub fn default_state(
    jack: &mut Peekable<impl Iterator<Item = char>>,
    buffer: &mut String,
    tokens: &mut Vec<Tokens>,
) {
    //상태기계 작업 주석,문자열, 심볼,키워드 끝(if 문 빼고)
    //let mut jack = jack.peekable();
    loop {
        if let Some(ch) = jack.peek() {
            ////println!("{ch}");
            let chs = ch.to_string();
            if ch.is_whitespace() {
                jack.next().unwrap();
            } else if chs == "/" {
                jack.next().unwrap();
                if !is_comment(jack, buffer, tokens) {
                    let ch = Tokens::Symbol(chs);
                    tokens.push(ch);
                }
            } else if chs == '"'.to_string() {
                jack.next().unwrap();
                string(jack, buffer, tokens);
            } else if !ch.is_whitespace() {
                ////println!("default--{ch}");
                if is_sym(&chs) {
                    is_symbol(jack, buffer, tokens);
                } else if ch.is_ascii_digit() {
                    is_int(jack, buffer, tokens);
                } else {
                    identi(jack, buffer, tokens);
                }
            }
        } else {
            break;
        }
    }
}

fn is_comment(
    jack: &mut Peekable<impl Iterator<Item = char>>,
    buffer: &mut String,
    tokens: &mut Vec<Tokens>,
) -> bool {
    //let mut jack = jack.peekable();
    if let Some(ch) = jack.peek() {
        ////println!("{ch}");
        let chs = ch.to_string();
        if chs == "/" {
            jack.next().unwrap();
            short_comment(jack, buffer, tokens);
        } else if chs == "*" {
            jack.next().unwrap();
            long_comment(jack, buffer, tokens);
        } else {
            return false;
        }
    }
    true
}

fn short_comment(
    jack: &mut Peekable<impl Iterator<Item = char>>,
    buffer: &mut String,
    tokens: &mut Vec<Tokens>,
) {
    //let mut jack = jack.peekable();
    if let Some(ch) = jack.peek() {
        ////println!("{ch}");
        if *ch == '\n' {
            jack.next().unwrap();
            return;
        } else {
            jack.next().unwrap();
            short_comment(jack, buffer, tokens);
        }
    }
}
fn long_comment(
    jack: &mut Peekable<impl Iterator<Item = char>>,
    buffer: &mut String,
    tokens: &mut Vec<Tokens>,
) {
    //let mut jack = jack.peekable();
    if let Some(ch) = jack.peek() {
        ////println!("{ch}");
        if *ch == '*' {
            jack.next().unwrap();
            is_long_end(jack, buffer, tokens);
        } else {
            jack.next().unwrap();
            long_comment(jack, buffer, tokens);
        }
    }
}
fn is_long_end(
    jack: &mut Peekable<impl Iterator<Item = char>>,
    buffer: &mut String,
    tokens: &mut Vec<Tokens>,
) {
    //let mut jack = jack.peekable();
    if let Some(ch) = jack.peek() {
        if *ch == '/' {
            jack.next().unwrap();
            return;
        } else {
            //*buffer = format!("{buffer}{ch}");
            jack.next().unwrap();
            long_comment(jack, buffer, tokens);
        }
    }
}

fn string(
    jack: &mut Peekable<impl Iterator<Item = char>>,
    buffer: &mut String,
    tokens: &mut Vec<Tokens>,
) {
    //let mut jack = jack.peekable();
    if let Some(ch) = jack.peek() {
        if *ch == '"' {
            let token = Tokens::StringConstant(buffer.clone());
            tokens.push(token);
            //*code = format!("{code}<stringConstant> {buffer} </stringConstant>\n");
            *buffer = "".to_string();
            jack.next().unwrap();
            return;
        } else {
            *buffer = format!("{buffer}{ch}");
            jack.next().unwrap();
            string(jack, buffer, tokens);
        }
    }
}

// fn is_keyword(
//     jack: &mut Peekable<impl Iterator<Item = char>>,
//     buffer: &mut String,
//     tokens: &mut Vec<Tokens>,
// ) -> bool {
//     if let Some(ch) = jack.peek() {
//         //let chs = ch.to_string();
//         //println!("key--{ch}");
//         if ch.is_whitespace() {
//             jack.next().unwrap();
//             if is_keyboard(&buffer) {
//                 let token = Tokens::Keyword(buffer.clone());
//                 tokens.push(token);
//                 //*code = format!("{code}<keyword> {buffer} </keyword>\n");
//                 //*buffer = "".to_string();
//                 ////println!("{code}");
//                 return true;
//             } else {
//                 false;
//             }
//         } else {
//             *buffer = format!("{buffer}{ch}");
//             jack.next().unwrap();
//             is_keyword(jack, buffer, tokens);
//         }
//     }
//     return false;
//     //default_state(jack, buffer, code);
// }

fn is_symbol(
    jack: &mut Peekable<impl Iterator<Item = char>>,
    buffer: &mut String,
    tokens: &mut Vec<Tokens>,
) -> bool {
    if let Some(ch) = jack.peek() {
        ////println!("sym--{ch}");
        let chs = ch.to_string();
        *buffer = format!("{buffer}{ch}");
        if is_sym(&chs) {
            let token = Tokens::Symbol(buffer.clone());
            tokens.push(token);
            //*code = format!("{code}<symbol> {buffer} </symbol>\n");
            *buffer = "".to_string();
            jack.next().unwrap();
            return true;
        }
    }
    jack.next().unwrap();
    return false;
    //default_state(jack, buffer, code);
}

fn is_int(
    jack: &mut Peekable<impl Iterator<Item = char>>,
    buffer: &mut String,
    tokens: &mut Vec<Tokens>,
) {
    //let mut jack = jack.peekable();
    if let Some(ch) = jack.peek() {
        let chs = ch.to_string();
        ////println!("integer--{ch}");

        if !chs.parse::<usize>().is_ok() {
            let temp = buffer.parse::<u16>();

            match temp {
                Ok(num) => {
                    let token = Tokens::IntegerConstant(num);
                    tokens.push(token);
                }
                Err(_) => {
                    //println!("{err}");
                }
            }

            //*code = format!("{code}<integerConstant> {buffer} </integerConstant>\n");
            *buffer = "".to_string();
            if !is_sym(&chs) {
                jack.next().unwrap();
            }
            return;
        } else {
            *buffer = format!("{buffer}{chs}");
            jack.next().unwrap();
            is_int(jack, buffer, tokens);
        }
    }
}

fn identi(
    jack: &mut Peekable<impl Iterator<Item = char>>,
    buffer: &mut String,
    tokens: &mut Vec<Tokens>,
) {
    //let mut jack = jack.peekable();
    if let Some(ch) = jack.peek() {
        let chs = ch.to_string();
        //println!("identi--{ch}");
        if ch.is_whitespace() || is_sym(&chs) {
            if is_keyboard(&buffer) {
                let token = Tokens::Keyword(buffer.clone());
                tokens.push(token);
                //*code = format!("{code}<keyword> {buffer} </keyword>\n");
            } else {
                let token = Tokens::Identifier(buffer.clone());
                tokens.push(token);
                //*code = format!("{code}<identifier> {buffer} </identifier>\n");
            }
            *buffer = "".to_string();
            ////println!("{code}");
            if ch.is_whitespace() {
                jack.next().unwrap();
            }

            return;
        } else {
            *buffer = format!("{buffer}{chs}");
            jack.next().unwrap();
            identi(jack, buffer, tokens);
        }
    }
}