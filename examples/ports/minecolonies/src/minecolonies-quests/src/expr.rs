//! `triggerOrder` expressions such as `(1 || 2) && 3`, and the NBT-style matcher triggers use.
//!
//! The parser is a literal port of `QuestJsonListener.parseTriggerOrder`: it reads tokens right to
//! left and builds a binary tree with its own precedence rules. The tree shape matters, because
//! the order in which `AND` collects trigger results decides which citizen becomes the quest
//! giver and which become participants 1, 2, ...

use serde_json::Value;

/// A parsed `triggerOrder`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    nodes: Vec<Node>,
    root: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    expression: String,
    a: Option<usize>,
    b: Option<usize>,
    parent: Option<usize>,
}

pub const OR: &str = "||";
pub const AND: &str = "&&";
pub const NOT: &str = "!";

/// Java's `split("((?<=\\w)|(?=\\w)|(?<=[)(])|(?=[)(]))")` after removing whitespace: every word
/// character and every parenthesis is its own token; other runs (`||`, `&&`, `!`) stay together.
pub fn tokenize(order: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut run = String::new();
    for c in order.chars().filter(|c| !c.is_whitespace()) {
        if c.is_alphanumeric() || c == '_' || c == '(' || c == ')' {
            if !run.is_empty() {
                out.push(std::mem::take(&mut run));
            }
            out.push(c.to_string());
        } else {
            run.push(c);
        }
    }
    if !run.is_empty() {
        out.push(run);
    }
    out
}

/// Parses an order for `trigger_count` triggers. Errors where Java logs an error (count mismatch)
/// or would throw.
pub fn parse(order: &str, trigger_count: usize) -> Result<Expr, String> {
    let values = tokenize(order);
    let mut types: Vec<&str> = Vec::new();
    for v in &values {
        if v.parse::<i32>().is_ok() && !types.contains(&v.as_str()) {
            types.push(v);
        }
    }
    if types.len() != trigger_count {
        return Err("Mismatch number of triggers in order".to_owned());
    }
    if values.is_empty() {
        return Err("empty order".to_owned());
    }
    let mut nodes: Vec<Node> = Vec::new();
    let new = |nodes: &mut Vec<Node>, e: &str| {
        nodes.push(Node {
            expression: e.to_owned(),
            a: None,
            b: None,
            parent: None,
        });
        nodes.len() - 1
    };
    let mut tree: Option<usize> = None;
    let mut depth = [0usize; 100];
    let mut current: isize = 0;
    let bad = || "malformed trigger order".to_owned();
    for arg in values.iter().rev() {
        match arg.as_str() {
            "(" => {
                let idx = usize::try_from(current).map_err(|_| bad())?;
                for _ in 0..depth[idx] {
                    tree = nodes[tree.ok_or_else(bad)?].parent;
                }
                depth[idx] = 0;
                current -= 1;
            }
            ")" => current += 1,
            OR | AND | NOT => {
                let t = tree.ok_or_else(bad)?;
                let node = new(&mut nodes, arg);
                if let Some(mut previous) = nodes[t].parent {
                    loop {
                        if nodes[previous].b == Some(t) {
                            nodes[previous].b = Some(node);
                            break;
                        } else if nodes[previous].a == Some(t) {
                            nodes[previous].a = Some(node);
                            break;
                        }
                        previous = nodes[previous].parent.ok_or_else(bad)?;
                    }
                    nodes[node].parent = Some(previous);
                }
                let idx = usize::try_from(current).map_err(|_| bad())?;
                depth[idx] += 1;
                nodes[node].a = Some(t);
                nodes[t].parent = Some(node);
                tree = Some(node);
            }
            _ => {
                tree = Some(match tree {
                    None => new(&mut nodes, arg),
                    Some(t) => {
                        // ExpressionNode.append
                        let child = new(&mut nodes, arg);
                        nodes[child].parent = Some(t);
                        if nodes[t].a.is_none() {
                            nodes[t].a = Some(child);
                        } else if nodes[t].b.is_none() {
                            nodes[t].b = Some(child);
                        } else {
                            return Err(bad());
                        }
                        child
                    }
                });
            }
        }
    }
    let mut root = tree.ok_or_else(bad)?;
    while let Some(p) = nodes[root].parent {
        root = p;
    }
    Ok(Expr { nodes, root })
}

impl Expr {
    /// `QuestJsonListener.evaluate`. `leaf(n)` evaluates trigger `n` (1-based) and returns its
    /// result if positive; each trigger is evaluated at most once per call. Returns the positive
    /// results in collection order, or `None` if the expression is false.
    pub fn evaluate<T: Clone>(&self, leaf: &mut dyn FnMut(usize) -> Option<T>) -> Option<Vec<T>> {
        let mut cache: Vec<(usize, Option<T>)> = Vec::new();
        let mut cached = |n: usize| -> Option<T> {
            if let Some((_, r)) = cache.iter().find(|(k, _)| *k == n) {
                return r.clone();
            }
            let r = leaf(n);
            cache.push((n, r.clone()));
            r
        };
        self.eval(self.root, &mut cached)
    }

