use regex::Regex;
mod parse;
use std::collections::HashMap;
use rand::Rng;
use std::fs;
use std::panic;
use std::io;

#[derive(Debug)]
#[derive(Clone)]
#[derive(PartialEq)]
pub enum Value{
    Int(i32),
    Float(f64),
    Bool(bool),
    String(String),
    List(Vec<Value>)
}
use std::env;

fn main() -> std::io::Result<()> {

    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <filename>", args[0]);
        std::process::exit(1);
    }

    let filename = &args[1];
    let content = fs::read_to_string(filename)?;
    let lines: Vec<&str> = content.lines().collect();
    
    interpriter(&parse::parse_text(&lines));
    Ok(())
}


fn interpriter(Code: &Vec<parse::Line> ) {
    let mut functionsNames: Vec<String> = vec![];
    let mut functions: Vec<parse::Line> = vec![];

    
    //memory.insert("x".to_string(), Value::Int(3));

    for x in Code{
        match x{
            parse::Line::Procedure(t,j,i) => {
                functionsNames.push(t.clone());
                functions.push(x.clone());

            },
            _ => (),
        }
    }
    //println!("{:#?}", functions);
    for (i,x) in functionsNames.iter().enumerate(){
        if x == "start"{
            codeExe(&functions[i],&functions,&functionsNames,vec![]);
        }
    }
    
}


fn codeExe(Procedure: &parse::Line, functions: &Vec<parse::Line>, functionsNames: &Vec<String>,Inputs: Vec<Value>) -> Value{
    let mut localMemory:HashMap<String, Value> = HashMap::new();
    let name: String;
    let inputsNames: Vec<parse::Expr>;
    let code: Vec<parse::Line>;

    match Procedure{
        parse::Line::Procedure(t,j,i) => {
            name = t.to_string();
            inputsNames = j.clone();
            code = i.clone();
        },
        _ => panic!("this function does not exist {:?}", Procedure),
    }

    for (i,x) in inputsNames.iter().enumerate(){
        let t = match x {
            parse::Expr::Var(t) => t,
            _ => panic!("input names need to be varbles")
        };
        localMemory.insert(t.to_string(),Inputs[i].clone());
    }
    //println!("{:#?}", localMemory);
    //println!("{:#?}", code);
    //println!("{}", "___________________________________");
    for x in code{
        let p = runLine(x,functions,functionsNames,&mut localMemory);
        if p != None{
           return p.unwrap();
        }
    }


    //println!("{:#?}", ExprExe(&parse::Expr::Indexing(Box::new(parse::Expr::List(vec![parse::Expr::Number(1),parse::Expr::Number(2),parse::Expr::Number(3)])),Box::new(parse::Expr::Number(0))),functions,functionsNames,Memory));
    //println!("{:#?}", ExprExe(&parse::Expr::InputS(),functions,functionsNames,Memory,&mut localMemory));
    //println!("{}", "");
    //println!("{}", "___________________________________");

    //println!("{:#?}", localMemory);
    Value::Int(2)    
}


