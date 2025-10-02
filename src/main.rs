use std::error::Error;
use crate::ast::Expr;

mod ast;

fn main() -> Result<(), Box<dyn Error>> {
    println!("Enter a lambda calculus expression (ex: `\\x.x 3`, `(λx. x λy. y) 3`)");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    let expr = Expr::parse(&input)?;
    println!("{}", expr);
    println!("{}", expr.display_numbering());
    Ok(())
}