    fn eval<T>(&self, i: usize, leaf: &mut dyn FnMut(usize) -> Option<T>) -> Option<Vec<T>> {
        let n = &self.nodes[i];
        match n.expression.as_str() {
            OR => {
                if let Some(b) = n.b
                    && let Some(r) = self.eval(b, leaf)
                {
                    return Some(r);
                }
                n.a.and_then(|a| self.eval(a, leaf))
            }
            AND => {
                let mut out = Vec::new();
                if let Some(b) = n.b {
                    out.extend(self.eval(b, leaf)?);
                }
                if let Some(a) = n.a {
                    out.extend(self.eval(a, leaf)?);
                }
                Some(out)
            }
            e => {
                // NOT has no evaluation in Java (it looks up a trigger named "!" and fails).
                let k: usize = e.parse().ok()?;
                leaf(k).map(|r| vec![r])
            }
        }
    }

    /// The tree as a string, e.g. `(&& 3 (|| 2 1))` (children `a` then `b`), for tests and debugging.
    pub fn dump(&self) -> String {
        fn go(e: &Expr, i: usize, s: &mut String) {
            let n = &e.nodes[i];
            if n.a.is_none() && n.b.is_none() {
                s.push_str(&n.expression);
                return;
            }
            s.push('(');
            s.push_str(&n.expression);
            for c in [n.a, n.b].into_iter().flatten() {
                s.push(' ');
                go(e, c, s);
            }
            s.push(')');
        }
        let mut s = String::new();
        go(self, self.root, &mut s);
        s
    }
}

/// `IQuestTriggerTemplate.matchNbt` over a JSON view of NBT data. Booleans stand for byte tags.
pub fn match_nbt(data: &Value, matcher: &Value, count: i64) -> bool {
    match data {
        Value::Object(map) => {
            let Value::Object(m) = matcher else {
                return false;
            };
            m.iter()
                .all(|(k, v)| map.get(k).is_some_and(|d| match_nbt(d, v, 1)))
        }
        Value::Array(list) => {
            let mut n = 0;
            for d in list {
                if match_nbt(d, matcher, 1) {
                    n += 1;
                    if n >= count {
                        return true;
                    }
                }
            }
            let Value::Array(wanted) = matcher else {
                return false;
            };
            wanted
                .iter()
                .all(|w| list.iter().any(|d| match_nbt(d, w, 1)))
        }
        Value::String(s) => matcher.as_str().is_some_and(|m| m == s),
        Value::Bool(b) => match matcher {
            Value::Bool(m) => b == m,
            Value::Number(m) => f64::from(u8::from(*b)) >= m.as_f64().unwrap_or(f64::MAX),
            _ => false,
        },
        Value::Number(d) => match matcher {
            Value::Number(m) => d.as_f64().unwrap_or(0.0) >= m.as_f64().unwrap_or(f64::MAX),
            _ => false,
        },
        Value::Null => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tokens() {
        assert_eq!(
            tokenize("(1 || 2) && 3"),
            ["(", "1", "||", "2", ")", "&&", "3"]
        );
        assert_eq!(tokenize("!1"), ["!", "1"]);
    }

    #[test]
    fn shapes() {
        assert_eq!(parse("1 || 2", 2).unwrap().dump(), "(|| 2 1)");
        assert_eq!(parse("(1 || 2) && 3", 3).unwrap().dump(), "(&& 3 (|| 2 1))");
        assert_eq!(parse("1 && (2 || 3)", 3).unwrap().dump(), "(&& (|| 3 2) 1)");
        assert!(parse("1 || 2", 3).is_err());
    }

    #[test]
    fn evaluation_order() {
        // AND collects child b first: for "(1 || 2) && 3" that is the OR, then 3.
        let e = parse("(1 || 2) && 3", 3).unwrap();
        let r = e.evaluate(&mut |n| Some(n));
        assert_eq!(r, Some(vec![1, 3]));
        let r = e.evaluate(&mut |n| (n != 1).then_some(n));
        assert_eq!(r, Some(vec![2, 3]));
        let r = e.evaluate(&mut |n| (n != 3).then_some(n));
        assert_eq!(r, None);
    }

    #[test]
    fn matcher() {
        let citizen = json!({"female": true, "job": {"type": "minecolonies:baker"}, "finavquests": ["a", "b"], "level": 3});
        assert!(match_nbt(
            &citizen,
            &json!({"job": {"type": "minecolonies:baker"}}),
            1
        ));
        assert!(!match_nbt(
            &citizen,
            &json!({"job": {"type": "minecolonies:knight"}}),
            1
        ));
        assert!(match_nbt(&citizen, &json!({"finavquests": ["b"]}), 1));
        assert!(!match_nbt(&citizen, &json!({"finavquests": ["c"]}), 1));
        assert!(match_nbt(&citizen, &json!({"level": 2, "female": true}), 1));
        let buildings = json!([{"type": "x", "level": 3}, {"type": "x", "level": 1}, {"type": "y", "level": 5}]);
        assert!(match_nbt(&buildings, &json!({"type": "x", "level": 1}), 2));
        assert!(!match_nbt(&buildings, &json!({"type": "x", "level": 2}), 2));
    }
}
