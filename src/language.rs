use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    width: u8,
    #[serde(default)]
    params: Vec<String>,
    body: String,
}

pub struct Function {
    pub width: usize,
    pub arity: usize,
    pub code: Vec<Op>,
}

#[derive(Clone, Copy)]
pub enum Op {
    Ink(Operand),
    Rect([Operand; 4]),
    Circle([Operand; 3]),
    Line([Operand; 5]),
}

#[derive(Clone, Copy)]
pub enum Operand {
    Literal(u16),
    Param(usize),
}

impl Operand {
    pub fn get(self, args: &[u16]) -> u16 {
        match self {
            Self::Literal(n) => n,
            Self::Param(i) => args[i],
        }
    }
}

impl Definition {
    pub fn compile(&self) -> Result<Function> {
        ensure!(self.width > 0, "width must be positive");
        for (i, name) in self.params.iter().enumerate() {
            ensure!(
                name.starts_with(|c: char| c.is_ascii_alphabetic())
                    && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'),
                "invalid parameter name {name:?}"
            );
            ensure!(
                !self.params[..i].contains(name),
                "duplicate parameter {name}"
            );
        }

        let mut code = Vec::new();
        for (i, line) in self.body.lines().enumerate() {
            let words: Vec<_> = line
                .split_ascii_whitespace()
                .take_while(|w| !w.starts_with('#'))
                .collect();
            if !words.is_empty() {
                code.push(
                    self.instruction(&words)
                        .with_context(|| format!("body line {}", i + 1))?,
                );
            }
        }
        Ok(Function {
            width: self.width.into(),
            arity: self.params.len(),
            code,
        })
    }

    fn instruction(&self, words: &[&str]) -> Result<Op> {
        let arg = |word: &str| -> Result<Operand> {
            if let Some(i) = self.params.iter().position(|name| name == word) {
                return Ok(Operand::Param(i));
            }
            let value: u16 = word
                .parse()
                .with_context(|| format!("expected a number or parameter, got {word:?}"))?;
            Ok(Operand::Literal(value))
        };
        Ok(match words {
            ["ink", c] => Op::Ink(arg(c)?),
            ["rect", x, y, w, h] => Op::Rect([arg(x)?, arg(y)?, arg(w)?, arg(h)?]),
            ["circle", x, y, r] => Op::Circle([arg(x)?, arg(y)?, arg(r)?]),
            ["line", x, y, u, v, w] => Op::Line([arg(x)?, arg(y)?, arg(u)?, arg(v)?, arg(w)?]),
            _ => bail!(
                "unknown instruction or wrong operand count: {}",
                words.join(" ")
            ),
        })
    }
}