fn runLine(line: parse::Line, functions: &Vec<parse::Line>, functionsNames: &Vec<String>, localMemory: &mut HashMap<String, Value>) -> Option<Value>{
    match line{
        parse::Line::Assignment(parse::Expr::Var(t),y)=>{
            let result_value = ExprExe(&y, functions, functionsNames, localMemory);
            localMemory.insert(t,result_value);
        },
        parse::Line::Display(t)=> {
            let result_value = ExprExe(&t, functions, functionsNames, localMemory);
            displayVal(&result_value);
            
        },
        parse::Line::Append(parse::Expr::Var(t),y)=>{
            let appending_value = ExprExe(&y, functions, functionsNames, localMemory);
            match localMemory.get_mut(&t).unwrap(){
                Value::List(x) => x.push(appending_value),
                _ => panic!("can only append on lists"),
            };
        },
        parse::Line::Insert(parse::Expr::Var(t),parse::Expr::Number(y),z)=>{
            let inseter = ExprExe(&z, functions, functionsNames,  localMemory);
            match localMemory.get_mut(&t).unwrap(){
                Value::List(x) => x.insert(y as usize ,inseter),
                _ => panic!("can only insert on lists"),
            };
        },
        parse::Line::Remove(parse::Expr::Var(t),parse::Expr::Number(y))=>{
            match localMemory.get_mut(&t).unwrap(){
                Value::List(x) => x.remove(y as usize),
                _ => panic!("can only remove on lists"),
            };
        },
        parse::Line::If(x,y,z) => {
            let cond = ExprExe(&x, functions, functionsNames,  localMemory);
            match cond{
                Value::Bool(x) => {
                    if x{
                        for x in y{
                            let p = runLine(x,functions,functionsNames, localMemory);
                            if p != None{
                                return p
                            }
                        } 
                    } else {
                        for x in z{
                            let p = runLine(x,functions,functionsNames, localMemory);
                            if p != None{
                                return p
                            }
                        } 
                    }

                },
                _ => panic!("can only use conditons in if statements"),
            };
        }
        parse::Line::For(x,y) => {
            let num = ExprExe(&x, functions, functionsNames,  localMemory);
            match num {
                Value::Int(x) => {
                    for i in 1..=x {
                        for t in &y{
                            let p = runLine(t.clone(),functions,functionsNames, localMemory);
                            if p != None{
                                return p
                            }
                        } 
                    }
                },
                _ => panic!("can only loop on int"),
            };
            
        },
        parse::Line::ForUntil(x,y) => {
            let mut cond = ExprExe(&x, functions, functionsNames,  localMemory);
            let mut condex = match cond {
                Value::Bool(x) => x,
                _ => panic!("can only loop on conditons"),
            };
            while condex {
                for t in &y{
                    let p = runLine(t.clone(),functions,functionsNames, localMemory);
                    if p != None{
                        return p
                    }
                    cond = ExprExe(&x, functions, functionsNames,  localMemory);
                    condex = match cond {
                        Value::Bool(x) => x,
                        _ => panic!("can only loop on conditons"),
                    };
                } 
            }
            
        },
        parse::Line::ForList(parse::Expr::Var(y),x,z) => {
            let num = ExprExe(&x, functions, functionsNames,  localMemory);
            match num {
                Value::List(x) => {
                    for i in 0..x.len() {
                        localMemory.insert(y.clone(),x[i].clone());
                        for t in &z{
                            let p = runLine(t.clone(),functions,functionsNames, localMemory);
                            if p != None{
                                return p
                            }
                        } 
                    }
                },
                _ => panic!("can only loop on a list"),
            };
            
        },
        parse::Line::Return(x)=> return Some(ExprExe(&x, functions, functionsNames,  localMemory)),
        _ => todo!(),
    }
    None
}
 

