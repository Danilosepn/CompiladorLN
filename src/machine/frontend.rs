use super::{DataCell, InstructionCell, MachineDiagnostic};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PreprocessedLine {
    pub line: usize,
    pub code: String,
    pub comment: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MachineToken {
    pub kind: String,
    pub lexeme: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DfaTransition {
    pub line: usize,
    pub column: usize,
    pub character: String,
    pub from_state: String,
    pub to_state: String,
    pub emitted_token: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DfaTrace {
    pub steps: Vec<DfaTransition>,
    pub total_steps: usize,
    pub truncated: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ParseNode {
    pub kind: String,
    pub value: Option<String>,
    pub locality: Option<usize>,
    pub children: Vec<ParseNode>,
}

#[derive(Clone, Debug)]
struct TokenizedLine {
    line: usize,
    tokens: Vec<MachineToken>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct LexedSource {
    lines: Vec<TokenizedLine>,
    pub tokens: Vec<MachineToken>,
    pub trace: DfaTrace,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ParsedSource {
    pub data: Vec<DataCell>,
    pub instructions: Vec<InstructionCell>,
    pub tree: ParseNode,
}

pub(crate) fn preprocess_source(source: &str) -> Vec<PreprocessedLine> {
    source
        .lines()
        .enumerate()
        .filter_map(|(index, raw)| {
            let (code, comment) = split_source_comment(raw);
            let code = code
                .chars()
                .filter(|character| !character.is_whitespace())
                .collect::<String>();
            (!code.is_empty()).then_some(PreprocessedLine {
                line: index + 1,
                code,
                comment,
            })
        })
        .collect()
}

pub(crate) fn lex_source(
    lines: &[PreprocessedLine],
    diagnostics: &mut Vec<MachineDiagnostic>,
) -> LexedSource {
    let mut result = LexedSource::default();
    for line in lines {
        match tokenize_line(line, &mut result.trace) {
            Ok(tokens) => {
                result.tokens.extend(tokens.iter().cloned());
                result.lines.push(TokenizedLine {
                    line: line.line,
                    tokens,
                });
            }
            Err(diagnostic) => diagnostics.push(diagnostic),
        }
    }
    result
}

pub(crate) fn parse_tokens(
    lexed: &LexedSource,
    preprocessed: &[PreprocessedLine],
    diagnostics: &mut Vec<MachineDiagnostic>,
) -> ParsedSource {
    let mut parsed = ParsedSource {
        tree: ParseNode {
            kind: "Programa".into(),
            value: None,
            locality: None,
            children: Vec::new(),
        },
        ..ParsedSource::default()
    };
    let source_lines = preprocessed
        .iter()
        .map(|line| (line.line, line))
        .collect::<HashMap<_, _>>();
    let mut delimiter_seen = false;
    let mut instruction_seen = false;

    for line in &lexed.lines {
        let Some(locality_token) = line.tokens.first() else {
            continue;
        };
        let locality = locality_token
            .lexeme
            .parse::<usize>()
            .expect("lexer emits a decimal locality");
        let source_line = source_lines.get(&line.line).copied();
        if locality < 100 {
            if let Some((cell, node)) =
                parse_data_declaration(line, source_line, delimiter_seen, diagnostics)
            {
                parsed.data.push(cell);
                parsed.tree.children.push(node);
            }
        } else if locality == 100 {
            parse_delimiter(
                line,
                source_line,
                delimiter_seen,
                instruction_seen,
                diagnostics,
            )
            .into_iter()
            .for_each(|node| parsed.tree.children.push(node));
            delimiter_seen = true;
        } else {
            instruction_seen = true;
            if let Some((instruction, node)) =
                parse_instruction(line, source_line, delimiter_seen, diagnostics)
            {
                parsed.instructions.push(instruction);
                parsed.tree.children.push(node);
            }
        }
    }

    if !delimiter_seen {
        diagnostics.push(MachineDiagnostic {
            phase: 2,
            severity: "error".into(),
            message: "Falta el delimitador 100 -9 999 999 999".into(),
            locality: Some(100),
        });
    }
    parsed
}

fn parse_data_declaration(
    line: &TokenizedLine,
    source: Option<&PreprocessedLine>,
    delimiter_seen: bool,
    diagnostics: &mut Vec<MachineDiagnostic>,
) -> Option<(DataCell, ParseNode)> {
    let locality = line.tokens[0].lexeme.parse::<usize>().ok()?;
    if delimiter_seen {
        syntax_error(
            diagnostics,
            line.line,
            Some(locality),
            "Los datos deben aparecer antes del delimitador",
        );
    }
    if line.tokens.len() > 2
        || line
            .tokens
            .get(1)
            .is_some_and(|token| token.kind != "Valor")
    {
        syntax_error(
            diagnostics,
            line.line,
            Some(locality),
            "La producción Dato requiere localidad y un valor entero opcional",
        );
        return None;
    }
    let value = match line.tokens.get(1) {
        Some(token) => match token.lexeme.parse::<i64>() {
            Ok(value) => value,
            Err(_) => {
                syntax_error(
                    diagnostics,
                    line.line,
                    Some(locality),
                    "El valor de datos excede el rango de entero admitido",
                );
                return None;
            }
        },
        None => 0,
    };
    let comment = source
        .map(|source_line| source_line.comment.clone())
        .unwrap_or_default();
    let display = source
        .map(|source_line| source_line.code.clone())
        .unwrap_or_default();
    Some((
        DataCell {
            locality,
            value,
            comment,
        },
        ParseNode {
            kind: "Declaración de dato".into(),
            value: Some(display),
            locality: Some(locality),
            children: vec![
                leaf("Localidad", format!("{locality:03}"), Some(locality)),
                leaf("Valor", value.to_string(), Some(locality)),
            ],
        },
    ))
}

fn parse_delimiter(
    line: &TokenizedLine,
    source: Option<&PreprocessedLine>,
    delimiter_seen: bool,
    instruction_seen: bool,
    diagnostics: &mut Vec<MachineDiagnostic>,
) -> Option<ParseNode> {
    let is_delimiter = line.tokens.len() == 2
        && line.tokens[1].kind == "CódigoDelimitador"
        && line.tokens[1].lexeme == "-9999999999";
    if delimiter_seen {
        syntax_error(
            diagnostics,
            line.line,
            Some(100),
            "El delimitador aparece más de una vez",
        );
    }
    if instruction_seen {
        syntax_error(
            diagnostics,
            line.line,
            Some(100),
            "El delimitador debe aparecer antes de las instrucciones",
        );
    }
    if !is_delimiter {
        syntax_error(
            diagnostics,
            line.line,
            Some(100),
            "El delimitador debe ser 100 -9 999 999 999",
        );
        return None;
    }
    Some(ParseNode {
        kind: "Delimitador".into(),
        value: source.map(|line| line.code.clone()),
        locality: Some(100),
        children: vec![
            leaf("Localidad", "100".into(), Some(100)),
            leaf("Código", "-9 999 999 999".into(), Some(100)),
        ],
    })
}

fn parse_instruction(
    line: &TokenizedLine,
    source: Option<&PreprocessedLine>,
    delimiter_seen: bool,
    diagnostics: &mut Vec<MachineDiagnostic>,
) -> Option<(InstructionCell, ParseNode)> {
    let locality = line.tokens[0].lexeme.parse::<usize>().ok()?;
    if !delimiter_seen {
        syntax_error(
            diagnostics,
            line.line,
            Some(locality),
            "Las instrucciones deben aparecer después del delimitador",
        );
    }
    if line.tokens.len() != 5
        || line.tokens.get(1).map(|token| token.kind.as_str()) != Some("Opcode")
        || line
            .tokens
            .iter()
            .skip(2)
            .any(|token| token.kind != "Operando")
    {
        syntax_error(
            diagnostics,
            line.line,
            Some(locality),
            "La producción Instrucción requiere opcode y tres operandos",
        );
        return None;
    }
    let mut operands = [0usize; 3];
    for (index, token) in line.tokens.iter().skip(2).enumerate() {
        match token.lexeme.parse::<usize>() {
            Ok(value) => operands[index] = value,
            Err(_) => {
                syntax_error(
                    diagnostics,
                    line.line,
                    Some(locality),
                    "Un operando no es un entero válido",
                );
                return None;
            }
        }
    }
    let op = line.tokens[1].lexeme.clone();
    let comment = source
        .map(|source_line| source_line.comment.clone())
        .unwrap_or_default();
    let display = source
        .map(|source_line| source_line.code.clone())
        .unwrap_or_default();
    let instruction = InstructionCell {
        locality,
        op: op.clone(),
        first: operands[0],
        second: operands[1],
        result: operands[2],
        comment,
    };
    let node = ParseNode {
        kind: "Instrucción".into(),
        value: Some(display),
        locality: Some(locality),
        children: vec![
            leaf("Localidad", format!("{locality:03}"), Some(locality)),
            leaf("Opcode", op, Some(locality)),
            leaf("Operando 1", format!("{:03}", operands[0]), Some(locality)),
            leaf("Operando 2", format!("{:03}", operands[1]), Some(locality)),
            leaf("Operando 3", format!("{:03}", operands[2]), Some(locality)),
        ],
    };
    Some((instruction, node))
}

fn tokenize_line(
    line: &PreprocessedLine,
    trace: &mut DfaTrace,
) -> Result<Vec<MachineToken>, MachineDiagnostic> {
    let characters = line
        .code
        .char_indices()
        .map(|(byte_index, character)| (character, byte_index + 1))
        .collect::<Vec<_>>();
    if characters.len() < 3 {
        return Err(lexical_error(
            line.line,
            characters.len() + 1,
            None,
            "La localidad debe tener tres dígitos",
        ));
    }

    let mut tokens = Vec::new();
    let mut state = "Inicio";
    let mut locality_text = String::new();
    let locality_trace_start = trace.steps.len();
    for index in 0..3 {
        let (character, column) = characters[index];
        if !character.is_ascii_digit() {
            record_transition(trace, line.line, column, character, state, "Error", None);
            return Err(lexical_error(
                line.line,
                column,
                None,
                "La localidad debe contener solo dígitos",
            ));
        }
        let next = match index {
            0 => "Localidad-1",
            1 => "Localidad-2",
            _ => "Localidad",
        };
        record_transition(trace, line.line, column, character, state, next, None);
        state = next;
        locality_text.push(character);
    }
    mark_last_token(
        trace,
        locality_trace_start,
        format!("Localidad={locality_text}"),
    );
    let locality = locality_text.parse::<usize>().unwrap_or_default();
    tokens.push(token(
        "Localidad",
        locality_text,
        line.line,
        characters[0].1,
    ));

    if locality < 100 {
        if characters.len() > 3 {
            let trace_start = trace.steps.len();
            let (value, last_index) =
                scan_integer(&characters, 3, line.line, "Dato", trace, locality)?;
            if value.parse::<i64>().is_err() {
                return Err(lexical_error(
                    line.line,
                    characters[last_index].1,
                    Some(locality),
                    "El valor de datos excede el rango de entero admitido",
                ));
            }
            mark_last_token(trace, trace_start, format!("Valor={value}"));
            let last_column = characters[last_index].1;
            tokens.push(token("Valor", value, line.line, last_column));
        }
    } else if locality == 100 {
        if characters.len() <= 3 {
            return Err(lexical_error(
                line.line,
                line.code.len() + 1,
                Some(locality),
                "Falta el contenido del delimitador",
            ));
        }
        let trace_start = trace.steps.len();
        let (value, last_index) =
            scan_integer(&characters, 3, line.line, "Delimitador", trace, locality)?;
        mark_last_token(trace, trace_start, format!("Delimitador={value}"));
        tokens.push(token(
            "CódigoDelimitador",
            value,
            line.line,
            characters[last_index].1,
        ));
    } else {
        if characters.len() < 14 {
            return Err(lexical_error(
                line.line,
                line.code.len() + 1,
                Some(locality),
                "La instrucción requiere opcode y tres operandos de tres dígitos",
            ));
        }
        let (sign, sign_column) = characters[3];
        if !matches!(sign, '+' | '-') {
            record_transition(
                trace,
                line.line,
                sign_column,
                sign,
                "Opcode-signo",
                "Error",
                None,
            );
            return Err(lexical_error(
                line.line,
                sign_column,
                Some(locality),
                "El opcode requiere signo + o -",
            ));
        }
        record_transition(
            trace,
            line.line,
            sign_column,
            sign,
            state,
            "Opcode-signo",
            None,
        );
        state = "Opcode-signo";
        let (digit, digit_column) = characters[4];
        if !digit.is_ascii_digit() {
            record_transition(trace, line.line, digit_column, digit, state, "Error", None);
            return Err(lexical_error(
                line.line,
                digit_column,
                Some(locality),
                "El opcode requiere un dígito después del signo",
            ));
        }
        let opcode = format!("{sign}{digit}");
        record_transition(
            trace,
            line.line,
            digit_column,
            digit,
            state,
            "Opcode",
            Some(format!("Opcode={opcode}")),
        );
        tokens.push(token("Opcode", opcode, line.line, sign_column));

        state = "Opcode";
        for operand_index in 0..3 {
            let start = 5 + operand_index * 3;
            let operand_name = format!("Operando{}", operand_index + 1);
            let mut lexeme = String::new();
            for digit_index in 0..3 {
                let position = start + digit_index;
                let (character, column) = characters[position];
                if !character.is_ascii_digit() {
                    record_transition(trace, line.line, column, character, state, "Error", None);
                    return Err(lexical_error(
                        line.line,
                        column,
                        Some(locality),
                        format!("El {operand_name} debe tener tres dígitos"),
                    ));
                }
                let to = match digit_index {
                    0 => "Operando-dígito-1",
                    1 => "Operando-dígito-2",
                    _ => "Operando",
                };
                let emitted = (digit_index == 2)
                    .then(|| format!("{operand_name}={}", lexeme.clone() + &character.to_string()));
                record_transition(trace, line.line, column, character, state, to, emitted);
                state = to;
                lexeme.push(character);
            }
            tokens.push(token("Operando", lexeme, line.line, characters[start].1));
        }
        if characters.len() > 14 {
            let (character, column) = characters[14];
            record_transition(trace, line.line, column, character, state, "Error", None);
            return Err(lexical_error(
                line.line,
                column,
                Some(locality),
                "La instrucción tiene caracteres después del tercer operando",
            ));
        }
    }
    Ok(tokens)
}

fn mark_last_token(trace: &mut DfaTrace, step_start: usize, token: String) {
    if trace.steps.len() > step_start {
        if let Some(step) = trace.steps.last_mut() {
            step.emitted_token = Some(token);
        }
    }
}

fn scan_integer(
    characters: &[(char, usize)],
    start: usize,
    line: usize,
    mode: &str,
    trace: &mut DfaTrace,
    locality: usize,
) -> Result<(String, usize), MachineDiagnostic> {
    let mut index = start;
    let mut value = String::new();
    let mut state = format!("{mode}-inicio");
    if matches!(characters[index].0, '+' | '-') {
        let (character, column) = characters[index];
        record_transition(
            trace,
            line,
            column,
            character,
            &state,
            &format!("{mode}-signo"),
            None,
        );
        state = format!("{mode}-dígitos");
        value.push(character);
        index += 1;
    }
    let first_digit = index;
    while index < characters.len() {
        let (character, column) = characters[index];
        if !character.is_ascii_digit() {
            record_transition(trace, line, column, character, &state, "Error", None);
            return Err(lexical_error(
                line,
                column,
                Some(locality),
                format!("El valor de {mode} contiene un carácter no numérico"),
            ));
        }
        record_transition(trace, line, column, character, &state, &state, None);
        value.push(character);
        index += 1;
    }
    if first_digit == index {
        return Err(lexical_error(
            line,
            characters.get(index).map(|entry| entry.1).unwrap_or(1),
            Some(locality),
            format!("El valor de {mode} necesita al menos un dígito"),
        ));
    }
    Ok((value, index - 1))
}

fn record_transition(
    trace: &mut DfaTrace,
    line: usize,
    column: usize,
    character: char,
    from_state: &str,
    to_state: &str,
    emitted_token: Option<String>,
) {
    trace.total_steps += 1;
    if emitted_token.is_none() && from_state == to_state {
        if let Some(previous) = trace.steps.last_mut() {
            let previous_length = previous.character.chars().count();
            if previous.line == line
                && previous.from_state == from_state
                && previous.to_state == to_state
                && previous.emitted_token.is_none()
                && previous.column + previous_length == column
            {
                previous.character.push(character);
                return;
            }
        }
    }
    trace.steps.push(DfaTransition {
        line,
        column,
        character: character.to_string(),
        from_state: from_state.into(),
        to_state: to_state.into(),
        emitted_token,
    });
}

fn lexical_error(
    line: usize,
    column: usize,
    locality: Option<usize>,
    message: impl Into<String>,
) -> MachineDiagnostic {
    MachineDiagnostic {
        phase: 1,
        severity: "error".into(),
        message: format!("Línea {line}, columna {column}: {}", message.into()),
        locality,
    }
}

fn syntax_error(
    diagnostics: &mut Vec<MachineDiagnostic>,
    line: usize,
    locality: Option<usize>,
    message: impl Into<String>,
) {
    diagnostics.push(MachineDiagnostic {
        phase: 2,
        severity: "error".into(),
        message: format!("Línea {line}: {}", message.into()),
        locality,
    });
}

fn token(kind: &str, lexeme: String, line: usize, column: usize) -> MachineToken {
    MachineToken {
        kind: kind.into(),
        lexeme,
        line,
        column,
    }
}

fn leaf(kind: &str, value: String, locality: Option<usize>) -> ParseNode {
    ParseNode {
        kind: kind.into(),
        value: Some(value),
        locality,
        children: Vec::new(),
    }
}

fn split_source_comment(line: &str) -> (&str, String) {
    let marker = [(";", 1), ("#", 1), ("//", 2)]
        .into_iter()
        .filter_map(|(marker, length)| line.find(marker).map(|index| (index, length)))
        .min_by_key(|(index, _)| *index);
    if let Some((index, marker_length)) = marker {
        (
            &line[..index],
            line[index + marker_length..].trim().to_string(),
        )
    } else {
        (line, String::new())
    }
}
