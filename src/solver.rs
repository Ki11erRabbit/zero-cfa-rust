use std::cmp::PartialEq;
use std::collections::{HashMap, HashSet};
use crate::ast::Expr;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Value {
    Number(u64),
    Function(Expr),
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Value::Number(n) => write!(f, "{}", n),
            Value::Function(function) => write!(f, "{}", function),
        }
    }
}

pub type Variable = String;

type ExprPoint = usize;
pub struct Solver {
    expr: Expr,
}

impl Solver {
    pub fn new(expr: Expr) -> Self {
        Solver {
            expr,
        }
    }
    
    fn print_state(
        &self, 
        iteration: usize,
        reachable: &HashSet<ExprPoint>,
        cache: &HashMap<ExprPoint, HashSet<Value>>,
        environment: &HashMap<Variable, HashSet<Value>>,
    ) {
        println!("{:?}", self.expr);
        print!("R{} = {{ ", Self::display_subscript(iteration));
        for (i, value) in reachable.iter().enumerate() {
            print!("{}", self.expr[*value]);
            if i < reachable.len() - 1 {
                print!(", ");
            }
        }
        println!(" }}");
        println!("C{} = {{ ", Self::display_subscript(iteration));
        for (key, value) in cache.iter() {
            let value_size = value.len();
            print!("    {} = {{ ", &self.expr[*key]);
            for (i, value) in value.iter().enumerate() {
                print!("{}", value);
                if i < value_size - 1 {
                    print!(", ");
                }
            }
            println!(" }}")
        }
        println!("}}");
        println!("E{} = {{ ", Self::display_subscript(iteration));
        for (key, value) in environment.iter() {
            let value_size = value.len();
            print!("    {} = {{ ", key);
            for (i, value) in value.iter().enumerate() {
                print!("{}", value);
                if i < value_size - 1 {
                    print!(", ");
                }
            }
            println!(" }}")
        }
        println!("}}\n");
    }
    
    fn display_subscript(mut index: usize) -> String {
        let mut digits = Vec::new();
        if index == 0 {
            return String::from("⁰");
        }
        while index > 0 {
            match index % 10 {
                0 => digits.push('₀'),
                1 => digits.push('₁'),
                2 => digits.push('₂'),
                3 => digits.push('₃'),
                4 => digits.push('₄'),
                5 => digits.push('₅'),
                6 => digits.push('₆'),
                7 => digits.push('₇'),
                8 => digits.push('₈'),
                9 => digits.push('₉'),
                _ => unreachable!(),
            }
            index /= 10;
        }
        digits.reverse();
        digits.into_iter().collect::<String>()
    }
    
    pub fn solve(&self) {
        let mut reachable = HashSet::new();
        reachable.insert(0); // the starting point
        let mut cache = HashMap::new();
        let mut environment = HashMap::new();
        let mut iteration = 0;
        
        self.print_state(iteration, &reachable, &cache, &environment);
        
        loop {
            let (new_reachable, new_cache, new_environment) = self.solver_pass(
                reachable.clone(), cache.clone(), environment.clone()
            );
            
            let mut should_break = true;
            
            if new_reachable != reachable {
                should_break = false;
                reachable = new_reachable;
            }
            if new_cache != cache {
                should_break = false;
                cache = new_cache;
            }
            if new_environment != environment {
                should_break = false;
                environment = new_environment;
            }
            iteration += 1;

            println!("Pass {}:", iteration);
            self.print_state(iteration, &reachable, &cache, &environment);
            if should_break {
                break;
            }
        }
    }
    
    fn solver_pass(
        &self, 
        mut reachable: HashSet<ExprPoint>, 
        mut cache: HashMap<ExprPoint, HashSet<Value>>, 
        mut environment: HashMap<Variable, HashSet<Value>>,
    ) -> (HashSet<ExprPoint>, HashMap<ExprPoint, HashSet<Value>>, HashMap<Variable, HashSet<Value>>) {
        for r in reachable.clone() {
            match &self.expr[r] {
                Expr::Number(value) => {
                    let mut hash_set = HashSet::new();
                    hash_set.insert(Value::Number(*value));
                    cache.entry(r)
                        .and_modify(|set| { set.insert(Value::Number(*value)); })
                        .or_insert(hash_set);
                }
                Expr::Function {
                    param, body
                } => {
                    let mut hash_set = HashSet::new();
                    hash_set.insert(Value::Function(Expr::Function { param: param.clone(), body: body.clone()}));
                    cache.entry(r)
                        .and_modify(|set| { set.insert(Value::Function(Expr::Function { param: param.clone(), body: body.clone()})); })
                        .or_insert(hash_set);
                }
                Expr::Variable(var) => {
                    if let Some(val) = environment.get(var) {
                        let hash_set = val.clone();
                        cache.entry(r)
                            .and_modify(|set| { 
                                let union = set.union(val).cloned();
                                *set = HashSet::from_iter(union);
                            })
                            .or_insert(hash_set);
                    }
                }
                Expr::Application { func, arg } => {
                    reachable.insert(r);
                    let func_index = self.expr.find_preorder_traversal(func).unwrap();//r + 1;
                    let arg_index = self.expr.find_preorder_traversal(arg).unwrap();
                    reachable.insert(func_index);
                    /*if let Some(_) = cache.get(&func_index) {
                        reachable.insert(arg_index);
                    }*/
                    /*let mut lambda_values = HashSet::new();
                    lambda_values.insert(Value::Function((**func).clone()));*/
                    
                    for lambda_value in cache.get(&func_index).unwrap_or(&HashSet::new()).clone() {
                        reachable.insert(arg_index);
                        let Value::Function(Expr::Function { param, body }) = lambda_value else {
                            continue;
                        };
                        for value in cache.get(&arg_index).unwrap_or(&HashSet::new()).clone() {
                            let body_index = self.expr.find_preorder_traversal(&body).unwrap();
                            reachable.insert(body_index);
                            if environment.get(&param).unwrap_or(&HashSet::new()).contains(&value) {
                                let empty = HashSet::new();
                                let cache_at_body = cache.get(&body_index).unwrap_or(&empty);
                                
                                cache.insert(r, cache_at_body.clone());
                            }
                            let hash_set = HashSet::from_iter([value.clone()]);
                            environment.insert(param.clone(), hash_set);
                        }
                    }
                }
            }
        }
        (reachable, cache, environment)
    }
}