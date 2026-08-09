use crate::span::Span;

#[derive(Debug)]
pub enum DiagnosticLevel {
    Error,
    Warning,
    Note,
    Help,
}

#[derive(Debug)]
pub struct Diagnostic {
    pub level: DiagnosticLevel,
    pub message: String,
    pub span: Option<Span>,
    pub notes: Vec<String>,
}

impl Diagnostic {
    pub fn new(level: DiagnosticLevel, message: impl Into<String>, span: Option<Span>) -> Self {
        Self {
            level,
            message: message.into(),
            span,
            notes: Vec::new(),
        }
    }

    pub fn error(message: impl Into<String>, span: Option<Span>) -> Self {
        Self::new(DiagnosticLevel::Error, message.into(), span)
    }

    pub fn warning(message: impl Into<String>, span: Option<Span>) -> Self {
        Self::new(DiagnosticLevel::Warning, message.into(), span)
    }

    pub fn note(message: impl Into<String>, span: Option<Span>) -> Self {
        Self::new(DiagnosticLevel::Note, message.into(), span)
    }

    pub fn help(message: impl Into<String>, span: Option<Span>) -> Self {
        Self::new(DiagnosticLevel::Help, message.into(), span)
    }
}

#[derive(Debug, Default)]
pub struct Diagnostics {
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
    pub notes: Vec<Diagnostic>,
    pub helps: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn new() -> Diagnostics {
        Diagnostics::default()
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub fn error_count(&self) -> usize {
        self.errors.len()
    }

    pub fn emit(&mut self, diagnostic: Diagnostic) {
        match diagnostic.level {
            DiagnosticLevel::Error => self.errors.push(diagnostic),
            DiagnosticLevel::Warning => self.warnings.push(diagnostic),
            DiagnosticLevel::Note => self.notes.push(diagnostic),
            DiagnosticLevel::Help => self.helps.push(diagnostic),
        }
    }

    pub fn emit_error(&mut self, message: impl Into<String>, span: Option<Span>) {
        self.errors.push(Diagnostic::error(message, span));
    }

    pub fn emit_warning(&mut self, message: impl Into<String>, span: Option<Span>) {
        self.warnings.push(Diagnostic::warning(message, span));
    }

    pub fn emit_note(&mut self, message: impl Into<String>, span: Option<Span>) {
        self.notes.push(Diagnostic::note(message, span));
    }

    pub fn emit_help(&mut self, message: impl Into<String>, span: Option<Span>) {
        self.helps.push(Diagnostic::help(message, span));
    }

    pub fn print(&self, source: &str) {
        let all = self
            .errors
            .iter()
            .chain(&self.warnings)
            .chain(&self.notes)
            .chain(&self.helps);

        for diag in all {
            Self::print_diagnostic(diag, source);
        }
    }

    pub fn print_diagnostic(diag: &Diagnostic, source: &str) {
        let prefix = match diag.level {
            DiagnosticLevel::Error => "error",
            DiagnosticLevel::Warning => "warning",
            DiagnosticLevel::Note => "note",
            DiagnosticLevel::Help => "help",
        };

        if let Some(span) = diag.span {
            let line_start = source[..span.start].rfind('\n').map_or(0, |i| i + 1);
            let line_end = source[span.start..].find('\n').map_or(source.len(), |i| i + span.start);
            let line_str = &source[line_start..line_end];

            let col_start = span.start - line_start;
            let col_end = span.end - line_start;

            eprintln!(
                "{}[{}:{}] {}",
                prefix,
                span.line,
                span.column,
                diag.message
            );
            eprintln!("{}", line_str);
            eprint!("{}", " ".repeat(col_start));
            eprintln!("{}", "^".repeat((col_end - col_start).max(1)));
        } else {
            eprintln!("{}: {}", prefix, diag.message);
        }

        for note in &diag.notes {
            eprintln!("note: {}", note);
        }
    }
}
