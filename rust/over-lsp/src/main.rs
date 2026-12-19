use std::error::Error;
use lsp_server::{Connection, Message, Notification, Request};
use lsp_types::{Diagnostic, DiagnosticSeverity, DidChangeTextDocumentParams, DidOpenTextDocumentParams, Position, PublishDiagnosticsParams, Range, ServerCapabilities, TextDocumentSyncCapability, TextDocumentSyncKind, Uri};
use over::errors::{ErrorDiagnostics, LexError, ParseError};
use over::lexer::lex;
use over::parser::core::parse;
use crate::TextParams::{Changed, Opened};

enum TextParams {
    Opened(DidOpenTextDocumentParams),
    Changed(DidChangeTextDocumentParams),
}

fn main() -> Result<(), Box<dyn Error + Sync + Send>> {
    let (connection, io_thread) = Connection::stdio();
    let capabilities = ServerCapabilities {
        text_document_sync: Some(TextDocumentSyncCapability::Kind(TextDocumentSyncKind::FULL)),
        ..Default::default()
    };
    let value = serde_json::to_value(&capabilities)?;
    connection.initialize(value)?;
    main_loop(connection)?;
    io_thread.join()?;
    Ok(())
}

fn main_loop(connection: Connection) -> Result<(), Box<dyn Error + Sync + Send>> {
    for msg in &connection.receiver {
        match msg {
            Message::Request(request) => {
                handle_request(request)
            }
            Message::Response(response) => {
                eprintln!("ХУУУУУЙ {:?}", response);
            }
            Message::Notification(note) => {
                handle_notification(&connection, note)?
            }
        }
    }
    Ok(())
}

fn handle_request(request: Request) {
    eprintln!("ХУУУУУУУЙ {:?}", request);
}

fn handle_notification(connection: &Connection, note: Notification) -> Result<(), Box<dyn Error + Sync + Send>> {
    match note.method.as_str() {
        "$/setTrace" => Ok(()),
        "textDocument/didOpen" => {
            let parameters: TextParams = Opened(serde_json::from_value(note.params.clone())?);
            eprintln!("ТЫ ОТКРЫЛ ФАЙЛ");
            let text = note.params["textDocument"]["text"].as_str().unwrap();
            lang_pipeline(text, connection, &parameters)
        },
        "textDocument/didChange" => {
            eprintln!("ТЫ ИЗМЕНИЛ ФАЙЛ");
            let parameters: TextParams = Changed(serde_json::from_value(note.params.clone())?);
            let text = note.params["contentChanges"][0]["text"].as_str().unwrap();
            lang_pipeline(text, connection, &parameters)
        }
        "textDocument/didSave" => {
            eprintln!("ТЫ СОХРАНИЛ ФАЙЛ");
            Ok(())
        }
        _=> {eprintln!("что за хуйню ты мне подкинул"); Ok(())},
    }
}

fn lang_pipeline(text: &str, connection: &Connection, parameters: &TextParams) -> Result<(), Box<dyn Error + Sync + Send>> {
    let uri = match parameters {
        Opened(open) => open.text_document.uri.clone(),
        Changed(changed) => changed.text_document.uri.clone(),
    };
    let tokens = match lex(text) {
        Ok(tokens) => {
            tokens
        },
        Err(LexError::InvalidNumber(error)) | Err(LexError::UnexpectedSymbol(error)) | Err(LexError::InvalidString(error)) | Err(LexError::UnknownSymbol(error)) => {
            publish_diagnostics(connection, uri, Some(error), text)?;
            return Ok(())
        }
    };
    match parse(&tokens, text) {
        Err(ParseError::UnexpectedEndOfInput(error)) | Err(ParseError::UnexpectedToken(error)) => {
            publish_diagnostics(connection, uri, Some(error), text)?;
            Ok(())
        },
        _=> publish_diagnostics(connection, uri, None, text)
    }
}

fn publish_diagnostics(connection: &Connection, uri: Uri, god: Option<ErrorDiagnostics>, text: &str) -> Result<(), Box<dyn Error + Sync + Send>> {
    let diagnostics = if let Some(god) = god {
        vec![Diagnostic {
            range: Range::new(create_position(text, god.start), create_position(text, god.end)),
            severity: Some(DiagnosticSeverity::ERROR),
            code: None,
            code_description: None,
            source: Some("OVER".into()),
            message: god.raw,
            related_information: None,
            tags: None,
            data: None,
        }]
    } else { Vec::new() };
    let parameters = PublishDiagnosticsParams {
        uri,
        diagnostics,
        version: None,
    };
    connection.sender.send(Message::Notification(Notification::new("textDocument/publishDiagnostics".to_string(), parameters)))?;
    Ok(())
}

fn create_position(source: &str, index: usize) -> Position {
    let bite_index = source.char_indices().nth(index).map(|(bite_index, _)| bite_index).unwrap_or_else(|| source.len());
    let before = &source[..bite_index];
    let line = before.chars().filter(|&c| c == '\n').count();
    let character = before.rsplit('\n').next().unwrap().encode_utf16().count();
    Position::new(line as u32, character as u32)
}