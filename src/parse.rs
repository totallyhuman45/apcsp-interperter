use regex::Regex;


#[derive(Debug)]
#[derive(Clone)]
pub enum Expr {
    Number(i32),
    Float(f64),
    String(String),
    Bool(bool),
    FunctionCall(String, Vec<Expr>),
    List(Vec<Expr>),
    NumOperation(NumOperator),
    BoolOperaton(BoolOperator),
    Var(String),
    Length(Box<Expr>),
    Random(Box<Expr>,Box<Expr>),
    Indexing(Box<Expr>,Box<Expr>),
    InputI(),
    InputS(),
}
#[derive(Debug)]
#[derive(Clone)]
pub enum NumOperator {
    Addition(Box<Expr>, Box<Expr>),
    Subtraction(Box<Expr>, Box<Expr>),
    Multiplication(Box<Expr>, Box<Expr>),
    Division(Box<Expr>, Box<Expr>),
    Modulus(Box<Expr>, Box<Expr>),
}
#[derive(Debug)]
#[derive(Clone)]
pub enum BoolOperator {
    Equal(Box<Expr>, Box<Expr>),
    LessThanOrEqual(Box<Expr>, Box<Expr>),
    GreaterThanOrEqual(Box<Expr>, Box<Expr>),
    LessThan(Box<Expr>, Box<Expr>),
    GreaterThan(Box<Expr>, Box<Expr>),
    NotEqual(Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
}
#[derive(Debug)]
#[derive(Clone)]
pub enum Line {
    Assignment(Expr, Expr),
    Display(Expr),
    Append(Expr, Expr),
    Insert(Expr, Expr,Expr),
    Remove(Expr, Expr),
    Procedure(String,Vec<Expr>,Vec<Line>),
    If(Expr,Vec<Line>,Vec<Line>),
    For(Expr,Vec<Line>),
    ForUntil(Expr,Vec<Line>),
    ForList(Expr,Expr,Vec<Line>),
    Return(Expr),
}


pub fn parse_text(text: &Vec<&str>) -> Vec<Line> {
    let mut code: Vec<Line> = vec![];
    let mut skipto: i32 = -1;
    for (i, x) in text.iter().enumerate() {
        if i as i32 <= skipto{
            continue
        }
        // assignment

        
        let replacex = Regex::new(r"←").unwrap().replace_all(x, "<-");
        let re = Regex::new(r"<-").unwrap();
        if re.is_match(&replacex) {
            if let Some(pos) = replacex.find('<') {
                let slice = &replacex[pos + 2..];
                let slice2 = &replacex[..pos];
                code.push(Line::Assignment(
                    parse_expr(slice2, i as i32 + 1),
                    parse_expr(slice, i as i32 + 1),
                ));
            }
        }
        //DISPLAY(expression)
        let re = Regex::new(r"DISPLAY").unwrap();
        if re.is_match(&x) {
            let re = Regex::new(r"\w+\((.*)\)").unwrap();

            let slice = re
                .captures(&x)
                .expect("how are you here")
                .get(1)
                .expect("group 1 missing")
                .as_str();
            code.push(Line::Display(parse_expr(slice, i as i32 + 1)));
        }
        //APPEND(aList, value)
        let re = Regex::new(r"APPEND").unwrap();
        if re.is_match(&x) {
            let re = Regex::new(r"\w+\((.*?)\)").unwrap();
            let items: Vec<&str> = re
                .captures(&x)
                .and_then(|caps| caps.get(1))
                .map(|m| m.as_str().split(',').collect())
                .unwrap_or_default();
            if items.len() == 2 {
                code.push(Line::Append(parse_expr(items[0], i as i32 + 1),parse_expr(items[1], i as i32 + 1)));
            } else {
                panic!(
                    "to many items supplyed to Append on line: {:?}",
                    i as i32 + 1
                )
            }
        }
        //INSERT(aList, i, value)
        let re = Regex::new(r"INSERT").unwrap();
        if re.is_match(&x) {
            let re = Regex::new(r"\w+\((.*?)\)").unwrap();
            let items: Vec<&str> = re
                .captures(&x)
                .and_then(|caps| caps.get(1))
                .map(|m| m.as_str().split(',').collect())
                .unwrap_or_default();
            if items.len() == 3 {
                code.push(Line::Insert(parse_expr(items[0], i as i32 + 1),parse_expr(items[1], i as i32 + 1),parse_expr(items[2], i as i32 + 1)));
            } else {
                panic!(
                    "to many items supplyed to Insert on line: {:?}",
                    i as i32 + 1
                )
            }
        }
        //REMOVE(aList, i)
        let re = Regex::new(r"REMOVE").unwrap();
        if re.is_match(&x) {
            let re = Regex::new(r"\w+\((.*?)\)").unwrap();
            let items: Vec<&str> = re
                .captures(&x)
                .and_then(|caps| caps.get(1))
                .map(|m| m.as_str().split(',').collect())
                .unwrap_or_default();
            if items.len() == 2 {
                code.push(Line::Remove(parse_expr(items[0], i as i32 + 1),parse_expr(items[1], i as i32 + 1)));
            } else {
                panic!(
                    "to many items supplyed to Remove on line: {:?}",
                    i as i32 + 1
                )
            }
        }
        //RETURN
        let re = Regex::new(r"RETURN").unwrap();
        if re.is_match(&x) {
            let no_statement = re.replace_all(x, "");
            code.push(Line::Return(parse_expr(&no_statement,i as i32 + 1)));
        }

        //REPEAT n TIMES ... END REPEAT
        let re = Regex::new(r"REPEAT(.+)TIMES").unwrap();
        if re.is_match(&x) {
            let re = Regex::new(r"REPEAT(.+)TIMES").unwrap();
            let cond: &str = re
                .captures(&x)
                .expect("how are you here")
                .get(1)
                .expect("group 1 missing")
                .as_str();
            let p: Expr = parse_expr(cond,i as i32 + 1);

            let mut end_index = i + 1; // default

            let re = Regex::new(r"REPEAT(.+)TIMES").unwrap();
            let mut forCount: i32 = 0;
            for (y, b) in text[i+1..].iter().enumerate() {

                if re.is_match(&b) {
                    forCount += 1
                }

                if b.trim() == "END REPEAT" {  // trim spaces
                    if forCount == 0{
                        end_index = i + 1 + y;
                        break;
                    } else{
                        forCount -= 1
                    }
                }
            }
            let mut lines = if end_index > i + 1 {
                parse_text(&text[i+1..end_index].to_vec())
            } else {
                vec![]
            };
            

            code.push(Line::For(p,lines));
            skipto = end_index as i32

        }
        // REPEAT UNTIL condition ... END REPEAT
        let re = Regex::new(r"REPEAT UNTIL(.+)").unwrap();
        if re.is_match(&x) {
            let re = Regex::new(r"REPEAT UNTIL(.+)").unwrap();
            let cond: &str = re
                .captures(&x)
                .expect("how are you here")
                .get(1)
                .expect("group 1 missing")
                .as_str();
            let p: Expr = parse_expr(cond,i as i32 + 1);

            let mut end_index = i + 1; // default

            let re = Regex::new(r"REPEAT UNTIL(.+)").unwrap();
            let mut forCount: i32 = 0;
            for (y, b) in text[i+1..].iter().enumerate() {

                if re.is_match(&b) {
                    forCount += 1
                }

                if b.trim() == "END REPEAT" {  // trim spaces
                    if forCount == 0{
                        end_index = i + 1 + y;
                        break;
                    } else{
                        forCount -= 1
                    }
                }
            }
            let mut lines = if end_index > i + 1 {
                parse_text(&text[i+1..end_index].to_vec())
            } else {
                vec![]
            };
            

            code.push(Line::ForUntil(p,lines));
            skipto = end_index as i32

        }
        //FOR EACH var IN list ... END FOR
        let re = Regex::new(r"FOR EACH(.+)IN(.+)").unwrap();
        if re.is_match(&x) {
            let re = Regex::new(r"FOR EACH(.+)IN(.+)").unwrap();
            let var: &str = re
                .captures(&x)
                .expect("how are you here")
                .get(1)
                .expect("group 1 missing")
                .as_str();
            let p: Expr = parse_expr(var,i as i32 + 1);
            let list: &str = re
                .captures(&x)
                .expect("how are you here")
                .get(2)
                .expect("group 1 missing")
                .as_str();
            let l: Expr = parse_expr(list,i as i32 + 1);

            let mut end_index = i + 1; // default

            let re = Regex::new(r"FOR EACH(.+)IN(.+)").unwrap();
            let mut forCount: i32 = 0;
            for (y, b) in text[i+1..].iter().enumerate() {

                if re.is_match(&b) {
                    forCount += 1
                }

                if b.trim() == "END FOR" {  // trim spaces
                    if forCount == 0{
                        end_index = i + 1 + y;
                        break;
                    } else{
                        forCount -= 1
                    }
                }
            }
            let mut lines = if end_index > i + 1 {
                parse_text(&text[i+1..end_index].to_vec())
            } else {
                vec![]
            };
            

            code.push(Line::ForList(p,l,lines));
            skipto = end_index as i32

        }

        //IF condition THEN ... ELSE ... END IF
        //IF(.+)THEN
        let re = Regex::new(r"IF(.+)THEN").unwrap();
        if re.is_match(&x) {
            let re = Regex::new(r"IF(.+)THEN").unwrap();
            let cond: &str = re
                .captures(&x)
                .expect("how are you here")
                .get(1)
                .expect("group 1 missing")
                .as_str();
            let p: Expr = parse_expr(cond,i as i32 + 1);

            let mut end_index = i + 1; // default
            let mut end_index2 = i + 1; // default

            let re = Regex::new(r"IF(.+)THEN").unwrap();
            let mut ifCount: i32 = 0;
            for (y, b) in text[i+1..].iter().enumerate() {

                if re.is_match(&b) {
                    ifCount += 1
                }

                if b.trim() == "ELSE" {  
                    if ifCount == 0{
                        end_index = i + 1 + y;
                    }
                }
                if b.trim() == "END IF" {  // trim spaces
                    if ifCount == 0{
                        end_index2 = i + 1 + y;
                        break;
                    } else{
                        ifCount -= 1
                    }
                }
            }
            let mut lines = if end_index > i + 1 {
                parse_text(&text[i+1..end_index].to_vec())
            } else {
                vec![]
            };
            let mut lines2 = if end_index2 > i + 1 {
                parse_text(&text[end_index..end_index2].to_vec())
            } else {
                vec![]
            };
            if lines.len() == 0 && lines2.len() != 0{
                lines = lines2;
                lines2 = vec![];
            }

            code.push(Line::If(p,lines, lines2));
            skipto = end_index2 as i32

        }

        //PROCEDURE addTwoNumbers(a, b)
        let re = Regex::new(r"^PROCEDURE\s+(\w+)\(([^)]*)\)$").unwrap();
        if re.is_match(&x) {
            let re = Regex::new(r"^PROCEDURE\s+(\w+)\(([^)]*)\)$").unwrap();
            let items: Vec<&str> = re
                .captures(&x)
                .and_then(|caps| caps.get(2))
                .map(|m| m.as_str().split(',').collect())
                .unwrap_or_default();
            let mut result: Vec<Expr> = vec![];
            //\w+(?=\()
            let re = Regex::new(r"(\w+)\(").unwrap();
            let name: String = re
                .captures(&x)
                .expect("how are you here")
                .get(1)
                .expect("group 1 missing")
                .as_str()
                .to_string();
            if items.len() > 1{
                for t in items {
                    result.push(parse_expr(t, i as i32 + 1))
                }
            } else{
                for t in items {
                    if t != ""{
                        result.push(parse_expr(t, i as i32 + 1));
                    }
                }
            }
            let mut end_index = i + 1; // default
            for (y, b) in text[i+1..].iter().enumerate() {
                if b.trim() == "END PROCEDURE" {  // trim spaces
                    end_index = i + 1 + y;
                    break;
                }
            }
            let lines = if end_index > i + 1 {
                parse_text(&text[i+1..end_index].to_vec())
            } else {
                vec![]
            };

            code.push(Line::Procedure(name, result, lines));
            skipto = end_index as i32
        }
    }
    return code;
}
fn parse_expr(text: &str, line: i32) -> Expr {
    let mut re = Regex::new(r"\s+").unwrap();
    let no_space = re.replace_all(text, "");
    // number
    re = Regex::new(r"^-?\d+$").unwrap();
    if re.is_match(&no_space) {
        return parse_number(text, line);
    }
    //float
    re = Regex::new(r"^\-?[0-9]*\.0*[1-9]+[0-9]*$").unwrap();
    if re.is_match(&no_space) {
        return parse_float(text, line);
    }
    //string
    let re = Regex::new(r#"^"([^"\\]|\\.)*"$"#).unwrap();    
    if re.is_match(&no_space) {
        return parse_string(text, line);
    }
    //function
    let re_function = Regex::new(r"^\w+\(.*\)$").unwrap(); // function call

    if re_function.is_match(&no_space) {
        return parse_function_call(text, line);
    }
    //bool
    if no_space == "True" || no_space == "true"{
        return Expr::Bool(true);
    }
    if no_space == "False" || no_space == "false"{
        return Expr::Bool(false);
    }
    // bool operations
    let re = Regex::new(r"==|>=|<=|!=|>|<|AND|OR|NOT|=|≥|≤|≠").unwrap();
    if re.is_match(&no_space) {
        return parse_bool_operation(text, line);
    }
    //operation
    if has_operator_outside_parentheses(&no_space) {
        return parse_operation(text, line);

    }
    //indexing 
    let re = Regex::new(r"\w+\[\d+\]").unwrap();
    if re.is_match(&no_space) {
        return parse_index(text, line);
    }
    // list
    let re = Regex::new(r"\[?.+\]").unwrap();
    if re.is_match(&no_space) {
        return parse_list(text, line);
    }

    //var
    let re = Regex::new(r"^\w+$").unwrap();
    if re.is_match(&no_space) {
        return Expr::Var(text.trim().to_string());
    }


    let re = Regex::new(r"(.+)").unwrap();
    if re.is_match(&no_space) {
        return parse_expr(trim_outer_parens(text), line) 
    }

    panic!("error on line: {:?}, expresion is not valid {:?}", line, no_space );
}

fn parse_number(text: &str, line: i32) -> Expr {
    return Expr::Number(text.trim().parse().expect(&format!(
        "Failed to parse string to an integer on line {}",
        line
    )));
}

fn parse_float(text: &str, line: i32) -> Expr {
    return Expr::Float(text.trim().parse().expect(&format!(
        "Failed to parse string to an integer on line {}",
        line
    )));
}

fn parse_string(text: &str, _line: i32) -> Expr {
    return Expr::String(text.trim().trim_matches('"').to_string());
}

fn parse_operation(text: &str, line: i32) -> Expr {
    let text = Regex::new(r"MOD").unwrap().replace_all(text, "M");
    let mut peren_count: i32 = 0;

    for (i, z) in text.chars().enumerate() {
        if z == '(' {
            peren_count += 1;
        }
        if z == ')' {
            peren_count -= 1;
        }

        if peren_count == 0 {

            if z == '+' || z == '*' || z == '/' || z == 'M' || (z == '-' && (!Regex::new(r"^-?\d+$").unwrap().is_match(&text.chars().nth((i + 1) as usize).unwrap().to_string())|| text.chars().collect::<Vec<char>>()[(i-1) as usize] != ' '))
            {
                let left = parse_expr(&text[..i], line);
                let right = parse_expr(&text[i + 1..], line);

                return match z {
                    '+' => Expr::NumOperation(NumOperator::Addition(Box::new(left), Box::new(right))),
                    '-' => Expr::NumOperation(NumOperator::Subtraction(Box::new(left), Box::new(right))),
                    '*' => Expr::NumOperation(NumOperator::Multiplication(Box::new(left), Box::new(right))),
                    '/' => Expr::NumOperation(NumOperator::Division(Box::new(left), Box::new(right))),
                    'M' => Expr::NumOperation(NumOperator::Modulus(Box::new(left), Box::new(right))),
                    _ => unreachable!(),
                };
            } // a -1 
        }
    }

    let text = text.trim();
    if text.starts_with('(') && text.ends_with(')') {
        let inner = trim_outer_parens(text);
        return parse_expr(inner, line);
    }

    panic!("Failed to parse operation on line {},{:?}", line,text );
}


fn parse_bool_operation(text: &str, line: i32) -> Expr {

    let text = Regex::new(r"AND").unwrap().replace_all(&text, "&");
    let text = Regex::new(r"OR").unwrap().replace_all(&text, "|");
    let text = Regex::new(r"NOT").unwrap().replace_all(&text, "!");
    let text = Regex::new(r"==").unwrap().replace_all(&text, "=");
    let text = Regex::new(r">=").unwrap().replace_all(&text, "≥");
    let text = Regex::new(r"<=").unwrap().replace_all(&text, "≤");
    let text = Regex::new(r"!=").unwrap().replace_all(&text, "≠");

    let left: Expr;
    let right: Expr;

    let mut peren_count: i32 = 0;
    for (i, z) in text.chars().enumerate() {
        if z == '(' {
            peren_count += 1;
        }
        if z == ')' {
            peren_count -= 1;
        }
        if peren_count == 0 {
            if z == '&'
                || z == '|'
                || z == '='
                || z == '≥'
                || z == '≤'
                || z == '≠'
                || z == '!'
                || z == '>'
                || z == '<'
            {
                if z != '!' {
                    left = parse_expr(&text[..i], line);
                } else {
                    left = Expr::Number(1)
                }
                right = parse_expr(skip_next_char(&text, i).unwrap_or("no right side to bool operation"), line);
                match z {
                    '=' => {
                        return Expr::BoolOperaton(BoolOperator::Equal(
                            Box::new(left),
                            Box::new(right),
                        ))
                    }
                    '≥' => {
                        return Expr::BoolOperaton(BoolOperator::GreaterThanOrEqual(
                            Box::new(left),
                            Box::new(right),
                        ))
                    }
                    '≤' => {
                        return Expr::BoolOperaton(BoolOperator::LessThanOrEqual(
                            Box::new(left),
                            Box::new(right),
                        ))
                    }
                    '≠' => {
                        return Expr::BoolOperaton(BoolOperator::NotEqual(
                            Box::new(left),
                            Box::new(right),
                        ))
                    }
                    '>' => {
                        return Expr::BoolOperaton(BoolOperator::GreaterThan(
                            Box::new(left),
                            Box::new(right),
                        ))
                    }
                    '<' => {
                        return Expr::BoolOperaton(BoolOperator::LessThan(
                            Box::new(left),
                            Box::new(right),
                        ))
                    }
                    '&' => {
                        return Expr::BoolOperaton(BoolOperator::And(
                            Box::new(left),
                            Box::new(right),
                        ))
                    }
                    '!' => return Expr::BoolOperaton(BoolOperator::Not(Box::new(right))),
                    '|' => {
                        return Expr::BoolOperaton(BoolOperator::Or(
                            Box::new(left),
                            Box::new(right),
                        ))
                    }
                    _ => todo!(),
                }
            }
        }
    }
    if text.trim().starts_with('(') && text.trim().ends_with(')') {
        let text = trim_outer_parens(&text);

        return parse_expr(text, line);
    }
    panic!("Failed to parse boolean operation on line {}", line);
}

fn parse_function_call(text: &str, line: i32) -> Expr {
    let re = Regex::new(r"\w+\((.*)\)").unwrap();
    let items: Vec<&str> = re
        .captures(&text)
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().split(',').collect())
        .unwrap_or_default();
    let mut result: Vec<Expr> = vec![];
    //\w+(?=\()
    let re = Regex::new(r"(\w+)\(").unwrap();
    let name: String = re
        .captures(&text)
        .expect(&text)
        .get(1)
        .expect("group 1 missing")
        .as_str()
        .to_string();
    if items.len() > 1{
        for x in items {
            result.push(parse_expr(x, line))
        }
    } else{
        for x in items {
            if x != ""{
                result.push(parse_expr(x, line));
            }
        }
    }
    if name == "LENGTH"{
        return Expr::Length(Box::new(result.get(0).unwrap().clone()));
    }
    if name == "RANDOM"{
        return Expr::Random(Box::new(result.get(0).unwrap().clone()),Box::new(result.get(1).unwrap().clone()));
    }
    if name == "INPUTI"{
        return Expr::InputI();
    }
    if name == "INPUTST"{
        return Expr::InputS();
    }
    return Expr::FunctionCall(name, result);
}
fn parse_list(text: &str, line: i32) -> Expr {
    if text.trim() == "[]"{
        return Expr::List(vec![]);
    }

    let list: Vec<&str> = trim_outer_brack(text).split(',').collect();
    let mut result: Vec<Expr> = vec![];

    for x in list {
        result.push(parse_expr(x, line))
    }
    return Expr::List(result);
}
fn parse_index(text: &str, line: i32) -> Expr {
    if let Some(pos) = text.find('[') {
        let slice = trim_outer_brack(&text[pos + 1..]);
        let slice2 = &text[..pos];
        return Expr::Indexing(Box::new(parse_expr(slice2, line)),Box::new(parse_expr(slice, line)));
    }
    panic!();
}

fn trim_outer_parens(s: &str) -> &str {
    let s = s.trim_start_matches(|c| c == ' '); // temporary trim spaces start
    let s = s.strip_prefix('(').unwrap_or(s);
    let s = s.trim_end_matches(|c| c == ' '); // temporary trim spaces end
    let s = s.strip_suffix(')').unwrap_or(s);

    s
}
fn trim_outer_brack(s: &str) -> &str {
    let s = s.trim_start_matches(|c| c == ' '); // temporary trim spaces start
    let s = s.strip_prefix('[').unwrap_or(s);
    let s = s.trim_end_matches(|c| c == ' '); // temporary trim spaces end
    let s = s.strip_suffix(']').unwrap_or(s);

    s
}
fn skip_next_char(text: &str, current_byte_index: usize) -> Option<&str> {


    let next_byte_index = text[current_byte_index..]
        .chars()
        .next()? 
        .len_utf8() + current_byte_index;

    Some(&text[next_byte_index..])
}
fn has_operator_outside_parentheses(s: &str) -> bool {
    let mut depth = 0;
    let mut prev_char = ' ';
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '(' => depth += 1,
            ')' => if depth > 0 { depth -= 1 },
            '+' | '*' | '/' => if depth == 0 { return true }, 
            '-' => {
                if depth == 0 || prev_char != '(' { 
                    return true;
                }
            },
            'M' => {
                if depth == 0 {
                    // Check for "MOD"
                    let mut peeked = chars.clone();
                    if peeked.next() == Some('O') && peeked.next() == Some('D') {
                        return true;
                    }
                }
            },
            _ => {}
        }
        prev_char = c;
    }

    false
}
