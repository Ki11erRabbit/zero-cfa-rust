use std::iter::Peekable;
use std::str::CharIndices;

#[derive(Hash, Eq, PartialEq, Clone)]
pub enum Expr {
    Function {
        param: String,
        body: Box<Expr>,
    },
    Application {
        func: Box<Expr>,
        arg: Box<Expr>,
    },
    Variable(String),
    Number(u64),
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Expr::Function { param, body } => {
                write!(f, "λ{}. {}", param, body)
            }
            Expr::Application { func, arg } => {
                write!(f, "({} {})", func, arg)
            }
            Expr::Variable(name) => write!(f, "{}", name),
            Expr::Number(n) => write!(f, "{}", n),
        }
    }
}

impl std::fmt::Debug for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.display_numbering())
    }
}

impl Expr {
    pub fn parse(input: &str) -> Result<Expr, String> {
        let tokenizer = ExprLexer::new(input);
        let tokens = tokenizer.into_iter().collect::<Vec<Token>>();
        let mut index = 0;
        Expr::parse_app(&tokens, &mut index)
    }
    
    pub fn display_numbering(&self) -> String {
        let index = 0;
        self.display_numbering_internal(index).0
    }

    fn display_numbering_internal(&self, index: usize) -> (String, usize) {
        match self {
            Expr::Function { param, body } => {
                let (body, next_index) = body.display_numbering_internal(index + 1);
                (format!("[λ{param}. {body}]{}", Expr::display_superscript(index)),next_index)
            }
            Expr::Application { func, arg } => {
                let (func, func_index) = func.display_numbering_internal(index + 1);
                let (arg, arg_index) = arg.display_numbering_internal(func_index);
                (format!("[{func} {arg}]{}", Expr::display_superscript(index)), arg_index)
            }
            Expr::Variable(name) => (format!("[{name}]{}", Expr::display_superscript(index)), index + 1),
            Expr::Number(num) => (format!("[{num}]{}", Expr::display_superscript(index)), index + 1),
        }
    }
    
    fn display_superscript(mut index: usize) -> String {
        let mut digits = Vec::new();
        if index == 0 {
            return String::from("⁰");
        }
        while index > 0 {
            match index % 10 {
                0 => digits.push('⁰'),
                1 => digits.push('¹'),
                2 => digits.push('²'),
                3 => digits.push('³'),
                4 => digits.push('⁴'),
                5 => digits.push('⁵'),
                6 => digits.push('⁶'),
                7 => digits.push('⁷'),
                8 => digits.push('⁸'),
                9 => digits.push('⁹'),
                _ => unreachable!(),
            }
            index /= 10;
        }
        digits.reverse();
        digits.into_iter().collect::<String>()
    }
    
    fn parse_app(tokens: &Vec<Token>, index: &mut usize) -> Result<Expr, String> {
        let expr = match Expr::parse_lambda(tokens, index) {
            Ok(fun) => {
                if *index < tokens.len() {
                    let arg = match Expr::parse_expr(tokens, index) {
                        Ok(arg) => arg,
                        Err(_) => return Ok(fun),
                    };
                    Expr::Application {
                        func: Box::new(fun),
                        arg: Box::new(arg),
                    }
                } else {
                    fun
                }
            }
            Err(_) => {
                let Token::OpenParen = &tokens[*index] else {
                    return Err(String::from("Expected a function or an open paren"));
                };
                *index += 1;
                let expr = Expr::parse_app(tokens, index)?;
                
                let Token::CloseParen = &tokens[*index] else {
                    return Err(String::from("Expected a closing paren"));
                };
                *index += 1;
                if *index < tokens.len() {
                    let arg = Expr::parse_expr(tokens, index)?;
                    Expr::Application {
                        func: Box::new(expr),
                        arg: Box::new(arg),
                    }
                } else {
                    expr
                }
            }
        };
        Ok(expr)
    }
    