fn ExprExe(Expresion: &parse::Expr, functions: &Vec<parse::Line>, functionsNames: &Vec<String>, localMemory:&mut  HashMap<String, Value>) -> Value{
    match Expresion.clone(){
        parse::Expr::Number(x) => 
        {
            return Value::Int(x as i32);
        },
        parse::Expr::Float(x) => 
        {
            return Value::Float(x as f64);
        },
        parse::Expr::String(x) => 
        {
            return Value::String(x.to_string());
        },
        parse::Expr::Bool(x) => 
        {
            return Value::Bool(x);
        },
        parse::Expr::FunctionCall(x,y) => 
        {   
            let mut function: parse::Line = parse::Line::Return(parse::Expr::Number(1));
            for (i,t) in functionsNames.iter().enumerate(){
                if t == &x {
                    function = functions[i].clone();
                }
            }
            let mut inputs: Vec<Value> = vec![];
            for t in y{
                inputs.push(ExprExe(&t,functions,functionsNames,localMemory));
            }

            return codeExe(&function,functions,functionsNames,inputs);
        },
        parse::Expr::List(x) => 
        {
            let mut result: Vec<Value> = vec![];
            for t in x{
                result.push(ExprExe(&t,functions,functionsNames,localMemory));
            }
            return Value::List(result);
        },
        parse::Expr::NumOperation(x) => 
        {

            match x {
                parse::NumOperator::Addition(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Int(o + p),
                                Value::Float(p)=> return Value::Float(o as f64 + p),
                                _ => panic!("cannot add values of these types")
                            }
                        }, 
                        Value::Float(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Float(o + p as f64),
                                Value::Float(p)=> return Value::Float(o + p),
                                _ => panic!("cannot add values of these types")
                            }
                        },
                        _ => panic!("cannot add values of these types")
                    }

                },
                parse::NumOperator::Multiplication(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Int(o * p),
                                Value::Float(p)=> return Value::Float(o as f64 * p),
                                _ => panic!("cannot multiply values of these types")
                            }
                        }, 
                        Value::Float(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Float(o * p as f64),
                                Value::Float(p)=> return Value::Float(o * p),
                                _ => panic!("cannot multiply values of these types")
                            }
                        },
                        _ => panic!("cannot multiply values of these types")
                    }

                },
                parse::NumOperator::Subtraction(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Int(o - p),
                                Value::Float(p)=> return Value::Float(o as f64 - p),
                                _ => panic!("cannot subtract values of these types")
                            }
                        }, 
                        Value::Float(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Float(o - p as f64),
                                Value::Float(p)=> return Value::Float(o - p),
                                _ => panic!("cannot subtract values of these types")
                            }
                        },
                        _ => panic!("cannot subtract values of these types")
                    }

                },
                parse::NumOperator::Division(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Int(o / p),
                                Value::Float(p)=> return Value::Float(o as f64 / p),
                                _ => panic!("cannot Divide of these types")
                            }
                        }, 
                        Value::Float(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Float(o / p as f64),
                                Value::Float(p)=> return Value::Float(o / p),
                                _ => panic!("cannot Divide values of these types")
                            }
                        },
                        _ => panic!("cannot Divide values of these types")
                    }

                },
                parse::NumOperator::Modulus(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Int(o % p),
                                _ => panic!("cannot modulus of these types")
                            }
                        }, 
                        _ => panic!("cannot modulus values of these types")
                    }

                },
                _ => todo!(),
            }
            return Value::String("no".to_string());
        },
        parse::Expr::BoolOperaton(x) =>{
            match x {
                parse::BoolOperator::Equal(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o == p),
                                Value::Float(p)=> return Value::Bool(o as f64 == p),
                                _ => panic!("cannot compare values of these types")
                            }
                        }, 
                        Value::Float(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o == p as f64),
                                Value::Float(p)=> return Value::Bool(o == p),
                                _ => panic!("cannot compare values of these types")
                            }
                        },
                        Value::String(o)=>{
                            match v{
                                Value::String(p)=> return Value::Bool(o == p),
                                _ => panic!("cannot compare values of these types")
                            }
                        },
                        _ => panic!("cannot compare values of these types")
                    }

                },
                parse::BoolOperator::LessThanOrEqual(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o <= p),
                                Value::Float(p)=> return Value::Bool(o as f64 <= p),
                                _ => panic!("cannot compare values of these types")
                            }
                        }, 
                        Value::Float(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o <= p as f64),
                                Value::Float(p)=> return Value::Bool(o <= p),
                                _ => panic!("cannot compare values of these types")
                            }
                        },
                        _ => panic!("cannot compare values of these types")
                    }

                },
                parse::BoolOperator::GreaterThanOrEqual(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o >= p),
                                Value::Float(p)=> return Value::Bool(o as f64 >= p),
                                _ => panic!("cannot compare values of these types")
                            }
                        }, 
                        Value::Float(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o >= p as f64),
                                Value::Float(p)=> return Value::Bool(o >= p),
                                _ => panic!("cannot compare values of these types")
                            }
                        },
                        _ => panic!("cannot compare values of these types")
                    }

                },
                parse::BoolOperator::LessThan(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o < p),
                                Value::Float(p)=> return Value::Bool((o as f64) < p),
                                _ => panic!("cannot compare values of these types")
                            }
                        }, 
                        Value::Float(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o < p as f64),
                                Value::Float(p)=> return Value::Bool(o < p),
                                _ => panic!("cannot compare values of these types")
                            }
                        },
                        _ => panic!("cannot compare values of these types")
                    }

                },
                parse::BoolOperator::LessThan(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o < p),
                                Value::Float(p)=> return Value::Bool((o as f64) < p),
                                _ => panic!("cannot compare values of these types")
                            }
                        }, 
                        Value::Float(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o < p as f64),
                                Value::Float(p)=> return Value::Bool(o < p),
                                _ => panic!("cannot compare values of these types")
                            }
                        },
                        _ => panic!("cannot compare values of these types")
                    }

                },
                parse::BoolOperator::GreaterThan(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o > p),
                                Value::Float(p)=> return Value::Bool(o as f64 > p),
                                _ => panic!("cannot compare values of these types")
                            }
                        }, 
                        Value::Float(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o > p as f64),
                                Value::Float(p)=> return Value::Bool(o > p),
                                _ => panic!("cannot compare values of these types")
                            }
                        },
                        _ => panic!("cannot compare values of these types")
                    }

                },
                parse::BoolOperator::NotEqual(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Int(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o != p),
                                Value::Float(p)=> return Value::Bool(o as f64 != p),
                                _ => panic!("cannot compare values of these types")
                            }
                        }, 
                        Value::Float(o)=>{
                            match v{
                                Value::Int(p)=> return Value::Bool(o != p as f64),
                                Value::Float(p)=> return Value::Bool(o != p),
                                _ => panic!("cannot compare values of these types")
                            }
                        },
                        Value::String(o)=>{
                            match v{
                                Value::String(p)=> return Value::Bool(o != p),
                                _ => panic!("cannot compare values of these types")
                            }
                        },
                        _ => panic!("cannot compare values of these types")
                    }

                },
                parse::BoolOperator::And(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Bool(o)=>{
                            match v{
                                Value::Bool(p)=> return Value::Bool(o && p),
                                _ => panic!("cannot compare values of these types")
                            }
                        }, 
                        _ => panic!("cannot compare values of these types")
                    }

                },
                parse::BoolOperator::Or(t,v) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    let v = ExprExe(&v,functions,functionsNames,localMemory);
                    match b{
                        Value::Bool(o)=>{
                            match v{
                                Value::Bool(p)=> return Value::Bool(o || p),
                                _ => panic!("cannot compare values of these types")
                            }
                        }, 
                        _ => panic!("cannot compare values of these types")
                    }

                },
                parse::BoolOperator::Not(t) =>{
                    let b = ExprExe(&t,functions,functionsNames,localMemory);
                    match b{
                        Value::Bool(o)=>return Value::Bool(!o), 
                        _ => panic!("cannot compare values of these types")
                    }

                },
                _ => todo!(),
            }
        }
        parse::Expr::Var(x) => 
        {
            match localMemory.get(&x) {
                Some(t) => return t.clone(),
                None => panic!("this varble does not exist {:?}", x),
            }
        },
        parse::Expr::Length(x) => 
        {

            match ExprExe(&x,functions,functionsNames,localMemory) {
                Value::List(x) => return Value::Int(x.len() as i32),
                _ => panic!("can only get the length of a list insted got {:?}",x),
            }
        },
        parse::Expr::Random(x,y) => 
        {
            let mut rng = rand::thread_rng();

            let t  = match *x {
                parse::Expr::Number(p) => p,
                _ => panic!("can only generate random nubers out of intgers"),
            };
            let u  = match *y {
                parse::Expr::Number(p) => p,
                _ => panic!("can only generate random nubers out of intgers"),
            };

            return Value::Int(rng.gen_range(t..u));
        },
        parse::Expr::Indexing(x,y) => 
        {
            let u  = match ExprExe(&y,functions,functionsNames,localMemory) {
                Value::Int(p) => p,
                _ => panic!("can only index by a intger"),
            };
            match ExprExe(&x,functions,functionsNames,localMemory) {
                Value::List(t) => 
                {
                    return t[u as usize].clone();

                },
                _ => panic!("can only index on list"),
            }
        },
        parse::Expr::InputI() =>
        {
            let mut input_string = String::new();
            io::stdin().read_line(&mut input_string).expect("Failed to read line");
            let number: i32 = input_string.trim() .parse().expect("Input is not a valid integer");
            return Value::Int(number);
        },
        parse::Expr::InputS() =>
        {
            let mut input_string = String::new();
            io::stdin().read_line(&mut input_string).expect("Failed to read line");
            return Value::String(input_string.trim().to_string());
        },
        _ => todo!(),



    }
}



fn displayVal(v:&Value){
    match v.clone(){
        Value::Int(p) => print!("{:?}",p),
        Value::Float(p) => print!("{:?}",p),
        Value::Bool(p) => print!("{:?}",p),
        Value::String(p) => print!("{}",p.replace("\\n", "\n")),
        Value::List(p) =>{
            print!("[");
            for (i,x) in p.iter().enumerate(){
                displayVal(&x);
                if i != p.len()-1{
                    print!(",");
                }
            }
            print!("]");
        },
    }
}