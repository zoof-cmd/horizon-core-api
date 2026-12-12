use horizon_core_api_pure::bedrock::molang::{compile, MolangContext};
use std::collections::HashMap;
#[derive(Default)]
struct Context { values: HashMap<String,f64> }
impl MolangContext for Context {
    fn query(&self,n:&str)->f64 { *self.values.get(n).unwrap_or(&0.0) }
    fn variable(&self,n:&str)->f64 { *self.values.get(n).unwrap_or(&0.0) }
    fn set_variable(&mut self,n:&str,v:f64) { self.values.insert(n.into(),v); }
    fn random(&mut self)->f64 { 0.5 }
}
fn run(s:&str)->f64 { compile(s).unwrap().eval(&mut Context::default()) }
#[test]
fn expressions() {
    assert_eq!(run("1 + 2 * 3"),7.0);
    assert_eq!(run("1 ? 2 : 3"),2.0);
    assert_eq!(run("0 ?? 4"),4.0);
    assert_eq!(run("5 / 0"),5.0);
    assert_eq!(run("v.a = 2; return V.A * 3;"),6.0);
    assert_eq!(run("q.missing"),0.0);
    assert!((run("math.sin(90)+math.cos(180)")).abs()<1e-10);
    assert_eq!(run("math.clamp(5,0,3)"),3.0);
    assert_eq!(run("math.lerp(2,6,0.25)"),3.0);
    assert_eq!(run("math.hermite_blend(0.5)"),0.5);
    assert_eq!(run("math.min_angle(270)"),-90.0);
    assert_eq!(compile("Q.Anim_Time + query.anim_time").unwrap().queries(), &["query.anim_time"]);
}
#[test]
fn actual_animations() {
    let mut c=Context::default(); c.values.insert("query.anim_time".into(),1.0); c.values.insert("variable.pitch".into(),7.0);
    // sin(45-90) = -sqrt(2)/2.
    assert!((compile("2.2 * math.sin((360/8) * query.anim_time - 90)").unwrap().eval(&mut c)+2.2*2.0_f64.sqrt()/2.0).abs()<1e-10);
    // cos(360 degrees)=1; 8+1.5=9.5.
    assert!((compile("8+math.cos(query.anim_time*360)*1.5").unwrap().eval(&mut c)-9.5).abs()<1e-10);
    // -1*36=-36; pitch is 7.
    assert_eq!(compile("-query.anim_time*36").unwrap().eval(&mut c),-36.0);
    assert_eq!(compile("variable.pitch").unwrap().eval(&mut c),7.0);
}
#[test]
fn errors_and_limits() {
    assert_eq!(compile("math.nope(1)").unwrap_err().offset,0);
    assert_eq!(compile("1 + )").unwrap_err().offset,4);
    assert!(compile(&format!("{}1{}", "(".repeat(65), ")".repeat(65))).is_err());
    assert!(compile(&"1".repeat(4097)).is_err());
}
#[test]
fn pi_is_a_constant() {
    // GeckoLib exposes math.pi without parentheses; 2 * pi.
    assert!((run("2 * math.pi") - 2.0 * std::f64::consts::PI).abs() < 1e-12);
}
