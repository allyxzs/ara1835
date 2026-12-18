// Minimal JSON parser/serializer (std only, zero crates).
#[derive(Clone, Debug, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(Vec<(String, Value)>) }
impl Value {
    pub fn get(&self, k: &str) -> Option<&Value> {
        if let Value::Obj(m) = self { m.iter().find(|(key, _)| key == k).map(|(_, v)| v) } else { None }
    }
    pub fn f(&self, k: &str, d: f64) -> f64 { self.get(k).and_then(|v| if let Value::Num(x) = v { Some(*x) } else { None }).unwrap_or(d) }
    pub fn s(&self, k: &str) -> String { self.get(k).and_then(|v| if let Value::Str(x) = v { Some(x.clone()) } else { None }).unwrap_or_default() }
    pub fn b(&self, k: &str) -> bool { matches!(self.get(k), Some(Value::Bool(true))) }
    pub fn arr(&self, k: &str) -> Vec<Value> { self.get(k).and_then(|v| if let Value::Arr(a) = v { Some(a.clone()) } else { None }).unwrap_or_default() }
    pub fn to_json(&self) -> String {
        match self {
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(x) => fmt_num(*x),
            Value::Str(s) => format!("\"{}\"", escape(s)),
            Value::Arr(a) => format!("[{}]", a.iter().map(|v| v.to_json()).collect::<Vec<_>>().join(",")),
            Value::Obj(m) => format!("{{{}}}", m.iter().map(|(k, v)| format!("\"{}\":{}", escape(k), v.to_json())).collect::<Vec<_>>().join(",")),
        }
    }
}
pub fn fmt_num(x: f64) -> String {
    if x == x.trunc() && x.abs() < 1e15 { format!("{}", x as i64) }
    else { let s = format!("{:.2}", x); s.trim_end_matches('0').trim_end_matches('.').to_string() }
}
pub fn escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)), c => o.push(c) }
    }
    o
}
pub fn obj(pairs: Vec<(&str, Value)>) -> Value { Value::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()) }
pub fn parse(text: &str) -> Result<Value, String> {
    let b: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let v = value(&b, &mut i)?;
    ws(&b, &mut i);
    if i != b.len() { return Err("trailing characters".into()); }
    Ok(v)
}
fn ws(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
fn value(b: &[char], i: &mut usize) -> Result<Value, String> {
    ws(b, i);
    match b.get(*i) {
        Some('{') => { *i += 1; let mut m = Vec::new(); ws(b, i);
            if b.get(*i) == Some(&'}') { *i += 1; return Ok(Value::Obj(m)); }
            loop { let k = match value(b, i)? { Value::Str(s) => s, _ => return Err("object key".into()) };
                ws(b, i); if b.get(*i) != Some(&':') { return Err("expected :".into()); } *i += 1;
                let v = value(b, i)?; m.push((k, v)); ws(b, i);
                match b.get(*i) { Some(',') => *i += 1, Some('}') => { *i += 1; break; } _ => return Err("expected , or }".into()) } }
            Ok(Value::Obj(m)) }
        Some('[') => { *i += 1; let mut a = Vec::new(); ws(b, i);
            if b.get(*i) == Some(&']') { *i += 1; return Ok(Value::Arr(a)); }
            loop { a.push(value(b, i)?); ws(b, i);
                match b.get(*i) { Some(',') => *i += 1, Some(']') => { *i += 1; break; } _ => return Err("expected , or ]".into()) } }
            Ok(Value::Arr(a)) }
        Some('"') => Ok(Value::Str(string(b, i)?)),
        Some('t') => lit(b, i, "true", Value::Bool(true)),
        Some('f') => lit(b, i, "false", Value::Bool(false)),
        Some('n') => lit(b, i, "null", Value::Null),
        Some(_) => number(b, i),
        None => Err("unexpected end".into()),
    }
}
fn lit(b: &[char], i: &mut usize, word: &str, v: Value) -> Result<Value, String> {
    for c in word.chars() { if b.get(*i) != Some(&c) { return Err("bad literal".into()); } *i += 1; }
    Ok(v)
}
fn string(b: &[char], i: &mut usize) -> Result<String, String> {
    *i += 1; let mut o = String::new();
    loop {
        match b.get(*i) {
            None => return Err("unterminated string".into()),
            Some('"') => { *i += 1; return Ok(o); }
            Some('\\') => { *i += 1;
                match b.get(*i) {
                    Some('n') => o.push('\n'), Some('t') => o.push('\t'), Some('r') => o.push('\r'),
                    Some('u') => { let hex: String = b[*i + 1..*i + 5].iter().collect();
                        let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u")?;
                        o.push(char::from_u32(code).unwrap_or('?')); *i += 4; }
                    Some(c) => o.push(*c), None => return Err("bad escape".into()),
                } *i += 1; }
            Some(c) => { o.push(*c); *i += 1; }
        }
    }
}
fn number(b: &[char], i: &mut usize) -> Result<Value, String> {
    let start = *i;
    while *i < b.len() && "-+0123456789.eE".contains(b[*i]) { *i += 1; }
    let s: String = b[start..*i].iter().collect();
    s.parse::<f64>().map(Value::Num).map_err(|_| "bad number".to_string())
}
