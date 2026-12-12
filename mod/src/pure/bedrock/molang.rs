//! Compiled, bounded Molang expressions.
use std::fmt;

/// Values supplied by the animation host. Unknown names should return zero.
pub trait MolangContext {
    fn query(&self, name: &str) -> f64;
    fn variable(&self, name: &str) -> f64;
    fn set_variable(&mut self, name: &str, value: f64);
    /// Return a pseudorandom value in the interval [0, 1).
    fn random(&mut self) -> f64;
}
/// A compile error with a byte offset into the input.
#[derive(Debug, Clone, PartialEq)]
pub struct MolangError { pub offset: usize, pub message: String }
impl fmt::Display for MolangError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{} at byte {}", self.message, self.offset) }
}
impl std::error::Error for MolangError {}

#[derive(Debug, Clone, PartialEq)]
enum Node {
    Number(f64), Name(String), Unary(char, Box<Node>), Binary(&'static str, Box<Node>, Box<Node>),
    If(Box<Node>, Box<Node>, Box<Node>), Assign(String, Box<Node>), Call(String, Vec<Node>),
}
/// A compiled expression. Evaluation does not allocate internally.
#[derive(Debug, Clone, PartialEq)]
pub struct Program { statements: Vec<Node>, queries: Vec<String> }
impl Program {
    /// Query names referenced by this program, including the `query.` prefix.
    pub fn queries(&self) -> &[String] { &self.queries }
    /// Evaluate the compiled program with the supplied context.
    pub fn eval(&self, ctx: &mut dyn MolangContext) -> f64 {
        let mut result = 0.0;
        for node in &self.statements { result = eval(node, ctx); }
        result
    }
}
fn eval(n: &Node, c: &mut dyn MolangContext) -> f64 {
    match n {
        Node::Number(x) => *x,
        Node::Name(s) => if s.starts_with("query.") { c.query(s) } else { c.variable(s) },
        Node::Unary(op, a) => { let x = eval(a,c); if *op == '-' { -x } else { (x == 0.0) as u8 as f64 } },
        Node::Assign(s, a) => { let x = eval(a,c); c.set_variable(s,x); x },
        Node::If(a,b,d) => if eval(a,c) != 0.0 { eval(b,c) } else { eval(d,c) },
        Node::Binary(op,a,b) => {
            let x = eval(a,c);
            if *op == "&&" && x == 0.0 { return 0.0; }
            if *op == "||" && x != 0.0 { return 1.0; }
            // Context returns zero for absent values; null-coalescing uses zero as fallback.
            if *op == "??" && x != 0.0 { return x; }
            let y = eval(b,c);
            match *op {
                "+" => x+y, "-" => x-y, "*" => x*y, "/" => if y == 0.0 { x } else { x/y }, "%" => if y == 0.0 { x } else { x%y },
                "<" => (x<y) as u8 as f64, "<=" => (x<=y) as u8 as f64, ">" => (x>y) as u8 as f64, ">=" => (x>=y) as u8 as f64,
                "==" => ((x-y).abs()<0.00001) as u8 as f64, "!=" => ((x-y).abs()>=0.00001) as u8 as f64,
                "&&" | "||" => (y!=0.0) as u8 as f64, "??" => y, _ => 0.0,
            }
        }
        Node::Call(name,args) => {
            let mut v = [0.0; 3];
            for (i, arg) in args.iter().enumerate() { v[i] = eval(arg,c); }
            let [a,b,d] = v;
            match name.as_str() {
                "sin" => a.to_radians().sin(), "cos" => a.to_radians().cos(),
                "asin" => a.clamp(-1.0,1.0).asin(), "acos" => a.clamp(-1.0,1.0).acos(), "atan" => a.atan(), "atan2" => a.atan2(b),
                "abs" => a.abs(), "ceil" => a.ceil(), "floor" => a.floor(), "round" => (a+0.5).floor(), "trunc" => a.trunc(),
                "clamp" => a.max(b).min(d), "exp" => a.exp(), "ln" => a.ln(), "pow" => a.powf(b), "sqrt" => a.sqrt(),
                "max" => a.max(b), "min" => a.min(b), "mod" => if b == 0.0 { a } else { a%b }, "pi" => std::f64::consts::PI,
                "lerp" => a+(b-a)*d, "min_angle" => (a+180.0).rem_euclid(360.0)-180.0,
                "lerprotate" => a+((b-a+180.0).rem_euclid(360.0)-180.0)*d,
                "hermite_blend" => a*a*(3.0-2.0*a),
                "random" => a+c.random()*(b-a), "random_integer" => (a+c.random()*(b-a+1.0)).floor(),
                "die_roll" | "die_roll_integer" => { let mut sum=0.0; for _ in 0..(a.max(0.0).min(4096.0) as usize) { let r=b+c.random()*(d-b+if name=="die_roll_integer" {1.0} else {0.0}); sum += if name=="die_roll_integer" {r.floor()} else {r}; } sum },
                _ => 0.0,
            }
        }
    }
}
struct Parser<'a> { src: &'a str, pos: usize, queries: Vec<String> }
impl<'a> Parser<'a> {
    fn error(&self, message: &str) -> MolangError { MolangError { offset:self.pos, message:message.into() } }
    fn ws(&mut self) { while self.src.as_bytes().get(self.pos).is_some_and(u8::is_ascii_whitespace) { self.pos+=1; } }
    fn take(&mut self, s: &str) -> bool { self.ws(); if self.src[self.pos..].starts_with(s) { self.pos+=s.len(); true } else { false } }
    fn expr(&mut self, min: u8, depth: usize) -> Result<Node,MolangError> {
        if depth > 64 { return Err(self.error("expression nesting exceeds 64")); }
        self.ws();
        let mut node = if self.take("-") { Node::Unary('-',Box::new(self.expr(9,depth+1)?)) }
        else if self.take("!") { Node::Unary('!',Box::new(self.expr(9,depth+1)?)) }
        else if self.take("(") { let n=self.expr(0,depth+1)?; if !self.take(")") { return Err(self.error("expected ')'")); } n }
        else {
            self.ws(); let start=self.pos;
            while self.src.as_bytes().get(self.pos).is_some_and(|b| b.is_ascii_alphanumeric() || *b==b'_' || *b==b'.') { self.pos+=1; }
            if start==self.pos { return Err(self.error("expected value")); }
            let word=&self.src[start..self.pos];
            if let Ok(n)=word.parse::<f64>() { Node::Number(n) } else {
                let name=word.to_ascii_lowercase();
                if self.take("(") {
                    let Some(short)=name.strip_prefix("math.") else { return Err(MolangError { offset:start,message:"unknown function".into() }); };
                    let arity=match short { "pi"=>0, "sin"|"cos"|"asin"|"acos"|"atan"|"abs"|"ceil"|"floor"|"round"|"trunc"|"exp"|"ln"|"sqrt"|"min_angle"|"hermite_blend"=>1, "atan2"|"pow"|"max"|"min"|"mod"|"random"|"random_integer"=>2, "clamp"|"lerp"|"lerprotate"|"die_roll"|"die_roll_integer"=>3, _=>return Err(MolangError { offset:start,message:"unknown function".into() }) };
                    let mut args=Vec::new();
                    if !self.take(")") { loop { args.push(self.expr(0,depth+1)?); if self.take(")") { break; } if !self.take(",") { return Err(self.error("expected ',' or ')'")); } } }
                    if args.len()!=arity { return Err(MolangError { offset:start,message:"wrong number of arguments".into() }); }
                    Node::Call(short.into(),args)
                } else {
                    let name = if let Some(s)=name.strip_prefix("q.") { format!("query.{s}") } else if let Some(s)=name.strip_prefix("v.") { format!("variable.{s}") } else if let Some(s)=name.strip_prefix("t.") { format!("temp.{s}") } else if let Some(s)=name.strip_prefix("c.") { format!("context.{s}") } else { name };
                    if name == "math.pi" { Node::Number(std::f64::consts::PI) } else {
                    if !name.contains('.') { return Err(MolangError {offset:start,message:"invalid identifier".into()}); }
                    if name.starts_with("query.") && !self.queries.contains(&name) { self.queries.push(name.clone()); }
                    Node::Name(name)
                    }
                }
            }
        };
        loop {
            self.ws();
            if min==0 && self.src[self.pos..].starts_with('?') && !self.src[self.pos..].starts_with("??") {
                self.pos+=1; let yes=self.expr(0,depth+1)?; if !self.take(":") { return Err(self.error("expected ':'")); } let no=self.expr(0,depth+1)?; node=Node::If(Box::new(node),Box::new(yes),Box::new(no)); continue;
            }
            let rest=&self.src[self.pos..];
            let (op,prec) = [ ("??",1),("||",2),("&&",3),("==",4),("!=",4),("<=",5),(">=",5),("<",5),(">",5),("+",6),("-",6),("*",7),("/",7),("%",7) ].into_iter().find(|(s,_)| rest.starts_with(s)).unwrap_or(("",0));
            if prec==0 || prec<min { break; }
            self.pos+=op.len(); let right=self.expr(prec+1,depth+1)?;
            node=Node::Binary(op,Box::new(node),Box::new(right));
        }
        if min==0 && self.take("=") {
            if let Node::Name(name)=node { if !name.starts_with("variable.") && !name.starts_with("temp.") { return Err(self.error("assignment requires a variable")); } node=Node::Assign(name,Box::new(self.expr(0,depth+1)?)); } else { return Err(self.error("assignment requires a variable")); }
        }
        Ok(node)
    }
}
/// Compile an expression once for repeated evaluation.
pub fn compile(src: &str) -> Result<Program,MolangError> {
    if src.len()>4096 { return Err(MolangError {offset:4096,message:"expression exceeds 4096 bytes".into()}); }
    let mut p=Parser {src,pos:0,queries:Vec::new()}; let mut statements=Vec::new();
    loop {
        p.ws(); if p.pos==src.len() { break; }
        let returning = p.src[p.pos..].get(..6).is_some_and(|s| s.eq_ignore_ascii_case("return")) && p.src.as_bytes().get(p.pos+6).is_none_or(|b| !b.is_ascii_alphanumeric() && *b!=b'_');
        if returning { p.pos+=6; }
        let node = p.expr(0,0)?;
        // Left-associative chains can be deep even when parser nesting is shallow.
        let mut pending = vec![(&node, 1usize)];
        while let Some((item, depth)) = pending.pop() {
            if depth > 64 { return Err(p.error("expression depth exceeds 64")); }
            match item {
                Node::Unary(_, a) | Node::Assign(_, a) => pending.push((a, depth + 1)),
                Node::Binary(_, a, b) => { pending.push((a, depth + 1)); pending.push((b, depth + 1)); }
                Node::If(a, b, c) => { pending.push((a, depth + 1)); pending.push((b, depth + 1)); pending.push((c, depth + 1)); }
                Node::Call(_, args) => for arg in args { pending.push((arg, depth + 1)); },
                Node::Number(_) | Node::Name(_) => {}
            }
        }
        statements.push(node);
        p.ws(); if p.pos==src.len() { break; }
        if !p.take(";") { return Err(p.error("expected ';'")); }
        if returning { break; }
    }
    Ok(Program { statements,queries:p.queries })
}