    fn parse_expr(tokens: &Vec<Token>, index: &mut usize) -> Result<Expr, String> {
        let Token::Lambda = &tokens[*index] else {
            return Expr::parse_body(tokens, index);
        };
        Expr::parse_lambda(tokens, index)
    }
    fn parse_lambda(tokens: &Vec<Token>, index: &mut usize) -> Result<Expr, String> {
        let Token::Lambda = &tokens[*index] else {
            return Err(String::from("Expected a lambda character"));
        };
        *index += 1;
        let Token::Identifier(id) = &tokens[*index] else {
            return Err(String::from("Expected a identifier"));
        };
        *index += 1;
        let Token::Period = &tokens[*index] else {
            return Err(String::from("Expected a period"));
        };
        *index += 1;
        let body = Expr::parse_expr(tokens, index)?;
        
        Ok(Expr::Function {
            param: id.clone(),
            body: Box::new(body),
        })
    }
    
    fn parse_body(tokens: &Vec<Token>, index: &mut usize) -> Result<Expr, String> {
        match &tokens[*index] {
            Token::Identifier(id) => {
                *index += 1;
                Ok(Expr::Variable(id.clone()))
            },
            Token::OpenParen => {
                let expr = Expr::parse_app(tokens, index)?;
                let Token::CloseParen = &tokens[*index] else {
                    return Err(String::from("Expected a closing paren"));
                };
                *index += 1;
                Ok(expr)
            },
            Token::Number(num) => {
                *index += 1;
                Ok(Expr::Number(*num))
            },
            _ => return Err(String::from("Unexpected token")),
        }
    }
    
    fn preorder_traversal(&self, index: usize) -> Option<&Self> {
        let (index, value) = self.preorder_traversal_internal(index);
        if index != 0 {
            return None;
        }
        Some(value)
    }
    
    fn preorder_traversal_internal(&self, index: usize) -> (usize, &Self) {
        if index == 0 {
            return (0, self);
        }
        match self {
            Expr::Function { body, .. } => {
                body.preorder_traversal_internal(index - 1)
            }
            Expr::Application { func, arg } => {
                let (next_index, value) = func.preorder_traversal_internal(index - 1);
                if next_index == 0 {
                    return (0, value);
                }
                arg.preorder_traversal_internal(next_index)
            }
            expr => (index - 1, expr),
        }
    }
    
    pub fn find_preorder_traversal(&self, value: &Expr) -> Option<usize> {
        let mut index = 0;
        while let Some(expr) = self.preorder_traversal(index) {
            if *expr == *value {
                return Some(index);
            }
            index += 1;
        }
        None
    }
}

impl std::ops::Index<usize> for Expr {
    type Output = Expr;
    fn index(&self, index: usize) -> &Self::Output {
        self.preorder_traversal(index).expect("index out of bounds")
    }
}

enum Token {
    Identifier(String),
    Number(u64),
    Period,
    Lambda,
    OpenParen,
    CloseParen,
}

struct ExprLexer<'a> {
    input: &'a str,
    chars: Peekable<CharIndices<'a>>,
}

impl<'a> ExprLexer<'a> {
    fn new(input: &'a str) -> Self {
        let iter = input.char_indices().peekable();
        Self {
            input,
            chars: iter,
        }
    }
}

impl<'a> Iterator for ExprLexer<'a> {
    type Item = Token;
    fn next(&mut self) -> Option<Self::Item> {
        while let Some((start, c)) = self.chars.next() {
            match c {
                'λ' | '\\' => {
                    return Some(Token::Lambda);
                }
                '.' => {
                    return Some(Token::Period);
                }
                '(' => {
                    return Some(Token::OpenParen);
                }
                ')' => {
                    return Some(Token::CloseParen);
                }
                ' ' | '\t' | '\n' => {}
                '0'..= '9' => {
                    let mut end = start;
                    while let Some((next, c)) = self.chars.peek() {
                        let c = *c;
                        let next = *next;
                        if c >= '0' && c <= '9' {
                            self.chars.next();
                        } else {
                            end = next;
                            break;
                        }
                    }
                    let str = &self.input[start..end];
                    return Some(Token::Number(str.parse::<u64>().unwrap()));
                }
                _ => {
                    let mut end = start;
                    while let Some((next, c)) = self.chars.peek() {
                        let c = *c;
                        let next = *next;
                        end = next;
                        if c.is_alphabetic() {
                            self.chars.next();
                        } else {
                            break;
                        }
                    }
                    let str = &self.input[start..end];
                    return Some(Token::Identifier(str.to_string()));
                }
            }
        }
        None
    }
}