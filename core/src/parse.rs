// SPDX-License-Identifier: GPL-3.0-or-later
//! Analizador de texto → expresión.
//!
//! Gramática (de menor a mayor precedencia):
//! ```text
//! expr    := term (('+' | '-') term)*
//! term    := unary (('*' | '/') unary)*
//! unary   := '-' unary | power
//! power   := postfix ('^' unary)?          // asociativa por la derecha
//! postfix := atom '!'*
//! atom    := entero | nombre | nombre '(' args ')' | '(' expr ')'
//! ```
//! Funciones: `fib(x)`, `fact(x)`, `C(n,k)` o `binom(n,k)`, `sum(k, lo, hi, cuerpo)`.

use crate::expr::{Arena, Id, Node};

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Int(i64),
    Ident(String),
    Sym(char),
}

fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let cs: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let s = i;
            while i < cs.len() && cs[i].is_ascii_digit() {
                i += 1;
            }
            let t: String = cs[s..i].iter().collect();
            out.push(Tok::Int(
                t.parse()
                    .map_err(|_| format!("número demasiado grande: {t}"))?,
            ));
        } else if c.is_alphabetic() || c == '_' {
            let s = i;
            while i < cs.len() && (cs[i].is_alphanumeric() || cs[i] == '_') {
                i += 1;
            }
            out.push(Tok::Ident(cs[s..i].iter().collect()));
        } else if "+-*/^!(),".contains(c) {
            out.push(Tok::Sym(c));
            i += 1;
        } else {
            return Err(format!("carácter no válido: '{c}'"));
        }
    }
    Ok(out)
}

struct P<'a> {
    t: Vec<Tok>,
    i: usize,
    a: &'a mut Arena,
}

impl P<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(&Tok::Sym(c)) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, c: char) -> Result<(), String> {
        if self.eat(c) {
            Ok(())
        } else {
            Err(format!("se esperaba '{c}'"))
        }
    }

    fn expr(&mut self) -> Result<Id, String> {
        let mut l = self.term()?;
        loop {
            if self.eat('+') {
                let r = self.term()?;
                l = self.a.intern(Node::Add(l, r));
            } else if self.eat('-') {
                let r = self.term()?;
                l = self.a.intern(Node::Sub(l, r));
            } else {
                return Ok(l);
            }
        }
    }

    fn term(&mut self) -> Result<Id, String> {
        let mut l = self.unary()?;
        loop {
            if self.eat('*') {
                let r = self.unary()?;
                l = self.a.intern(Node::Mul(l, r));
            } else if self.eat('/') {
                let r = self.unary()?;
                l = self.a.intern(Node::Div(l, r));
            } else {
                return Ok(l);
            }
        }
    }

    fn unary(&mut self) -> Result<Id, String> {
        if self.eat('-') {
            let x = self.unary()?;
            // "-3" es un literal negativo; "-x" es una negación.
            if let Node::Num(n, d) = self.a.get(x)
                && let Some(m) = n.checked_neg()
            {
                return Ok(self.a.intern(Node::Num(m, d)));
            }
            return Ok(self.a.intern(Node::Neg(x)));
        }
        self.power()
    }

    fn power(&mut self) -> Result<Id, String> {
        let b = self.postfix()?;
        if self.eat('^') {
            let e = self.unary()?;
            return Ok(self.a.intern(Node::Pow(b, e)));
        }
        Ok(b)
    }

    fn postfix(&mut self) -> Result<Id, String> {
        let mut x = self.atom()?;
        while self.eat('!') {
            x = self.a.intern(Node::Fact(x));
        }
        Ok(x)
    }

    fn ident(&mut self) -> Result<String, String> {
        match self.t.get(self.i).cloned() {
            Some(Tok::Ident(s)) => {
                self.i += 1;
                Ok(s)
            }
            _ => Err("se esperaba un nombre de variable".into()),
        }
    }

    fn var(&mut self, name: &str) -> Result<u8, String> {
        self.a
            .var_index(name)
            .ok_or_else(|| "demasiadas variables (máximo 128)".to_string())
    }

    fn atom(&mut self) -> Result<Id, String> {
        match self.t.get(self.i).cloned() {
            Some(Tok::Int(n)) => {
                self.i += 1;
                Ok(self.a.int(n))
            }
            Some(Tok::Sym('(')) => {
                self.i += 1;
                let e = self.expr()?;
                self.expect(')')?;
                Ok(e)
            }
            Some(Tok::Ident(name)) => {
                self.i += 1;
                if !self.eat('(') {
                    let v = self.var(&name)?;
                    return Ok(self.a.var(v));
                }
                let node = match name.as_str() {
                    "fib" => Node::Fib(self.expr()?),
                    "fact" => Node::Fact(self.expr()?),
                    "C" | "binom" => {
                        let n = self.expr()?;
                        self.expect(',')?;
                        Node::Binom(n, self.expr()?)
                    }
                    "sum" => {
                        let vname = self.ident()?;
                        let var = self.var(&vname)?;
                        self.expect(',')?;
                        let lo = self.expr()?;
                        self.expect(',')?;
                        let hi = self.expr()?;
                        self.expect(',')?;
                        Node::Sum {
                            var,
                            lo,
                            hi,
                            body: self.expr()?,
                        }
                    }
                    _ => return Err(format!("función desconocida: {name}")),
                };
                self.expect(')')?;
                Ok(self.a.intern(node))
            }
            Some(t) => Err(format!("símbolo inesperado: {t:?}")),
            None => Err("expresión incompleta".into()),
        }
    }
}

pub fn parse(a: &mut Arena, src: &str) -> Result<Id, String> {
    let t = lex(src)?;
    let mut p = P { t, i: 0, a };
    let e = p.expr()?;
    if p.i != p.t.len() {
        return Err(format!("sobra texto a partir del símbolo {}", p.i + 1));
    }
    Ok(e)
}
