use crate::span::Span;
use crate::diagnostic::Diagnostics;
use crate::token::{Token, TokenKind};
use std::iter::Peekable;
use std::str::CharIndices;

#[derive(Debug)]
pub struct Lexer<'a> {
    source: &'a str,
    chars: Peekable<CharIndices<'a>>,
    pos: usize,
    line: usize,
    col: usize,
    diagnostics: &'a mut Diagnostics,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str, diagnostics: &'a mut Diagnostics) -> Self {
        Self {
            source,
            chars: source.char_indices().peekable(),
            pos: 0,
            line: 1,
            col: 0,
            diagnostics,
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();

        while let Some(tok) = self.next_token() {
            tokens.push(tok);
        }

        tokens.push(Token::new(
            TokenKind::Eof,
            Span::new(self.pos, self.pos, self.line, self.col),
        ));
        tokens
    }

    fn next_token(&mut self) -> Option<Token> {
        // Skip whitespace & '//' comments
        while let Some(c) = self.peek() {
            if matches!(c, ' ' | '\t' | '\n' | '\r') {
                self.advance();
                continue;
            }

            if c == '/' {
                match self.peek_next() {
                    Some('/') => {
                        self.advance();
                        self.advance();
                        while let Some(comment_char) = self.peek() {
                            if comment_char == '\n' {
                                break;
                            }
                            self.advance();
                        }
                        continue;
                    }
                    Some('*') => {
                        self.advance();
                        self.advance();
                        let mut comment_depth = 1;

                        while comment_depth > 0 {
                            match self.peek() {
                                Some('*') if self.peek_next() == Some('/') => {
                                    self.advance();
                                    self.advance();
                                    comment_depth -= 1;
                                }
                                Some('/') if self.peek_next() == Some('*') => {
                                    self.advance();
                                    self.advance();
                                    comment_depth += 1;
                                }
                                None => {
                                    self.diagnostics.emit_error("unterminated block comment", Some(Span::new(self.pos, self.pos, self.line, self.col)));
                                    return Some(Token::new(
                                        TokenKind::Err,
                                        Span::new(self.pos, self.pos, self.line, self.col),
                                    ));
                                }
                                _ => {
                                    self.advance();
                                }
                            }
                        }
                        continue;
                    }
                    _ => {}
                }
            }

            break;
        }

        let start_pos = self.pos;
        let start_col = self.col;

        let (_, ch) = self.advance()?;

        let token_kind = match ch {
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            ';' => TokenKind::SemiColon,
            '+' => TokenKind::Plus,
            '-' => {
                if let Some('>') = self.peek() {
                    self.advance();
                    TokenKind::Arrow
                } else {
                    TokenKind::Minus
                }
            }
            '!' => {
                match self.peek() {
                    Some('=') => {
                        self.advance();
                        TokenKind::NotEq
                    },
                    Some(fch) => {
                        self.diagnostics.emit_error(format!("error, expected `=` after `!`, found `{}`", fch), Some(Span::new(start_pos, self.pos, self.line, start_col)));
                        TokenKind::Err
                    },
                    _ => {
                        self.diagnostics.emit_error("error, expected `=` after `!`, found end of file", Some(Span::new(start_pos, self.pos, self.line, start_col)));
                        TokenKind::Err
                    }
                }
            }
            '=' => {
                match self.peek() {
                    Some('=') => {
                        self.advance();
                        TokenKind::EqEq
                    },
                    Some(fch) => {
                        self.diagnostics.emit_error(format!("error, expected `=` after `=`, found `{}`", fch), Some(Span::new(start_pos, self.pos, self.line, start_col)));
                        TokenKind::Err
                    },
                    _ => {
                        self.diagnostics.emit_error("error, expected `=` after `=`, found end of file", Some(Span::new(start_pos, self.pos, self.line, start_col)));
                        TokenKind::Err
                    }
                }
            }
            '0'..='9' => self.parse_integer(ch),
            'a'..='z' | 'A'..='Z' | '_' => self.parse_ident(ch),
            _ => {
                self.diagnostics.emit_error(format!("unknown character, `{}`", ch), Some(Span::new(start_pos, self.pos, self.line, start_col)));
                TokenKind::Err
            }
        };

        let end_pos = self.pos;
        // No token can span across multiple lines using self.line is correct
        let span = Span::new(start_pos, end_pos, self.line, start_col);
        Some(Token::new(token_kind, span))
    }

    // Helpers
    fn peek(&mut self) -> Option<char> {
        self.chars.peek().map(|&(_, c)| c)
    }

    fn peek_next(&mut self) -> Option<char> {
        let mut _chars = self.chars.clone();
        _chars.next()?;
        _chars.peek().map(|&(_, c)| c)
    }

    fn advance(&mut self) -> Option<(usize, char)> {
        let next = self.chars.next();
        if let Some((p, c)) = next {
            self.pos = p + c.len_utf8();
            if c == '\n' {
                self.line += 1;
                self.col = 0;
            } else if c != '\r' {
                self.col += 1;
            }
        }
        next
    }

    fn parse_integer(&mut self, c: char) -> TokenKind {
        assert!(matches!(c, '0'..='9'));

        let mut num = String::new();
        num.push(c);

        while let Some(ch) = self.peek() {
            if matches!(ch, '0'..='9') {
                self.advance();
                num.push(ch);
            } else {
                break;
            }
        }

        TokenKind::IntLit {
            value: num
                .parse()
                .expect(format!("error parsing int {}", num).as_str()),
            suffix: self.parse_type_suffix(),
        }
    }

    fn parse_ident(&mut self, c: char) -> TokenKind {
        assert!(matches!(c, 'a'..='z' | 'A'..='Z' | '_'));

        let mut ident = String::new();
        ident.push(c);

        while let Some(ch) = self.peek() {
            if matches!(ch, 'a'..='z' | 'A'..='Z' | '0'..='9' | '_') {
                self.advance();
                ident.push(ch);
            } else {
                break;
            }
        }

        match ident.as_str() {
            "fn" => TokenKind::Fn,
            "return" => TokenKind::Return,
            "u8" => TokenKind::U8,
            "u16" => TokenKind::U16,
            "u32" => TokenKind::U32,
            "u64" => TokenKind::U64,
            "usize" => TokenKind::Usize,
            "i8" => TokenKind::I8,
            "i16" => TokenKind::I16,
            "i32" => TokenKind::I32,
            "i64" => TokenKind::I64,
            "isize" => TokenKind::Isize,
            _ => TokenKind::Ident(ident),
        }
    }

    fn parse_type_suffix(&mut self) -> Option<String> {
        let first = self.peek()?;
        if first != 'u' && first != 'i' {
            return None;
        }

        let start_pos = self.pos;
        let start_col = self.col;

        while let Some(s_ch) = self.peek() {
            if s_ch.is_ascii_alphanumeric() {
                self.advance();
            } else {
                break;
            }
        }
        let end_pos = self.pos;

        let span = Span::new(start_pos, end_pos, self.line, start_col);
        let suffix_str = &self.source[start_pos..end_pos];

        let valid_suffixes = [
            "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize",
        ];

        if valid_suffixes.contains(&suffix_str) {
            Some(suffix_str.to_string())
        } else {
            self.diagnostics.emit_error(format!("invalid suffix `{}`", suffix_str), Some(span));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::TokenKind;

    #[test]
    fn test_lex_v0_main_func() {
        let source = r#"fn main() -> u32 {
    return (10u32 + 20u32 == 30u32) + 0u8;
}"#;
        let mut diags = Diagnostics::new();
        let mut lxr = Lexer::new(source, &mut diags);

        let kinds = lxr
            .tokenize()
            .iter()
            .map(|t| t.kind.clone())
            .collect::<Vec<_>>();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Fn,
                TokenKind::Ident("main".to_string()),
                TokenKind::LParen,
                TokenKind::RParen,
                TokenKind::Arrow,
                TokenKind::U32,
                TokenKind::LBrace,
                TokenKind::Return,
                TokenKind::LParen,
                TokenKind::IntLit {
                    value: 10,
                    suffix: Some("u32".to_string())
                },
                TokenKind::Plus,
                TokenKind::IntLit {
                    value: 20,
                    suffix: Some("u32".to_string())
                },
                TokenKind::EqEq,
                TokenKind::IntLit {
                    value: 30,
                    suffix: Some("u32".to_string())
                },
                TokenKind::RParen,
                TokenKind::Plus,
                TokenKind::IntLit {
                    value: 0,
                    suffix: Some("u8".to_string())
                },
                TokenKind::SemiColon,
                TokenKind::RBrace,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn test_lex_v0_comment() {
        let source = r#"// This is a single line comment
/* This is a simple block comment */
/* This is a /* nested */ block comment */
fn // comment in middle of line
main() /* trailing comment */"#;

        let mut diags = Diagnostics::new();
        let mut lxr = Lexer::new(source, &mut diags);

        let kinds = lxr
            .tokenize()
            .iter()
            .map(|t| t.kind.clone())
            .collect::<Vec<_>>();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Fn,
                TokenKind::Ident("main".to_string()),
                TokenKind::LParen,
                TokenKind::RParen,
                TokenKind::Eof,
            ]
        );
    }
}
