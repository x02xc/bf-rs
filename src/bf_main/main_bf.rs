use std::io::{self, Read, Write};
#[derive(Debug)]
pub enum Instruction {
    Add(u8),
    Sub(u8),
    Right(usize),
    Left(usize),
    JumpIfNotZero(usize),
    JumpIfZero(usize),
    Stdout,
    Stdin,
}

#[derive(Debug)]
pub struct BrainFrick {
    ptr: usize,
    memory: Vec<u8>,
}

impl BrainFrick {
    pub fn new() -> Self {
        Self {
            ptr: 0,
            memory: vec![0u8; 10000],
        }
    }

    pub fn compile(s: &str) -> Result<Vec<Instruction>, String> {
        let mut instructions = Vec::with_capacity(128);
        let mut jump_instructions: Vec<usize> = vec![];
        let chars = s
            .chars()
            .filter(|&c| matches!(c, '<' | '>' | '.' | ',' | '[' | ']' | '+' | '-'))
            .collect::<Vec<_>>();

        let mut i = 0usize;
        while i < chars.len() {
            match chars[i] {
                '+' => {
                    let count = chars[i..].iter().take_while(|&&f| matches!(f, '+')).count();
                    instructions.push(Instruction::Add((count % 256) as u8));
                    i += count;
                }
                '-' => {
                    let count = chars[i..].iter().take_while(|&&f| matches!(f, '-')).count();
                    instructions.push(Instruction::Sub((count % 256) as u8));
                    i += count;
                }
                '>' => {
                    let count = chars[i..].iter().take_while(|&&f| matches!(f, '>')).count();
                    instructions.push(Instruction::Right(count));
                    i += count;
                }
                '<' => {
                    let count = chars[i..].iter().take_while(|&&f| matches!(f, '<')).count();
                    instructions.push(Instruction::Left(count));
                    i += count;
                }
                '[' => {
                    jump_instructions.push(instructions.len());
                    instructions.push(Instruction::JumpIfZero(0));
                    i += 1;
                }
                ']' => {
                    let start = jump_instructions
                        .pop()
                        .ok_or_else(|| format!("unmatched ] @ {i}"))?;
                    let end = instructions.len();
                    instructions[start] = Instruction::JumpIfZero(end);
                    instructions.push(Instruction::JumpIfNotZero(start));
                    i += 1;
                }
                ',' => {
                    instructions.push(Instruction::Stdin);
                    i += 1;
                }
                '.' => {
                    instructions.push(Instruction::Stdout);
                    i += 1
                }
                _ => i += 1,
            }
        }

        Ok(instructions)
    }

    pub fn run(&mut self, instructions: &[Instruction]) {
        let mut iptr = 0usize;

        while iptr < instructions.len() {
            use Instruction as I;
            match instructions[iptr] {
                I::Add(value) => {
                    self.memory[self.ptr] = self.memory[self.ptr].wrapping_add(value);
                }
                I::Sub(value) => {
                    self.memory[self.ptr] = self.memory[self.ptr].wrapping_sub(value);
                }
                I::Right(value) => {
                    self.ptr += value;
                    if self.ptr >= self.memory.len() {
                        self.memory.resize(self.ptr + 1, 0);
                    }
                }
                I::Left(value) => {
                    self.ptr = self.ptr.saturating_sub(value);
                }
                I::Stdout => {
                    print!("{}", self.memory[self.ptr] as char);
                    // slower but looks cool lmao
                    io::stdout().flush().unwrap();
                }
                I::Stdin => {
                    let mut buff = [0u8];
                    if std::io::stdin().read_exact(&mut buff).is_ok() {
                        self.memory[self.ptr] = buff[0];
                    }
                }
                I::JumpIfZero(value) => {
                    if self.memory[self.ptr] == 0 {
                        iptr = value;
                        continue;
                    }
                }
                I::JumpIfNotZero(value) => {
                    if self.memory[self.ptr] != 0 {
                        iptr = value;
                    }
                }
            }
            iptr += 1;
        }
    }
}
