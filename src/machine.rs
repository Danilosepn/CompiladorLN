use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Quadruple {
    pub locality: usize,
    pub op: String,
    pub first: usize,
    pub second: usize,
    pub result: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DataCell {
    pub locality: usize,
    pub value: i64,
    pub comment: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstructionCell {
    pub locality: usize,
    pub op: String,
    pub first: usize,
    pub second: usize,
    pub result: usize,
    pub comment: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MachineDiagnostic {
    pub phase: usize,
    pub severity: String,
    pub message: String,
    pub locality: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MachinePhase {
    pub number: usize,
    pub name: String,
    pub success: bool,
    pub summary: String,
    pub diagnostics: Vec<MachineDiagnostic>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RamStep {
    pub pc: usize,
    pub locality: usize,
    pub quad: Quadruple,
    pub memory: Vec<i64>,
    pub output: Vec<i64>,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObjectData {
    pub memory_size: usize,
    pub entry: usize,
    pub delimiter: i64,
    pub quadruples: Vec<Quadruple>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MachineResponse {
    pub success: bool,
    pub optimized: bool,
    pub source: String,
    pub inputs: Vec<i64>,
    pub outputs: Vec<i64>,
    pub data: Vec<DataCell>,
    pub instructions: Vec<InstructionCell>,
    pub quadruples: Vec<Quadruple>,
    pub object: ObjectData,
    pub steps: Vec<RamStep>,
    pub phases: Vec<MachinePhase>,
    pub diagnostics: Vec<MachineDiagnostic>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MachineRequest {
    pub source: Option<String>,
    #[serde(default)]
    pub data: Vec<DataCell>,
    #[serde(default)]
    pub instructions: Vec<InstructionCell>,
    #[serde(default)]
    pub inputs: Vec<i64>,
    #[serde(default)]
    pub optimize: bool,
}

pub fn run_machine(request: &MachineRequest) -> MachineResponse {
    let mut diagnostics = Vec::new();
    let source = if let Some(source) = &request.source {
        source.clone()
    } else if !request.data.is_empty() || !request.instructions.is_empty() {
        source_from_tables(&request.data, &request.instructions)
    } else {
        String::new()
    };
    let (mut data, mut instructions) = parse_source(&source, &mut diagnostics);

    data.sort_by_key(|cell| cell.locality);
    instructions.sort_by_key(|instruction| instruction.locality);
    let parsing_succeeded = !diagnostics
        .iter()
        .any(|d| d.severity == "error" && matches!(d.phase, 1 | 2));
    if parsing_succeeded {
        validate(&data, &instructions, &mut diagnostics);
    }
    let quadruples: Vec<Quadruple> = instructions
        .iter()
        .map(|i| Quadruple {
            locality: i.locality,
            op: i.op.clone(),
            first: i.first,
            second: i.second,
            result: i.result,
        })
        .collect();
    let semantics_succeeded = parsing_succeeded
        && !diagnostics
            .iter()
            .any(|d| d.severity == "error" && d.phase == 3);
    let mut optimized_quads = if semantics_succeeded {
        quadruples.clone()
    } else {
        Vec::new()
    };
    if request.optimize && semantics_succeeded {
        optimized_quads = optimize(optimized_quads);
    }
    if semantics_succeeded {
        assemble(&optimized_quads, &mut diagnostics);
    }

    let mut memory = vec![0i64; 1000];
    for cell in &data {
        if cell.locality < 100 {
            memory[cell.locality] = cell.value;
        }
    }
    memory[100] = -9;
    for instruction in &instructions {
        if instruction.locality <= 999 {
            memory[instruction.locality] = 0;
        }
    }

    let has_compile_errors = diagnostics.iter().any(|d| d.severity == "error");
    let execution_attempted = !has_compile_errors && !optimized_quads.is_empty();
    let (outputs, steps) = if has_compile_errors {
        (Vec::new(), Vec::new())
    } else {
        execute(&memory, &optimized_quads, &request.inputs, &mut diagnostics)
    };
    let success = diagnostics.iter().all(|d| d.severity != "error");
    let phases = build_phases(
        &diagnostics,
        quadruples.len(),
        optimized_quads.len(),
        request.optimize,
        execution_attempted,
    );
    MachineResponse {
        success,
        optimized: request.optimize,
        source,
        inputs: request.inputs.clone(),
        outputs,
        data,
        instructions,
        quadruples: optimized_quads.clone(),
        object: ObjectData {
            memory_size: 1000,
            entry: optimized_quads.first().map(|q| q.locality).unwrap_or(101),
            delimiter: -9,
            quadruples: quadruples_for_object(&optimized_quads),
        },
        steps,
        phases,
        diagnostics,
    }
}

pub fn prescribed_data() -> Vec<DataCell> {
    vec![
        DataCell {
            locality: 0,
            value: 0,
            comment: "Constante cero".into(),
        },
        DataCell {
            locality: 1,
            value: 0,
            comment: "i".into(),
        },
        DataCell {
            locality: 2,
            value: 0,
            comment: "n".into(),
        },
        DataCell {
            locality: 3,
            value: 0,
            comment: "Suma".into(),
        },
        DataCell {
            locality: 4,
            value: 0,
            comment: "Promedio".into(),
        },
        DataCell {
            locality: 5,
            value: 0,
            comment: "Temporal".into(),
        },
        DataCell {
            locality: 6,
            value: 0,
            comment: "Base A".into(),
        },
    ]
}

pub fn prescribed_instructions() -> Vec<InstructionCell> {
    vec![
        InstructionCell {
            locality: 101,
            op: "+0".into(),
            first: 0,
            second: 0,
            result: 1,
            comment: "i = 0".into(),
        },
        InstructionCell {
            locality: 102,
            op: "+0".into(),
            first: 0,
            second: 0,
            result: 2,
            comment: "n = 0".into(),
        },
        InstructionCell {
            locality: 103,
            op: "+0".into(),
            first: 0,
            second: 0,
            result: 3,
            comment: "suma = 0".into(),
        },
        InstructionCell {
            locality: 104,
            op: "+0".into(),
            first: 0,
            second: 0,
            result: 4,
            comment: "promedio = 0".into(),
        },
        InstructionCell {
            locality: 105,
            op: "+0".into(),
            first: 0,
            second: 0,
            result: 5,
            comment: "temporal = 0".into(),
        },
        InstructionCell {
            locality: 106,
            op: "+0".into(),
            first: 0,
            second: 0,
            result: 6,
            comment: "base A = 0".into(),
        },
        InstructionCell {
            locality: 107,
            op: "+8".into(),
            first: 0,
            second: 0,
            result: 2,
            comment: "Leer n".into(),
        },
        InstructionCell {
            locality: 108,
            op: "+8".into(),
            first: 0,
            second: 0,
            result: 5,
            comment: "Leer A[i]".into(),
        },
        InstructionCell {
            locality: 109,
            op: "+5".into(),
            first: 5,
            second: 0,
            result: 111,
            comment: "Si A[i] >= 0, conservarlo".into(),
        },
        InstructionCell {
            locality: 110,
            op: "-1".into(),
            first: 0,
            second: 5,
            result: 5,
            comment: "Cambiar signo de los negativos".into(),
        },
        InstructionCell {
            locality: 111,
            op: "+6".into(),
            first: 6,
            second: 1,
            result: 5,
            comment: "Guardar A[i]".into(),
        },
        InstructionCell {
            locality: 112,
            op: "+7".into(),
            first: 1,
            second: 2,
            result: 108,
            comment: "Incrementar i y leer el siguiente valor".into(),
        },
        InstructionCell {
            locality: 113,
            op: "+0".into(),
            first: 0,
            second: 0,
            result: 1,
            comment: "Reiniciar i para recorrer A".into(),
        },
        InstructionCell {
            locality: 114,
            op: "-6".into(),
            first: 6,
            second: 1,
            result: 5,
            comment: "Leer A[i]".into(),
        },
        InstructionCell {
            locality: 115,
            op: "+1".into(),
            first: 3,
            second: 5,
            result: 3,
            comment: "Acumular suma".into(),
        },
        InstructionCell {
            locality: 116,
            op: "+7".into(),
            first: 1,
            second: 2,
            result: 114,
            comment: "Incrementar i y recorrer A".into(),
        },
        InstructionCell {
            locality: 117,
            op: "-2".into(),
            first: 3,
            second: 2,
            result: 4,
            comment: "Dividir suma entre n".into(),
        },
        InstructionCell {
            locality: 118,
            op: "-8".into(),
            first: 4,
            second: 0,
            result: 0,
            comment: "Imprimir promedio".into(),
        },
        InstructionCell {
            locality: 119,
            op: "+9".into(),
            first: 0,
            second: 0,
            result: 0,
            comment: "Fin".into(),
        },
    ]
}

fn source_from_tables(data: &[DataCell], instructions: &[InstructionCell]) -> String {
    let mut data = data.to_vec();
    let mut instructions = instructions.to_vec();
    data.sort_by_key(|cell| cell.locality);
    instructions.sort_by_key(|instruction| instruction.locality);

    let mut lines = data
        .iter()
        .map(|cell| {
            format!(
                "{:03} {}{}",
                cell.locality,
                cell.value,
                format_source_comment(&cell.comment)
            )
        })
        .collect::<Vec<_>>();
    lines.push("100 -9 999 999 999".into());
    lines.extend(instructions.iter().map(|instruction| {
        let op = instruction.op.split_whitespace().collect::<String>();
        format!(
            "{:03} {} {:03} {:03} {:03}{}",
            instruction.locality,
            op,
            instruction.first,
            instruction.second,
            instruction.result,
            format_source_comment(&instruction.comment)
        )
    }));
    lines.join("\n")
}

fn format_source_comment(comment: &str) -> String {
    let comment = comment
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if comment.is_empty() {
        String::new()
    } else {
        format!(" ; {comment}")
    }
}

fn parse_source(
    source: &str,
    diagnostics: &mut Vec<MachineDiagnostic>,
) -> (Vec<DataCell>, Vec<InstructionCell>) {
    let mut data = Vec::new();
    let mut instructions = Vec::new();
    let mut delimiter_seen = false;
    for raw in source.lines() {
        let (code, comment) = split_source_comment(raw);
        let compact = code
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect::<String>();
        if compact.is_empty() {
            continue;
        }
        if compact.len() < 3 || !compact.as_bytes()[..3].iter().all(u8::is_ascii_digit) {
            diagnostics.push(MachineDiagnostic {
                phase: 1,
                severity: "error".into(),
                message: format!("Localidad inválida en la fila '{}'", raw.trim()),
                locality: None,
            });
            continue;
        }
        let locality = match compact[..3].parse::<usize>() {
            Ok(v) => v,
            Err(_) => {
                diagnostics.push(MachineDiagnostic {
                    phase: 1,
                    severity: "error".into(),
                    message: format!("Localidad inválida '{}'", &compact[..3]),
                    locality: None,
                });
                continue;
            }
        };
        let payload = &compact[3..];
        if locality < 100 {
            if delimiter_seen {
                diagnostics.push(MachineDiagnostic {
                    phase: 2,
                    severity: "error".into(),
                    message: "Los datos deben aparecer antes del delimitador".into(),
                    locality: Some(locality),
                });
            }
            let value = if payload.is_empty() {
                Some(0)
            } else {
                payload.parse::<i64>().ok()
            };
            if let Some(value) = value {
                data.push(DataCell {
                    locality,
                    value,
                    comment,
                });
            } else {
                diagnostics.push(MachineDiagnostic {
                    phase: 1,
                    severity: "error".into(),
                    message: "Dato inválido en localidad 000-099".into(),
                    locality: Some(locality),
                });
            }
        } else if locality == 100 {
            if delimiter_seen {
                diagnostics.push(MachineDiagnostic {
                    phase: 2,
                    severity: "error".into(),
                    message: "El delimitador aparece más de una vez".into(),
                    locality: Some(100),
                });
            }
            if !instructions.is_empty() {
                diagnostics.push(MachineDiagnostic {
                    phase: 2,
                    severity: "error".into(),
                    message: "El delimitador debe aparecer antes de las instrucciones".into(),
                    locality: Some(100),
                });
            }
            if payload != "-9999999999" {
                diagnostics.push(MachineDiagnostic {
                    phase: 2,
                    severity: "error".into(),
                    message: "El delimitador debe ser 100 -9 999 999 999".into(),
                    locality: Some(100),
                });
            }
            delimiter_seen = true;
        } else if locality <= 999 {
            if !delimiter_seen {
                diagnostics.push(MachineDiagnostic {
                    phase: 2,
                    severity: "error".into(),
                    message: "Las instrucciones deben aparecer después del delimitador".into(),
                    locality: Some(locality),
                });
            }
            if payload.len() == 11 && payload.is_ascii() {
                let bytes = payload.as_bytes();
                if !matches!(bytes[0], b'+' | b'-') || !bytes[1].is_ascii_digit() {
                    diagnostics.push(MachineDiagnostic {
                        phase: 1,
                        severity: "error".into(),
                        message: "El opcode requiere signo y un dígito".into(),
                        locality: Some(locality),
                    });
                    continue;
                }
                let sign = bytes[0] as char;
                let opcode = bytes[1] as char;
                let operation = format!("{sign}{opcode}");
                let operands = [
                    parse_fixed_operand(&bytes[2..5], locality, diagnostics),
                    parse_fixed_operand(&bytes[5..8], locality, diagnostics),
                    parse_fixed_operand(&bytes[8..11], locality, diagnostics),
                ];
                instructions.push(InstructionCell {
                    locality,
                    op: operation,
                    first: operands[0],
                    second: operands[1],
                    result: operands[2],
                    comment,
                });
            } else {
                diagnostics.push(MachineDiagnostic {
                    phase: 1,
                    severity: "error".into(),
                    message: "La instrucción requiere signo, código de operación y tres operandos de tres dígitos".into(),
                    locality: Some(locality),
                });
            }
        } else {
            diagnostics.push(MachineDiagnostic {
                phase: 2,
                severity: "error".into(),
                message: "La instrucción excede la localidad 999".into(),
                locality: Some(locality),
            });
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
    (data, instructions)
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

fn parse_fixed_operand(
    token: &[u8],
    locality: usize,
    diagnostics: &mut Vec<MachineDiagnostic>,
) -> usize {
    let parsed = std::str::from_utf8(token)
        .ok()
        .filter(|digits| digits.len() == 3 && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|digits| digits.parse::<usize>().ok());
    match parsed {
        Some(v) => v,
        None => {
            diagnostics.push(MachineDiagnostic {
                phase: 1,
                severity: "error".into(),
                message: "Cada operando debe contener exactamente tres dígitos".into(),
                locality: Some(locality),
            });
            0
        }
    }
}

fn validate(
    data: &[DataCell],
    instructions: &[InstructionCell],
    diagnostics: &mut Vec<MachineDiagnostic>,
) {
    let mut seen = HashMap::new();
    for cell in data {
        if cell.locality >= 100 {
            diagnostics.push(MachineDiagnostic {
                phase: 3,
                severity: "error".into(),
                message: "Los datos deben ocupar 000-099".into(),
                locality: Some(cell.locality),
            });
        }
        if cell.locality == 0 && cell.value != 0 {
            diagnostics.push(MachineDiagnostic {
                phase: 3,
                severity: "error".into(),
                message: "La localidad 000 es constante cero".into(),
                locality: Some(0),
            });
        }
        if seen.insert(cell.locality, 1).is_some() {
            diagnostics.push(MachineDiagnostic {
                phase: 3,
                severity: "error".into(),
                message: "Localidad de dato duplicada".into(),
                locality: Some(cell.locality),
            });
        }
    }
    let mut instruction_localities = HashMap::new();
    for instruction in instructions {
        if instruction_localities
            .insert(instruction.locality, ())
            .is_some()
        {
            diagnostics.push(MachineDiagnostic {
                phase: 3,
                severity: "error".into(),
                message: "Localidad de instrucción duplicada".into(),
                locality: Some(instruction.locality),
            });
        }
        if instruction.locality <= 100 || instruction.locality > 999 {
            diagnostics.push(MachineDiagnostic {
                phase: 3,
                severity: "error".into(),
                message: "Las instrucciones deben comenzar en 101".into(),
                locality: Some(instruction.locality),
            });
        }
        if ![
            "+0", "+1", "+2", "+3", "+4", "+5", "+6", "+7", "+8", "+9", "-1", "-2", "-3", "-4",
            "-5", "-6", "-8",
        ]
        .contains(&instruction.op.as_str())
        {
            diagnostics.push(MachineDiagnostic {
                phase: 3,
                severity: "error".into(),
                message: format!("Operación '{}' no reconocida", instruction.op),
                locality: Some(instruction.locality),
            });
        }
        let control_flow = matches!(instruction.op.as_str(), "+4" | "-4" | "+5" | "-5" | "+7");
        let required_zero_operands: &[(&str, usize)] = match instruction.op.as_str() {
            "+0" | "+3" | "-3" => &[("Op2", instruction.second)],
            "+8" => &[("Op1", instruction.first), ("Op2", instruction.second)],
            "-8" => &[("Op2", instruction.second), ("Op3", instruction.result)],
            "+9" => &[
                ("Op1", instruction.first),
                ("Op2", instruction.second),
                ("Op3", instruction.result),
            ],
            _ => &[],
        };
        for (operand, value) in required_zero_operands {
            if *value != 0 {
                diagnostics.push(MachineDiagnostic {
                    phase: 3,
                    severity: "error".into(),
                    message: format!(
                        "{operand} debe ser 000 para la operación {}",
                        instruction.op
                    ),
                    locality: Some(instruction.locality),
                });
            }
        }
        if instruction.first >= 100 || instruction.second >= 100 {
            diagnostics.push(MachineDiagnostic {
                phase: 3,
                severity: "error".into(),
                message: "Los operandos deben usar localidades 000-099".into(),
                locality: Some(instruction.locality),
            });
        }
        if control_flow {
            if !(101..=999).contains(&instruction.result) {
                diagnostics.push(MachineDiagnostic {
                    phase: 3,
                    severity: "error".into(),
                    message: "El destino de salto debe estar entre 101 y 999".into(),
                    locality: Some(instruction.locality),
                });
            }
        } else if instruction.result >= 100 {
            diagnostics.push(MachineDiagnostic {
                phase: 3,
                severity: "error".into(),
                message: "El destino de datos debe estar entre 000 y 099".into(),
                locality: Some(instruction.locality),
            });
        }
        let writes_result = matches!(
            instruction.op.as_str(),
            "+0" | "+1" | "+2" | "+3" | "-1" | "-2" | "-3" | "-6" | "+8"
        );
        if writes_result && instruction.result == 0 {
            diagnostics.push(MachineDiagnostic {
                phase: 3,
                severity: "error".into(),
                message: "La localidad 000 es constante y no admite escritura".into(),
                locality: Some(instruction.locality),
            });
        }
        if instruction.op == "+7" && instruction.first == 0 {
            diagnostics.push(MachineDiagnostic {
                phase: 3,
                severity: "error".into(),
                message: "La localidad 000 es constante y no se puede incrementar".into(),
                locality: Some(instruction.locality),
            });
        }
    }
    if instructions.iter().all(|i| i.locality != 101) {
        diagnostics.push(MachineDiagnostic {
            phase: 3,
            severity: "error".into(),
            message: "El programa debe iniciar en la localidad 101".into(),
            locality: Some(101),
        });
    }
}

fn assemble(instructions: &[Quadruple], diagnostics: &mut Vec<MachineDiagnostic>) {
    let code_addresses: HashMap<usize, ()> =
        instructions.iter().map(|i| (i.locality, ())).collect();
    for instruction in instructions
        .iter()
        .filter(|i| matches!(i.op.as_str(), "+4" | "-4" | "+5" | "-5" | "+7"))
    {
        if !code_addresses.contains_key(&instruction.result) {
            diagnostics.push(MachineDiagnostic {
                phase: 7,
                severity: "error".into(),
                message: "El destino de salto no contiene una instrucción".into(),
                locality: Some(instruction.locality),
            });
        }
    }
    if !instructions
        .iter()
        .any(|instruction| instruction.op == "+9")
    {
        diagnostics.push(MachineDiagnostic {
            phase: 7,
            severity: "error".into(),
            message: "El programa no contiene una instrucción FIN (+9)".into(),
            locality: instructions.last().map(|i| i.locality),
        });
    }
    for instruction in instructions.iter().filter(|i| i.op != "+9") {
        let next = instruction.locality + 1;
        if !code_addresses.contains_key(&next) {
            diagnostics.push(MachineDiagnostic {
                phase: 7,
                severity: "error".into(),
                message: format!(
                    "La ejecución secuencial requiere una instrucción en la localidad {:03}",
                    next
                ),
                locality: Some(instruction.locality),
            });
        }
    }
}

fn optimize(mut quads: Vec<Quadruple>) -> Vec<Quadruple> {
    for quad in &mut quads {
        if quad.op == "+1" && quad.second == 0 {
            quad.op = "+0".into();
        } else if quad.op == "+2" && (quad.first == 0 || quad.second == 0) {
            quad.op = "+0".into();
            quad.first = 0;
            quad.second = 0;
        }
    }
    quads
}

fn vector_address(base: usize, index: i64) -> Option<usize> {
    let base = i64::try_from(base).ok()?;
    let address = base.checked_add(1)?.checked_add(index)?;
    if address <= base || address >= 100 {
        return None;
    }
    usize::try_from(address).ok()
}

fn quadruples_for_object(quads: &[Quadruple]) -> Vec<Quadruple> {
    quads.to_vec()
}

fn execute(
    memory: &[i64],
    quads: &[Quadruple],
    inputs: &[i64],
    diagnostics: &mut Vec<MachineDiagnostic>,
) -> (Vec<i64>, Vec<RamStep>) {
    const MAX_EXECUTION_STEPS: usize = 10_000;
    let mut ram = memory.to_vec();
    let mut outputs = Vec::new();
    let mut steps = Vec::new();
    let mut pc = 0usize;
    let mut input_index = 0usize;
    let mut guard = 0usize;
    let mut finished = false;
    let mut quad_by_locality: HashMap<usize, &Quadruple> = HashMap::new();
    for q in quads {
        quad_by_locality.insert(q.locality, q);
    }
    let mut locality = quads.first().map(|q| q.locality).unwrap_or(101);

    while let Some(quad) = quad_by_locality.get(&locality).copied() {
        if guard >= MAX_EXECUTION_STEPS {
            diagnostics.push(MachineDiagnostic {
                phase: 8,
                severity: "error".into(),
                message: "Ejecución detenida por límite de seguridad".into(),
                locality: Some(locality),
            });
            break;
        }
        guard += 1;
        let message;
        match quad.op.as_str() {
            "+0" => {
                let value = ram.get(quad.first).copied().unwrap_or(0);
                ram[quad.result] = value;
                message = format!("MOVE {} → {}", quad.first, quad.result);
                locality += 1;
            }
            "+1" => {
                let a = ram.get(quad.first).copied().unwrap_or(0);
                let b = ram.get(quad.second).copied().unwrap_or(0);
                let Some(value) = a.checked_add(b) else {
                    diagnostics.push(MachineDiagnostic {
                        phase: 8,
                        severity: "error".into(),
                        message: "Desbordamiento en suma".into(),
                        locality: Some(locality),
                    });
                    break;
                };
                ram[quad.result] = value;
                message = format!("SUMA {} + {} = {}", a, b, value);
                locality += 1;
            }
            "+2" => {
                let a = ram.get(quad.first).copied().unwrap_or(0);
                let b = ram.get(quad.second).copied().unwrap_or(0);
                let Some(value) = a.checked_mul(b) else {
                    diagnostics.push(MachineDiagnostic {
                        phase: 8,
                        severity: "error".into(),
                        message: "Desbordamiento en multiplicación".into(),
                        locality: Some(locality),
                    });
                    break;
                };
                ram[quad.result] = value;
                message = format!("MULTIPLICACIÓN {} * {} = {}", a, b, value);
                locality += 1;
            }
            "+3" => {
                let value = ram.get(quad.first).copied().unwrap_or(0);
                let Some(squared) = value.checked_mul(value) else {
                    diagnostics.push(MachineDiagnostic {
                        phase: 8,
                        severity: "error".into(),
                        message: "Desbordamiento en cuadrado".into(),
                        locality: Some(locality),
                    });
                    break;
                };
                ram[quad.result] = squared;
                message = format!("CUADRADO {} = {}", value, squared);
                locality += 1;
            }
            "-1" => {
                let a = ram.get(quad.first).copied().unwrap_or(0);
                let b = ram.get(quad.second).copied().unwrap_or(0);
                let Some(value) = a.checked_sub(b) else {
                    diagnostics.push(MachineDiagnostic {
                        phase: 8,
                        severity: "error".into(),
                        message: "Desbordamiento en resta".into(),
                        locality: Some(locality),
                    });
                    break;
                };
                ram[quad.result] = value;
                message = format!("RESTA {} - {} = {}", a, b, value);
                locality += 1;
            }
            "-3" => {
                let value = ram.get(quad.first).copied().unwrap_or(0);
                if value < 0 {
                    diagnostics.push(MachineDiagnostic {
                        phase: 8,
                        severity: "error".into(),
                        message: "Raíz cuadrada de número negativo".into(),
                        locality: Some(locality),
                    });
                    break;
                }
                let root = integer_sqrt(value as u64) as i64;
                ram[quad.result] = root;
                message = format!("RAÍZ entera de {} = {}", value, root);
                locality += 1;
            }
            "+4" | "-4" | "+5" | "-5" => {
                let a = ram.get(quad.first).copied().unwrap_or(0);
                let b = ram.get(quad.second).copied().unwrap_or(0);
                let jump = match quad.op.as_str() {
                    "+4" => a == b,
                    "-4" => a != b,
                    "+5" => a >= b,
                    "-5" => a <= b,
                    _ => false,
                };
                message = format!("SALTO {} si {} {} {}", quad.result, a, quad.op, b);
                locality = if jump { quad.result } else { locality + 1 };
            }
            "+6" => {
                let iii = ram.get(quad.second).copied().unwrap_or(0);
                let value = ram.get(quad.result).copied().unwrap_or(0);
                let Some(address) = vector_address(quad.first, iii) else {
                    diagnostics.push(MachineDiagnostic {
                        phase: 8,
                        severity: "error".into(),
                        message: format!(
                            "Acceso vectorial fuera del arreglo con base {:03} e índice {}",
                            quad.first, iii
                        ),
                        locality: Some(locality),
                    });
                    break;
                };
                ram[address] = value;
                message = format!(
                    "A[i] GUARDAR i={} dirección={} valor={}",
                    iii, address, value
                );
                locality += 1;
            }
            "-6" => {
                let iii = ram.get(quad.second).copied().unwrap_or(0);
                let Some(address) = vector_address(quad.first, iii) else {
                    diagnostics.push(MachineDiagnostic {
                        phase: 8,
                        severity: "error".into(),
                        message: format!(
                            "Acceso vectorial fuera del arreglo con base {:03} e índice {}",
                            quad.first, iii
                        ),
                        locality: Some(locality),
                    });
                    break;
                };
                let value = ram[address];
                ram[quad.result] = value;
                message = format!("A[i] LEER i={} dirección={} valor={}", iii, address, value);
                locality += 1;
            }
            "+7" => {
                let i = ram.get(quad.first).copied().unwrap_or(0);
                let n = ram.get(quad.second).copied().unwrap_or(0);
                let Some(value) = i.checked_add(1) else {
                    diagnostics.push(MachineDiagnostic {
                        phase: 8,
                        severity: "error".into(),
                        message: "Desbordamiento al incrementar".into(),
                        locality: Some(locality),
                    });
                    break;
                };
                ram[quad.first] = value;
                if value < n {
                    locality = quad.result;
                } else {
                    locality += 1;
                }
                message = format!("INCREMENTAR/COMPARAR i={} n={}", value, n);
            }
            "+8" => {
                let Some(value) = inputs.get(input_index).copied() else {
                    diagnostics.push(MachineDiagnostic {
                        phase: 8,
                        severity: "error".into(),
                        message: "No hay suficientes valores de entrada".into(),
                        locality: Some(locality),
                    });
                    break;
                };
                input_index += 1;
                if quad.result < ram.len() {
                    ram[quad.result] = value;
                }
                message = format!("LECTURA {} en localidad {:03}", value, quad.result);
                locality += 1;
            }
            "+9" => {
                finished = true;
                steps.push(RamStep {
                    pc: pc + 1,
                    locality,
                    quad: quad.clone(),
                    memory: ram.clone(),
                    output: outputs.clone(),
                    message: "FIN".into(),
                });
                break;
            }
            "-2" => {
                let numerator = ram.get(quad.first).copied().unwrap_or(0);
                let denominator = ram.get(quad.second).copied().unwrap_or(0);
                if denominator == 0 {
                    diagnostics.push(MachineDiagnostic {
                        phase: 8,
                        severity: "error".into(),
                        message: "División entre cero".into(),
                        locality: Some(locality),
                    });
                    break;
                }
                let Some(value) = numerator.checked_div(denominator) else {
                    diagnostics.push(MachineDiagnostic {
                        phase: 8,
                        severity: "error".into(),
                        message: "Desbordamiento en división entera".into(),
                        locality: Some(locality),
                    });
                    break;
                };
                ram[quad.result] = value;
                message = format!(
                    "DIVISIÓN ENTERA {} / {} = {}",
                    numerator, denominator, value
                );
                locality += 1;
            }
            "-8" => {
                let value = ram.get(quad.first).copied().unwrap_or(0);
                outputs.push(value);
                message = format!("ESCRITURA {} desde localidad {:03}", value, quad.first);
                locality += 1;
            }
            _ => {
                diagnostics.push(MachineDiagnostic {
                    phase: 8,
                    severity: "error".into(),
                    message: format!("Operación '{}' no ejecutable", quad.op),
                    locality: Some(locality),
                });
                break;
            }
        }
        pc += 1;
        steps.push(RamStep {
            pc,
            locality: quad.locality,
            quad: quad.clone(),
            memory: ram.clone(),
            output: outputs.clone(),
            message,
        });
    }
    if !finished
        && guard < MAX_EXECUTION_STEPS
        && !diagnostics
            .iter()
            .any(|d| d.phase == 8 && d.severity == "error")
    {
        let next = locality;
        diagnostics.push(MachineDiagnostic {
            phase: 8,
            severity: "error".into(),
            message: format!(
                "Ejecución terminó sin instrucción FIN en localidad {}",
                next
            ),
            locality: Some(next),
        });
    }
    if finished && input_index < inputs.len() {
        diagnostics.push(MachineDiagnostic {
            phase: 8,
            severity: "warning".into(),
            message: format!(
                "{} valor(es) de entrada no se consumieron",
                inputs.len() - input_index
            ),
            locality: None,
        });
    }
    (outputs, steps)
}

fn build_phases(
    diagnostics: &[MachineDiagnostic],
    quadruple_count: usize,
    optimized_len: usize,
    optimization_requested: bool,
    execution_attempted: bool,
) -> Vec<MachinePhase> {
    let phase_has_errors = |phase: usize| {
        diagnostics
            .iter()
            .any(|d| d.phase == phase && d.severity == "error")
    };
    let lexical_ok = !phase_has_errors(1);
    let syntax_ok = lexical_ok && !phase_has_errors(2);
    let semantic_ok = syntax_ok && !phase_has_errors(3);
    let intermediate_ok = semantic_ok && quadruple_count > 0;
    let optimization_ok = intermediate_ok;
    let codegen_ok = optimization_ok;
    let assembly_ok = codegen_ok && !phase_has_errors(7);
    let execution_ok = assembly_ok && execution_attempted && !phase_has_errors(8);

    let specs = [
        (
            1,
            "Análisis léxico",
            "Localidades, valores y operadores reconocidos".to_string(),
            lexical_ok,
        ),
        (
            2,
            "Análisis sintáctico",
            "Filas, orden de secciones y delimitador verificados".to_string(),
            syntax_ok,
        ),
        (
            3,
            "Análisis semántico",
            "Operaciones, operandos y destinos de datos verificados".to_string(),
            semantic_ok,
        ),
        (
            4,
            "Generación intermedia",
            format!("{} cuádruplas producidas", quadruple_count),
            intermediate_ok,
        ),
        (
            5,
            "Optimización",
            if optimization_requested {
                format!("{} cuádruplas en el código optimizado", optimized_len)
            } else {
                "Optimización omitida; se conserva el código intermedio".into()
            },
            optimization_ok,
        ),
        (
            6,
            "Generación de código",
            format!(
                "Objeto para RAM de 1000 enteros con {} instrucciones",
                optimized_len
            ),
            codegen_ok,
        ),
        (
            7,
            "Ensamblado",
            "Destinos de salto, caída secuencial y FIN verificados".to_string(),
            assembly_ok,
        ),
        (
            8,
            "Ejecutar en RAM",
            "VM int[1000] ejecutada paso a paso".to_string(),
            execution_ok,
        ),
    ];
    let mut previous_ok = true;
    specs
        .into_iter()
        .map(|(number, name, summary, stage_ok)| {
            let prior_ok = previous_ok;
            let success = prior_ok && stage_ok;
            previous_ok = success;
            let summary = if success {
                summary
            } else if !prior_ok {
                format!("No ejecutada: una fase anterior no terminó correctamente ({summary})")
            } else {
                format!("No completada: {summary}")
            };
            MachinePhase {
                number,
                name: name.into(),
                success,
                summary,
                diagnostics: diagnostics
                    .iter()
                    .filter(|d| d.phase == number)
                    .cloned()
                    .collect(),
            }
        })
        .collect()
}

fn integer_sqrt(value: u64) -> u64 {
    if value < 2 {
        return value;
    }
    let mut current = value;
    let mut next = (current + value / current) / 2;
    while next < current {
        current = next;
        next = (current + value / current) / 2;
    }
    current
}
