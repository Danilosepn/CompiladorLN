use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

mod frontend;

use frontend::{lex_source, parse_tokens, preprocess_source, LexedSource, ParsedSource};
pub use frontend::{DfaTrace, DfaTransition, MachineToken, ParseNode, PreprocessedLine};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Quadruple {
    pub locality: usize,
    #[serde(default)]
    pub source_locality: usize,
    pub op: String,
    pub first: usize,
    pub second: usize,
    pub result: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DataCell {
    pub locality: usize,
    pub value: i64,
    #[serde(default)]
    pub comment: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstructionCell {
    pub locality: usize,
    pub op: String,
    pub first: usize,
    pub second: usize,
    pub result: usize,
    #[serde(default)]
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
    pub details: Vec<String>,
    pub diagnostics: Vec<MachineDiagnostic>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SemanticReport {
    pub data_cells: usize,
    pub instructions: usize,
    pub data_operand_references: usize,
    pub jump_targets: Vec<usize>,
    pub vector_operations: Vec<usize>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct OptimizationChange {
    pub locality: usize,
    pub before: String,
    pub after: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BasicBlockReport {
    pub start: usize,
    pub end: usize,
    pub successors: Vec<usize>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct OptimizationReport {
    pub original_instruction_count: usize,
    pub optimized_instruction_count: usize,
    pub blocks: Vec<BasicBlockReport>,
    pub optimized_blocks: Vec<BasicBlockReport>,
    pub changes: Vec<OptimizationChange>,
    pub removed_localities: Vec<usize>,
    pub vector_barriers: Vec<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RamStep {
    pub pc: usize,
    pub locality: usize,
    pub source_locality: usize,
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
    pub words: Vec<ObjectWord>,
    pub quadruples: Vec<Quadruple>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObjectWord {
    pub locality: usize,
    pub source_locality: usize,
    pub word: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MachineResponse {
    pub success: bool,
    pub optimized: bool,
    pub source: String,
    pub inputs: Vec<i64>,
    pub outputs: Vec<i64>,
    pub preprocessed_lines: Vec<PreprocessedLine>,
    pub tokens: Vec<MachineToken>,
    pub dfa_trace: DfaTrace,
    pub parse_tree: ParseNode,
    pub data: Vec<DataCell>,
    pub instructions: Vec<InstructionCell>,
    pub semantic_report: SemanticReport,
    pub unoptimized_quadruples: Vec<Quadruple>,
    pub optimization_report: OptimizationReport,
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
    pub comments: Vec<String>,
    #[serde(default)]
    pub inputs: Vec<i64>,
    #[serde(default)]
    pub optimize: bool,
}

pub fn run_machine(request: &MachineRequest) -> MachineResponse {
    let mut diagnostics = Vec::new();
    let source = if let Some(source) = &request.source {
        source.clone()
    } else if !request.data.is_empty()
        || !request.instructions.is_empty()
        || !request.comments.is_empty()
    {
        source_from_tables(&request.data, &request.instructions, &request.comments)
    } else {
        String::new()
    };
    let preprocessed_lines = preprocess_source(&source);
    let lexed = lex_source(&preprocessed_lines, &mut diagnostics);
    let lexical_succeeded = !phase_has_errors(&diagnostics, 1);
    let parsed = if lexical_succeeded {
        parse_tokens(&lexed, &preprocessed_lines, &mut diagnostics)
    } else {
        ParsedSource {
            tree: ParseNode {
                kind: "Programa".into(),
                value: Some("Análisis sintáctico no ejecutado".into()),
                locality: None,
                children: Vec::new(),
            },
            ..ParsedSource::default()
        }
    };
    let syntax_succeeded = lexical_succeeded && !phase_has_errors(&diagnostics, 2);

    let mut data = parsed.data;
    let mut instructions = parsed.instructions;
    data.sort_by_key(|cell| cell.locality);
    instructions.sort_by_key(|instruction| instruction.locality);
    let semantic_report = if syntax_succeeded {
        validate(&data, &instructions, &mut diagnostics)
    } else {
        SemanticReport::default()
    };
    let semantic_succeeded = syntax_succeeded && !phase_has_errors(&diagnostics, 3);

    let unoptimized_quadruples = if semantic_succeeded {
        instructions
            .iter()
            .map(|instruction| Quadruple {
                locality: instruction.locality,
                source_locality: instruction.locality,
                op: instruction.op.clone(),
                first: instruction.first,
                second: instruction.second,
                result: instruction.result,
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let (optimized_quadruples, optimization_report) = if semantic_succeeded {
        optimize(&unoptimized_quadruples, &data, request.optimize)
    } else {
        (Vec::new(), OptimizationReport::default())
    };
    let mut object = if semantic_succeeded {
        generate_object(&optimized_quadruples)
    } else {
        empty_object()
    };
    let codegen_succeeded = semantic_succeeded
        && object.words.len() == optimized_quadruples.len()
        && object.quadruples.len() == optimized_quadruples.len();
    if semantic_succeeded && !codegen_succeeded {
        diagnostics.push(MachineDiagnostic {
            phase: 6,
            severity: "error".into(),
            message: "No se pudo codificar el objeto completo".into(),
            locality: None,
        });
        object = empty_object();
    }

    let object_instructions = if codegen_succeeded {
        match decode_object_words(&object.words) {
            Ok(decoded) => decoded,
            Err(error) => {
                diagnostics.push(MachineDiagnostic {
                    phase: 6,
                    severity: "error".into(),
                    message: error,
                    locality: None,
                });
                Vec::new()
            }
        }
    } else {
        Vec::new()
    };
    let decoded_object_succeeded =
        codegen_succeeded && object_instructions.len() == object.words.len();
    let mut assembly_details = if decoded_object_succeeded {
        assemble(&object_instructions, &data, &mut diagnostics)
    } else {
        Vec::new()
    };
    if request.optimize && semantic_succeeded {
        assembly_details.extend(verify_source_flow(
            &unoptimized_quadruples,
            &data,
            &mut diagnostics,
        ));
    }
    let assembly_succeeded = decoded_object_succeeded && !phase_has_errors(&diagnostics, 7);

    let mut memory = vec![0i64; 1000];
    for cell in &data {
        if cell.locality < 100 {
            memory[cell.locality] = cell.value;
        }
    }
    memory[100] = -9;
    for word in &object.words {
        memory[word.locality] = word.word;
    }

    let execution_attempted = assembly_succeeded && !phase_has_errors(&diagnostics, 6);
    let (outputs, steps) = if execution_attempted {
        execute(
            &memory,
            &object.words,
            object.entry,
            &request.inputs,
            &mut diagnostics,
        )
    } else {
        (Vec::new(), Vec::new())
    };
    let success = diagnostics.iter().all(|d| d.severity != "error");
    let execution_succeeded = execution_attempted && !phase_has_errors(&diagnostics, 8);

    let phases = build_phases(
        [
            lexical_succeeded,
            syntax_succeeded,
            semantic_succeeded,
            semantic_succeeded,
            semantic_succeeded,
            codegen_succeeded && !phase_has_errors(&diagnostics, 6),
            assembly_succeeded,
            execution_succeeded,
        ],
        [
            preprocessing_details(&preprocessed_lines, &lexed),
            parse_tree_lines(&parsed.tree),
            semantic_details(&semantic_report),
            ir_details(&unoptimized_quadruples),
            optimization_details(
                &optimization_report,
                request.optimize,
                &optimized_quadruples,
            ),
            object_details(&object),
            assembly_details,
            execution_details(&steps, &outputs),
        ],
        &diagnostics,
    );
    MachineResponse {
        success,
        optimized: request.optimize,
        source,
        inputs: request.inputs.clone(),
        outputs,
        preprocessed_lines,
        tokens: lexed.tokens,
        dfa_trace: lexed.trace,
        parse_tree: parsed.tree,
        data,
        instructions,
        semantic_report,
        unoptimized_quadruples,
        optimization_report,
        quadruples: optimized_quadruples,
        object,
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

fn source_from_tables(
    data: &[DataCell],
    instructions: &[InstructionCell],
    comments: &[String],
) -> String {
    let mut data = data.to_vec();
    let mut instructions = instructions.to_vec();
    data.sort_by_key(|cell| cell.locality);
    instructions.sort_by_key(|instruction| instruction.locality);

    let mut lines = comments
        .iter()
        .flat_map(|comment| comment.lines())
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| format!("# {line}"))
        .collect::<Vec<_>>();
    lines.extend(data.iter().map(|cell| {
        format!(
            "{:03} {}{}",
            cell.locality,
            cell.value,
            format_source_comment(&cell.comment)
        )
    }));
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

fn validate(
    data: &[DataCell],
    instructions: &[InstructionCell],
    diagnostics: &mut Vec<MachineDiagnostic>,
) -> SemanticReport {
    let mut seen = HashMap::new();
    let mut jump_targets = Vec::new();
    let mut vector_operations = Vec::new();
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
        if matches!(instruction.op.as_str(), "+6" | "-6") {
            vector_operations.push(instruction.locality);
            if instruction.first >= 99 {
                diagnostics.push(MachineDiagnostic {
                    phase: 3,
                    severity: "error".into(),
                    message: "La base vectorial debe dejar al menos una localidad de elemento antes de 100".into(),
                    locality: Some(instruction.locality),
                });
            }
        }
        if control_flow {
            jump_targets.push(instruction.result);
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
    let data_operand_references = instructions
        .iter()
        .map(|instruction| match instruction.op.as_str() {
            "+0" | "+3" | "-3" => 1,
            "+1" | "+2" | "-1" | "-2" | "+4" | "-4" | "+5" | "-5" | "+7" => 2,
            "+6" | "-6" => 3,
            "+8" | "-8" => 1,
            _ => 0,
        })
        .sum();
    SemanticReport {
        data_cells: data.len(),
        instructions: instructions.len(),
        data_operand_references,
        jump_targets,
        vector_operations,
    }
}

fn assemble(
    instructions: &[Quadruple],
    data: &[DataCell],
    diagnostics: &mut Vec<MachineDiagnostic>,
) -> Vec<String> {
    let mut details = verify_source_flow(instructions, data, diagnostics);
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
    } else {
        let fin = instructions
            .iter()
            .find(|instruction| instruction.op == "+9")
            .map(|instruction| instruction.locality)
            .unwrap_or_default();
        details.push(format!("FIN (+9) presente en localidad {fin:03}"));
    }
    details
}

fn verify_source_flow(
    instructions: &[Quadruple],
    data: &[DataCell],
    diagnostics: &mut Vec<MachineDiagnostic>,
) -> Vec<String> {
    let addresses = instructions
        .iter()
        .enumerate()
        .map(|(index, instruction)| (instruction.locality, index))
        .collect::<HashMap<_, _>>();
    let localities = instructions
        .iter()
        .map(|instruction| instruction.locality)
        .collect::<BTreeSet<_>>();
    let branch_outcomes = analyze_branch_outcomes(
        instructions,
        data,
        instructions.first().map(|instruction| instruction.locality),
    );
    let reachable = reachable_instructions(instructions, &localities, &branch_outcomes);
    let mut details = Vec::new();

    for instruction in instructions
        .iter()
        .filter(|instruction| is_branch(&instruction.op))
    {
        if !addresses.contains_key(&instruction.result) {
            diagnostics.push(MachineDiagnostic {
                phase: 7,
                severity: "error".into(),
                message: "El destino de salto no contiene una instrucción".into(),
                locality: Some(instruction.source_locality),
            });
        } else {
            details.push(format!(
                "{:03}: destino de salto {:03} existe",
                instruction.source_locality, instruction.result
            ));
        }
    }

    for (index, instruction) in instructions.iter().enumerate() {
        if !reachable[index] || instruction.op == "+9" {
            continue;
        }
        let next = instruction.locality + 1;
        if !addresses.contains_key(&next) {
            diagnostics.push(MachineDiagnostic {
                phase: 7,
                severity: "error".into(),
                message: format!(
                    "La ejecución secuencial requiere una instrucción en la localidad {:03}",
                    next
                ),
                locality: Some(instruction.source_locality),
            });
        } else {
            details.push(format!(
                "{:03}: caída secuencial a {:03} disponible",
                instruction.source_locality, next
            ));
        }
    }
    details
}

fn optimize(
    quads: &[Quadruple],
    data: &[DataCell],
    enabled: bool,
) -> (Vec<Quadruple>, OptimizationReport) {
    let blocks = build_basic_blocks(quads);
    let mut report = OptimizationReport {
        original_instruction_count: quads.len(),
        optimized_instruction_count: quads.len(),
        blocks,
        vector_barriers: quads
            .iter()
            .filter(|quad| matches!(quad.op.as_str(), "+6" | "-6"))
            .map(|quad| quad.locality)
            .collect(),
        ..OptimizationReport::default()
    };
    let mut optimized = quads.to_vec();
    if !enabled {
        report.optimized_blocks = build_basic_blocks(&optimized);
        return (optimized, report);
    }

    let initial_entry = quads.first().map(|quad| quad.source_locality);
    let has_back_edge_to_entry = initial_entry.is_some_and(|entry| {
        quads
            .iter()
            .any(|quad| is_branch(&quad.op) && quad.result == entry)
    });
    let locality_indices = quads
        .iter()
        .enumerate()
        .map(|(index, quad)| (quad.locality, index))
        .collect::<HashMap<_, _>>();
    for (block_index, block) in report.blocks.iter().enumerate() {
        let mut known = [None; 100];
        if block_index == 0 && !has_back_edge_to_entry {
            known.fill(Some(0));
            for cell in data {
                if cell.locality < known.len() {
                    known[cell.locality] = Some(cell.value);
                }
            }
        }
        let Some(start) = locality_indices.get(&block.start).copied() else {
            continue;
        };
        let Some(end) = locality_indices.get(&block.end).copied() else {
            continue;
        };
        for index in start..=end {
            let quad = &mut optimized[index];
            let before = format_quadruple(quad);
            let first_value = known.get(quad.first).copied().flatten();
            let second_value = known.get(quad.second).copied().flatten();
            let mut reason = None;
            let result_value = match quad.op.as_str() {
                "+0" => first_value,
                "+1" => {
                    if second_value == Some(0) {
                        quad.op = "+0".into();
                        quad.second = 0;
                        reason = Some("suma con cero".into());
                        first_value
                    } else if first_value == Some(0) {
                        quad.op = "+0".into();
                        quad.first = quad.second;
                        quad.second = 0;
                        reason = Some("cero más un valor".into());
                        second_value
                    } else {
                        first_value
                            .zip(second_value)
                            .and_then(|(first, second)| first.checked_add(second))
                    }
                }
                "+2" => {
                    if first_value == Some(0) || second_value == Some(0) {
                        quad.op = "+0".into();
                        quad.first = 0;
                        quad.second = 0;
                        reason = Some("producto por cero".into());
                        Some(0)
                    } else if first_value == Some(1) {
                        quad.op = "+0".into();
                        quad.first = quad.second;
                        quad.second = 0;
                        reason = Some("producto por uno".into());
                        second_value
                    } else if second_value == Some(1) {
                        quad.op = "+0".into();
                        quad.second = 0;
                        reason = Some("producto por uno".into());
                        first_value
                    } else {
                        first_value
                            .zip(second_value)
                            .and_then(|(first, second)| first.checked_mul(second))
                    }
                }
                "-1" => {
                    if second_value == Some(0) {
                        quad.op = "+0".into();
                        quad.second = 0;
                        reason = Some("resta de cero".into());
                        first_value
                    } else {
                        first_value
                            .zip(second_value)
                            .and_then(|(first, second)| first.checked_sub(second))
                    }
                }
                "-2" => {
                    if second_value == Some(1) {
                        quad.op = "+0".into();
                        quad.second = 0;
                        reason = Some("división por uno".into());
                        first_value
                    } else if first_value == Some(0)
                        && second_value.is_some_and(|denominator| denominator != 0)
                    {
                        quad.op = "+0".into();
                        quad.first = 0;
                        quad.second = 0;
                        reason = Some("cero dividido por un valor no nulo".into());
                        Some(0)
                    } else {
                        first_value
                            .zip(second_value)
                            .and_then(|(numerator, denominator)| {
                                (denominator != 0)
                                    .then(|| numerator.checked_div(denominator))
                                    .flatten()
                            })
                    }
                }
                "+3" if first_value == Some(0) => {
                    quad.op = "+0".into();
                    quad.first = 0;
                    reason = Some("cuadrado de cero".into());
                    Some(0)
                }
                "+3" if first_value == Some(1) => {
                    quad.op = "+0".into();
                    quad.second = 0;
                    reason = Some("cuadrado de uno".into());
                    first_value
                }
                "+3" => first_value.and_then(|value| value.checked_mul(value)),
                "-3" if matches!(first_value, Some(0 | 1)) => {
                    quad.op = "+0".into();
                    quad.second = 0;
                    reason = Some("raíz entera de cero o uno".into());
                    first_value
                }
                "-3" => first_value
                    .and_then(|value| (value >= 0).then(|| integer_sqrt(value as u64) as i64)),
                "+8" | "-6" => None,
                _ => None,
            };
            if matches!(
                quad.op.as_str(),
                "+6" | "-6" | "+7" | "+4" | "-4" | "+5" | "-5"
            ) {
                known.fill(None);
            } else if quad.op == "+8" {
                if quad.result < known.len() {
                    known[quad.result] = None;
                }
            } else if quad.op != "-8" && quad.op != "+9" {
                if quad.result < known.len() {
                    known[quad.result] = result_value;
                }
            }
            if let Some(reason) = reason {
                report.changes.push(OptimizationChange {
                    locality: quad.locality,
                    before,
                    after: format_quadruple(quad),
                    reason,
                });
            }
        }
    }

    let original_localities = quads
        .iter()
        .map(|quad| quad.source_locality)
        .collect::<BTreeSet<_>>();
    let original_by_locality = quads
        .iter()
        .map(|quad| (quad.source_locality, quad.clone()))
        .collect::<HashMap<_, _>>();
    let local_change_reasons = report
        .changes
        .iter()
        .map(|change| (change.locality, change.reason.clone()))
        .collect::<HashMap<_, _>>();
    let mut removed_reasons = BTreeMap::<usize, String>::new();

    loop {
        let branch_outcomes = analyze_branch_outcomes(&optimized, data, initial_entry);
        let reachable = reachable_instructions(&optimized, &original_localities, &branch_outcomes);
        let mut removed_this_pass = BTreeMap::<usize, String>::new();
        for (index, quad) in optimized.iter().enumerate() {
            if !reachable[index] {
                removed_this_pass.insert(quad.source_locality, "código inalcanzable".into());
            } else if branch_outcomes.get(&quad.source_locality) == Some(&false)
                && matches!(quad.op.as_str(), "+4" | "-4" | "+5" | "-5")
            {
                removed_this_pass.insert(
                    quad.source_locality,
                    "salto constante falso; continúa por caída secuencial".into(),
                );
            }
        }
        if !removed_this_pass.is_empty() {
            for (locality, reason) in removed_this_pass {
                removed_reasons.insert(locality, reason);
            }
            optimized.retain(|quad| !removed_reasons.contains_key(&quad.source_locality));
            continue;
        }

        let known_before = known_values_before(&optimized, data, initial_entry);
        let live_out = calculate_live_out(
            &optimized,
            &original_localities,
            &branch_outcomes,
            &reachable,
        );
        let mut dead_assignments = Vec::new();
        for (index, quad) in optimized.iter().enumerate() {
            let Some(destination) = assignment_destination(quad) else {
                continue;
            };
            if live_out[index][destination] {
                continue;
            }
            if assignment_is_nontrapping(quad, &known_before[index]) {
                dead_assignments.push(quad.source_locality);
            }
        }
        if dead_assignments.is_empty() {
            break;
        }
        for locality in dead_assignments {
            removed_reasons.insert(
                locality,
                "asignación muerta; resultado no usado y sin efecto observable".into(),
            );
        }
        optimized.retain(|quad| !removed_reasons.contains_key(&quad.source_locality));
    }

    let retained_by_source = optimized
        .iter()
        .map(|quad| (quad.source_locality, quad.clone()))
        .collect::<HashMap<_, _>>();
    let compact_addresses = optimized
        .iter()
        .enumerate()
        .map(|(index, quad)| (quad.source_locality, 101 + index))
        .collect::<HashMap<_, _>>();
    let mut relocation_changes = HashMap::<usize, String>::new();
    for quad in &mut optimized {
        let source_locality = quad.source_locality;
        let original_locality = quad.locality;
        let original_target = is_branch(&quad.op).then_some(quad.result);
        if let Some(target) = original_target {
            let relocated_target = compact_addresses.get(&target).copied().or_else(|| {
                original_localities
                    .range(target..)
                    .find_map(|candidate| compact_addresses.get(candidate).copied())
            });
            if let Some(target) = relocated_target {
                if quad.result != target {
                    quad.result = target;
                    relocation_changes.insert(
                        source_locality,
                        "destino de salto reubicado tras compactar el código".into(),
                    );
                }
            }
        }
        quad.locality = compact_addresses[&source_locality];
        if original_locality != quad.locality && !relocation_changes.contains_key(&source_locality)
        {
            relocation_changes.insert(
                source_locality,
                "instrucción reubicada tras eliminar código".into(),
            );
        }
    }

    let mut changes = BTreeMap::<usize, OptimizationChange>::new();
    for (locality, reason) in local_change_reasons {
        if removed_reasons.contains_key(&locality) {
            continue;
        }
        if let (Some(original), Some(final_quad)) = (
            original_by_locality.get(&locality),
            retained_by_source.get(&locality),
        ) {
            let mut final_quad = final_quad.clone();
            if let Some(relocated) = optimized
                .iter()
                .find(|quad| quad.source_locality == locality)
            {
                final_quad = relocated.clone();
            }
            changes.insert(
                locality,
                OptimizationChange {
                    locality,
                    before: format_quadruple(original),
                    after: format_quadruple(&final_quad),
                    reason,
                },
            );
        }
    }
    for (locality, reason) in &removed_reasons {
        if let Some(original) = original_by_locality.get(locality) {
            changes.insert(
                *locality,
                OptimizationChange {
                    locality: *locality,
                    before: format_quadruple(original),
                    after: "— eliminada".into(),
                    reason: reason.clone(),
                },
            );
        }
    }
    for (locality, reason) in relocation_changes {
        if changes.contains_key(&locality) {
            continue;
        }
        if let (Some(original), Some(final_quad)) = (
            original_by_locality.get(&locality),
            optimized
                .iter()
                .find(|quad| quad.source_locality == locality),
        ) {
            changes.insert(
                locality,
                OptimizationChange {
                    locality,
                    before: format_quadruple(original),
                    after: format_quadruple(final_quad),
                    reason,
                },
            );
        }
    }
    report.changes = changes.into_values().collect();
    report.removed_localities = removed_reasons.into_keys().collect();
    report.optimized_instruction_count = optimized.len();
    report.optimized_blocks = build_basic_blocks(&optimized);
    (optimized, report)
}

fn is_branch(op: &str) -> bool {
    matches!(op, "+4" | "-4" | "+5" | "-5" | "+7")
}

fn assignment_destination(quad: &Quadruple) -> Option<usize> {
    matches!(
        quad.op.as_str(),
        "+0" | "+1" | "+2" | "+3" | "-1" | "-2" | "-3"
    )
    .then_some(quad.result)
}

fn instruction_use_def(quad: &Quadruple) -> ([bool; 100], Option<usize>) {
    let mut uses = [false; 100];
    let mut read = |locality: usize| {
        if locality < uses.len() {
            uses[locality] = true;
        }
    };
    match quad.op.as_str() {
        "+0" | "+3" | "-3" => read(quad.first),
        "+1" | "+2" | "-1" | "-2" | "+4" | "-4" | "+5" | "-5" => {
            read(quad.first);
            read(quad.second);
        }
        "+6" => {
            read(quad.second);
            read(quad.result);
        }
        "-6" => read(quad.second),
        "+7" => {
            read(quad.first);
            read(quad.second);
        }
        "-8" => read(quad.first),
        _ => {}
    }
    let definition = match quad.op.as_str() {
        "+0" | "+1" | "+2" | "+3" | "-1" | "-2" | "-3" | "-6" | "+8" => Some(quad.result),
        "+7" => Some(quad.first),
        _ => None,
    }
    .filter(|locality| *locality < 100);
    (uses, definition)
}

fn eval_known_result(quad: &Quadruple, known: &[Option<i64>; 100]) -> Option<i64> {
    let first = known.get(quad.first).copied().flatten();
    let second = known.get(quad.second).copied().flatten();
    match quad.op.as_str() {
        "+0" => first,
        "+1" => first.zip(second).and_then(|(a, b)| a.checked_add(b)),
        "+2" => first.zip(second).and_then(|(a, b)| a.checked_mul(b)),
        "+3" => first.and_then(|value| value.checked_mul(value)),
        "-1" => first.zip(second).and_then(|(a, b)| a.checked_sub(b)),
        "-2" => first
            .zip(second)
            .and_then(|(a, b)| (b != 0).then(|| a.checked_div(b)).flatten()),
        "-3" => first.and_then(|value| (value >= 0).then(|| integer_sqrt(value as u64) as i64)),
        _ => None,
    }
}

fn known_values_before(
    quads: &[Quadruple],
    data: &[DataCell],
    initial_entry: Option<usize>,
) -> Vec<[Option<i64>; 100]> {
    let blocks = build_basic_blocks(quads);
    let locality_indices = quads
        .iter()
        .enumerate()
        .map(|(index, quad)| (quad.locality, index))
        .collect::<HashMap<_, _>>();
    let has_back_edge_to_entry = initial_entry.is_some_and(|entry| {
        quads
            .iter()
            .any(|quad| is_branch(&quad.op) && quad.result == entry)
    });
    let mut before = vec![[None; 100]; quads.len()];
    for (block_index, block) in blocks.iter().enumerate() {
        let Some(start) = locality_indices.get(&block.start).copied() else {
            continue;
        };
        let Some(end) = locality_indices.get(&block.end).copied() else {
            continue;
        };
        let mut known = [None; 100];
        known[0] = Some(0);
        if block_index == 0 && !has_back_edge_to_entry {
            known.fill(Some(0));
            for cell in data {
                if cell.locality < known.len() {
                    known[cell.locality] = Some(cell.value);
                }
            }
        }
        for index in start..=end {
            before[index] = known;
            let quad = &quads[index];
            let result = eval_known_result(quad, &known);
            if matches!(
                quad.op.as_str(),
                "+6" | "-6" | "+7" | "+4" | "-4" | "+5" | "-5"
            ) {
                known.fill(None);
                known[0] = Some(0);
            } else if quad.op == "+8" {
                if quad.result < known.len() {
                    known[quad.result] = None;
                }
            } else if let Some(destination) = assignment_destination(quad) {
                known[destination] = result;
            }
        }
    }
    before
}

fn analyze_branch_outcomes(
    quads: &[Quadruple],
    data: &[DataCell],
    initial_entry: Option<usize>,
) -> HashMap<usize, bool> {
    let known_before = known_values_before(quads, data, initial_entry);
    let mut outcomes = HashMap::new();
    for (index, quad) in quads
        .iter()
        .enumerate()
        .filter(|(_, quad)| is_branch(&quad.op))
    {
        let known = &known_before[index];
        let first = known.get(quad.first).copied().flatten();
        let second = known.get(quad.second).copied().flatten();
        let outcome = match (quad.op.as_str(), first, second) {
            ("+4", Some(a), Some(b)) => Some(a == b),
            ("-4", Some(a), Some(b)) => Some(a != b),
            ("+5", Some(a), Some(b)) => Some(a >= b),
            ("-5", Some(a), Some(b)) => Some(a <= b),
            ("+7", Some(i), Some(n)) => i.checked_add(1).map(|next| next < n),
            _ => None,
        };
        if let Some(outcome) = outcome {
            outcomes.insert(quad.source_locality, outcome);
        }
    }
    outcomes
}

fn resolve_active_index(
    target: usize,
    quads: &[Quadruple],
    original_localities: &BTreeSet<usize>,
    indices: &HashMap<usize, usize>,
) -> Option<usize> {
    indices.get(&target).copied().or_else(|| {
        original_localities
            .contains(&target)
            .then(|| quads.iter().position(|quad| quad.locality > target))
            .flatten()
    })
}

fn instruction_successors(
    index: usize,
    quads: &[Quadruple],
    original_localities: &BTreeSet<usize>,
    indices: &HashMap<usize, usize>,
    branch_outcomes: &HashMap<usize, bool>,
) -> Vec<usize> {
    let quad = &quads[index];
    if quad.op == "+9" {
        return Vec::new();
    }
    let mut successors = Vec::with_capacity(2);
    let mut add = |target: usize| {
        if let Some(next) = resolve_active_index(target, quads, original_localities, indices) {
            if !successors.contains(&next) {
                successors.push(next);
            }
        }
    };
    let fallthrough = quad.locality + 1;
    if is_branch(&quad.op) {
        match branch_outcomes.get(&quad.source_locality) {
            Some(true) => add(quad.result),
            Some(false) => add(fallthrough),
            None => {
                add(quad.result);
                add(fallthrough);
            }
        }
    } else {
        add(fallthrough);
    }
    successors
}

fn reachable_instructions(
    quads: &[Quadruple],
    original_localities: &BTreeSet<usize>,
    branch_outcomes: &HashMap<usize, bool>,
) -> Vec<bool> {
    let indices = quads
        .iter()
        .enumerate()
        .map(|(index, quad)| (quad.locality, index))
        .collect::<HashMap<_, _>>();
    let mut reachable = vec![false; quads.len()];
    let Some(entry) = original_localities.first().copied() else {
        return reachable;
    };
    let Some(entry_index) = resolve_active_index(entry, quads, original_localities, &indices)
    else {
        return reachable;
    };
    let mut pending = VecDeque::from([entry_index]);
    while let Some(index) = pending.pop_front() {
        if reachable[index] {
            continue;
        }
        reachable[index] = true;
        pending.extend(instruction_successors(
            index,
            quads,
            original_localities,
            &indices,
            branch_outcomes,
        ));
    }
    reachable
}

fn calculate_live_out(
    quads: &[Quadruple],
    original_localities: &BTreeSet<usize>,
    branch_outcomes: &HashMap<usize, bool>,
    reachable: &[bool],
) -> Vec<[bool; 100]> {
    let indices = quads
        .iter()
        .enumerate()
        .map(|(index, quad)| (quad.locality, index))
        .collect::<HashMap<_, _>>();
    let mut live_in = vec![[false; 100]; quads.len()];
    let mut live_out = vec![[false; 100]; quads.len()];
    loop {
        let mut changed = false;
        for index in (0..quads.len()).rev() {
            if !reachable[index] {
                continue;
            }
            let mut out = [false; 100];
            for successor in
                instruction_successors(index, quads, original_localities, &indices, branch_outcomes)
            {
                if reachable[successor] {
                    for locality in 0..100 {
                        out[locality] |= live_in[successor][locality];
                    }
                }
            }
            let (uses, definition) = instruction_use_def(&quads[index]);
            let mut input = out;
            if let Some(definition) = definition {
                input[definition] = false;
            }
            for locality in 0..100 {
                input[locality] |= uses[locality];
            }
            if out != live_out[index] || input != live_in[index] {
                live_out[index] = out;
                live_in[index] = input;
                changed = true;
            }
        }
        if !changed {
            return live_out;
        }
    }
}

fn assignment_is_nontrapping(quad: &Quadruple, known: &[Option<i64>; 100]) -> bool {
    let first = known.get(quad.first).copied().flatten();
    let second = known.get(quad.second).copied().flatten();
    match quad.op.as_str() {
        "+0" => true,
        "+1" => {
            second == Some(0)
                || first
                    .zip(second)
                    .is_some_and(|(a, b)| a.checked_add(b).is_some())
        }
        "+2" => {
            first == Some(0)
                || second == Some(0)
                || first
                    .zip(second)
                    .is_some_and(|(a, b)| a.checked_mul(b).is_some())
        }
        "+3" => first.is_some_and(|value| value.checked_mul(value).is_some()),
        "-1" => {
            second == Some(0)
                || first
                    .zip(second)
                    .is_some_and(|(a, b)| a.checked_sub(b).is_some())
        }
        "-2" => second.is_some_and(|denominator| {
            denominator != 0
                && (denominator == 1
                    || first.is_some_and(|numerator| numerator.checked_div(denominator).is_some()))
        }),
        "-3" => first.is_some_and(|value| value >= 0),
        _ => false,
    }
}

fn build_basic_blocks(quads: &[Quadruple]) -> Vec<BasicBlockReport> {
    if quads.is_empty() {
        return Vec::new();
    }
    let indices = quads
        .iter()
        .enumerate()
        .map(|(index, quad)| (quad.locality, index))
        .collect::<HashMap<_, _>>();
    let mut leaders = BTreeSet::from([quads[0].locality]);
    for (index, quad) in quads.iter().enumerate() {
        let is_branch = matches!(quad.op.as_str(), "+4" | "-4" | "+5" | "-5" | "+7");
        let is_barrier = matches!(quad.op.as_str(), "+6" | "-6" | "+8");
        if is_branch && indices.contains_key(&quad.result) {
            leaders.insert(quad.result);
        }
        if (is_branch || is_barrier) && quads.get(index + 1).is_some() {
            leaders.insert(quads[index + 1].locality);
        }
    }
    let leader_list = leaders.into_iter().collect::<Vec<_>>();
    leader_list
        .iter()
        .enumerate()
        .map(|(block_index, start)| {
            let first_index = indices.get(start).copied().unwrap_or_default();
            let last_index = leader_list
                .get(block_index + 1)
                .and_then(|next| indices.get(next))
                .copied()
                .map(|next_index| next_index.saturating_sub(1))
                .unwrap_or(quads.len() - 1)
                .max(first_index);
            let end_quad = &quads[last_index];
            let mut successors = Vec::new();
            if matches!(end_quad.op.as_str(), "+4" | "-4" | "+5" | "-5" | "+7") {
                if indices.contains_key(&end_quad.result) {
                    successors.push(end_quad.result);
                }
                let fallthrough = end_quad.locality + 1;
                if indices.contains_key(&fallthrough) && !successors.contains(&fallthrough) {
                    successors.push(fallthrough);
                }
            } else if end_quad.op != "+9" {
                let fallthrough = end_quad.locality + 1;
                if indices.contains_key(&fallthrough) {
                    successors.push(fallthrough);
                }
            }
            BasicBlockReport {
                start: *start,
                end: quads[last_index].locality,
                successors,
            }
        })
        .collect()
}

fn generate_object(quads: &[Quadruple]) -> ObjectData {
    let words = quads
        .iter()
        .map(|quad| ObjectWord {
            locality: quad.locality,
            source_locality: quad.source_locality,
            word: encode_quadruple(quad),
        })
        .collect::<Vec<_>>();
    ObjectData {
        memory_size: 1000,
        entry: quads.first().map(|quad| quad.locality).unwrap_or(101),
        delimiter: -9,
        words,
        quadruples: quads.to_vec(),
    }
}

fn empty_object() -> ObjectData {
    ObjectData {
        memory_size: 1000,
        entry: 101,
        delimiter: -9,
        words: Vec::new(),
        quadruples: Vec::new(),
    }
}

fn encode_quadruple(quad: &Quadruple) -> i64 {
    let sign = if quad.op.starts_with('-') { -1 } else { 1 };
    let opcode = quad
        .op
        .get(1..)
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or_default();
    sign * (opcode * 1_000_000_000
        + quad.first as i64 * 1_000_000
        + quad.second as i64 * 1_000
        + quad.result as i64)
}

fn decode_object_words(words: &[ObjectWord]) -> Result<Vec<Quadruple>, String> {
    words
        .iter()
        .map(|object_word| {
            decode_object_word(
                object_word.locality,
                object_word.source_locality,
                object_word.word,
            )
        })
        .collect()
}

fn decode_object_word(
    locality: usize,
    source_locality: usize,
    word: i64,
) -> Result<Quadruple, String> {
    let magnitude = word
        .checked_abs()
        .ok_or_else(|| format!("Palabra objeto no representable en localidad {locality:03}"))?;
    let opcode = magnitude / 1_000_000_000;
    let operands = magnitude % 1_000_000_000;
    let first = operands / 1_000_000;
    let second = (operands / 1_000) % 1_000;
    let result = operands % 1_000;
    let sign = if word < 0 { '-' } else { '+' };
    let op = format!("{sign}{opcode}");
    if word == 0
        || opcode > 9
        || first > 999
        || second > 999
        || ![
            "+0", "+1", "+2", "+3", "+4", "+5", "+6", "+7", "+8", "+9", "-1", "-2", "-3", "-4",
            "-5", "-6", "-8",
        ]
        .contains(&op.as_str())
    {
        return Err(format!(
            "Palabra objeto inválida en localidad {locality:03}"
        ));
    }
    Ok(Quadruple {
        locality,
        source_locality,
        op,
        first: first as usize,
        second: second as usize,
        result: result as usize,
    })
}
fn format_quadruple(quad: &Quadruple) -> String {
    format!(
        "{:03} {} {:03} {:03} {:03}",
        quad.locality, quad.op, quad.first, quad.second, quad.result
    )
}

fn vector_address(base: usize, index: i64) -> Option<usize> {
    let base = i64::try_from(base).ok()?;
    let address = base.checked_add(1)?.checked_add(index)?;
    if address <= base || address >= 100 {
        return None;
    }
    usize::try_from(address).ok()
}

fn execute(
    memory: &[i64],
    object_words: &[ObjectWord],
    entry: usize,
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
    let source_localities = object_words
        .iter()
        .map(|word| (word.locality, word.source_locality))
        .collect::<HashMap<_, _>>();
    let mut locality = entry;

    loop {
        if guard >= MAX_EXECUTION_STEPS {
            diagnostics.push(MachineDiagnostic {
                phase: 8,
                severity: "error".into(),
                message: "Ejecución detenida por límite de seguridad".into(),
                locality: Some(locality),
            });
            break;
        }
        let Some(encoded_word) = ram.get(locality).copied() else {
            diagnostics.push(MachineDiagnostic {
                phase: 8,
                severity: "error".into(),
                message: format!("El contador de programa {locality:03} está fuera de RAM"),
                locality: Some(locality),
            });
            break;
        };
        let source_locality = source_localities
            .get(&locality)
            .copied()
            .unwrap_or(locality);
        let quad = match decode_object_word(locality, source_locality, encoded_word) {
            Ok(quad) => quad,
            Err(message) => {
                diagnostics.push(MachineDiagnostic {
                    phase: 8,
                    severity: "error".into(),
                    message: format!(
                        "No hay instrucción válida en la localidad {locality:03}: {message}"
                    ),
                    locality: Some(locality),
                });
                break;
            }
        };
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
                    source_locality,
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
            source_locality: quad.source_locality,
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

fn phase_has_errors(diagnostics: &[MachineDiagnostic], phase: usize) -> bool {
    diagnostics
        .iter()
        .any(|diagnostic| diagnostic.phase == phase && diagnostic.severity == "error")
}

fn preprocessing_details(lines: &[PreprocessedLine], lexed: &LexedSource) -> Vec<String> {
    vec![
        format!(
            "Preprocesamiento: {} líneas de código; comentarios y espacios retirados.",
            lines.len()
        ),
        format!(
            "AFD: {} transiciones procesadas; {} capturadas{}.",
            lexed.trace.total_steps,
            lexed.trace.steps.len(),
            if lexed.trace.truncated {
                " (traza truncada)"
            } else {
                ""
            }
        ),
        format!("Tokens reconocidos: {}", lexed.tokens.len()),
    ]
}

fn parse_tree_lines(tree: &ParseNode) -> Vec<String> {
    fn append(node: &ParseNode, depth: usize, output: &mut Vec<String>) {
        let indent = "  ".repeat(depth);
        let locality = node
            .locality
            .map(|value| format!(" [loc. {value:03}]"))
            .unwrap_or_default();
        let value = node
            .value
            .as_ref()
            .map(|value| format!(": {value}"))
            .unwrap_or_default();
        output.push(format!("{indent}{}{locality}{value}", node.kind));
        for child in &node.children {
            append(child, depth + 1, output);
        }
    }

    let mut output = Vec::new();
    append(tree, 0, &mut output);
    output
}

fn semantic_details(report: &SemanticReport) -> Vec<String> {
    let mut details = vec![
        format!("Declaraciones de datos: {}", report.data_cells),
        format!("Instrucciones verificadas: {}", report.instructions),
        format!(
            "Referencias a localidades de datos: {}",
            report.data_operand_references
        ),
    ];
    if report.jump_targets.is_empty() {
        details.push("El programa no contiene saltos.".into());
    } else {
        details.push(format!(
            "Destinos de salto: {}",
            report
                .jump_targets
                .iter()
                .map(|target| format!("{target:03}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    details.push(format!(
        "Operaciones vectoriales en: {}",
        if report.vector_operations.is_empty() {
            "ninguna".into()
        } else {
            report
                .vector_operations
                .iter()
                .map(|locality| format!("{locality:03}"))
                .collect::<Vec<_>>()
                .join(", ")
        }
    ));
    details
}

fn ir_details(quads: &[Quadruple]) -> Vec<String> {
    let mut details = vec![format!("IR: {} cuádruplas.", quads.len())];
    details.extend(quads.iter().map(format_quadruple));
    details
}

fn optimization_details(
    report: &OptimizationReport,
    enabled: bool,
    optimized: &[Quadruple],
) -> Vec<String> {
    let mut details = vec![format!(
        "Optimización {}: {} instrucciones de entrada, {} de salida, {} bloques de flujo.",
        if enabled { "activada" } else { "desactivada" },
        report.original_instruction_count,
        report.optimized_instruction_count,
        report.blocks.len()
    )];
    if !enabled {
        details.push("El IR se conserva sin transformaciones.".into());
    }
    for change in &report.changes {
        details.push(format!(
            "loc. {:03}: {} -> {} ({})",
            change.locality, change.before, change.after, change.reason
        ));
    }
    if !report.vector_barriers.is_empty() {
        details.push(format!(
            "Barreras de memoria vectorial en: {}",
            report
                .vector_barriers
                .iter()
                .map(|locality| format!("{locality:03}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    for block in &report.blocks {
        details.push(format!(
            "Bloque {:03}-{:03}; sucesores: {}",
            block.start,
            block.end,
            if block.successors.is_empty() {
                "ninguno".into()
            } else {
                block
                    .successors
                    .iter()
                    .map(|locality| format!("{locality:03}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        ));
    }
    if report.changes.is_empty() && enabled {
        details.push("No se encontraron transformaciones seguras.".into());
    }
    if optimized.is_empty() {
        details.push("No hay código optimizado porque una fase anterior falló.".into());
    }
    details
}

fn object_details(object: &ObjectData) -> Vec<String> {
    let mut details = vec![format!(
        "Objeto: RAM de {} palabras; entrada {:03}; delimitador {}.",
        object.memory_size, object.entry, object.delimiter
    )];
    details.extend(
        object
            .words
            .iter()
            .map(|word| format!("{:03}: {:+}", word.locality, word.word)),
    );
    details
}

fn execution_details(steps: &[RamStep], outputs: &[i64]) -> Vec<String> {
    let mut details = vec![
        format!("Pasos ejecutados: {}", steps.len()),
        format!(
            "Salida: {}",
            if outputs.is_empty() {
                "sin valores".into()
            } else {
                outputs
                    .iter()
                    .map(i64::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        ),
    ];
    details.extend(
        steps
            .iter()
            .take(128)
            .map(|step| format!("{:03}: {}", step.locality, step.message)),
    );
    if steps.len() > 128 {
        details.push(format!(
            "... {} pasos más; use la navegación de ejecución para recorrerlos.",
            steps.len() - 128
        ));
    }
    details
}

fn build_phases(
    stage_succeeded: [bool; 8],
    stage_details: [Vec<String>; 8],
    diagnostics: &[MachineDiagnostic],
) -> Vec<MachinePhase> {
    let names = [
        "Preprocesamiento y DFA léxico",
        "Análisis sintáctico descendente",
        "Análisis semántico",
        "Generación de representación intermedia",
        "Optimización de flujo",
        "Generación de código objeto",
        "Ensamblado y verificación",
        "Ejecución paso a paso en RAM",
    ];
    let mut previous_succeeded = true;
    names
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            let number = index + 1;
            let succeeded = previous_succeeded && stage_succeeded[index];
            let details = if previous_succeeded {
                stage_details[index].clone()
            } else {
                vec![format!(
                    "No ejecutada: la fase {} no terminó correctamente.",
                    number - 1
                )]
            };
            let summary = if succeeded {
                details
                    .first()
                    .cloned()
                    .unwrap_or_else(|| format!("{name} completado."))
            } else if !previous_succeeded {
                format!(
                    "No ejecutada: la fase {} no terminó correctamente.",
                    number - 1
                )
            } else {
                format!("No completada: revise los diagnósticos de la fase {number}.")
            };
            previous_succeeded = succeeded;
            MachinePhase {
                number,
                name: name.into(),
                success: succeeded,
                summary,
                details,
                diagnostics: diagnostics
                    .iter()
                    .filter(|diagnostic| diagnostic.phase == number)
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
