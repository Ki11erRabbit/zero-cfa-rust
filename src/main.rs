use std::error::Error;
use crate::ast::Expr;
use crate::solver::Solver;

mod ast;
mod solver;

fn main() -> Result<(), Box<dyn Error>> {
    println!("Enter a lambda calculus expression (ex: `\\x.x 3`, `(λx. x λy. y) 3`)");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    let expr = Expr::parse(&input)?;
    println!("{}\n", expr);
    let solver = Solver::new(expr);
    solver.solve();
    Ok(())
}
