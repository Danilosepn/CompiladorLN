use compilador_ln::machine::{
    prescribed_data, prescribed_instructions, run_machine, MachineRequest,
};

fn exercise_source() -> &'static str {
    "000 0 ; constante cero\n001 0 ; índice\n002 0 ; cantidad de elementos\n003 0 ; suma\n004 0 ; promedio\n005 0 ; temporal\n006 0 ; base A\n100 -9 999 999 999 ; delimitador\n101 + 0 000 000 001 ; inicializar i\n102 + 0 000 000 002 ; inicializar n\n103 + 0 000 000 003 ; inicializar suma\n104 + 0 000 000 004 ; inicializar promedio\n105 + 0 000 000 005 ; inicializar temporal\n106 + 0 000 000 006 ; inicializar base A\n107 + 8 000 000 002 ; leer n\n108 + 8 000 000 005 ; leer elemento\n109 + 5 005 000 111 ; si elemento >= 0\n110 - 1 000 005 005 ; cambiar signo\n111 + 6 006 001 005 ; guardar A[i]\n112 + 7 001 002 108 ; continuar lectura\n113 + 0 000 000 001 ; reiniciar i\n114 - 6 006 001 005 ; leer A[i]\n115 + 1 003 005 003 ; acumular\n116 + 7 001 002 114 ; recorrer vector\n117 - 2 003 002 004 ; dividir suma/n\n118 - 8 004 000 000 ; imprimir\n119 + 9 000 000 000 ; fin"
}

#[test]
fn vector_resultado_6_con_y_sin_optimizacion() {
    for optimize in [false, true] {
        let response = run_machine(&MachineRequest {
            source: Some(exercise_source().into()),
            data: Vec::new(),
            instructions: Vec::new(),
            comments: Vec::new(),
            inputs: vec![3, 4, -6, 8],
            optimize,
        });
        assert!(response.success, "{:?}", response.diagnostics);
        assert_eq!(response.outputs, vec![6]);
        assert_eq!(response.phases.len(), 8);
        assert!(response.phases.iter().all(|phase| phase.success));
        assert!(response
            .steps
            .iter()
            .all(|step| step.locality == step.quad.locality));
        assert_eq!(response.object.memory_size, 1000);
        assert_eq!(response.object.entry, 101);
        assert_eq!(
            response.object.words.len(),
            response.optimization_report.optimized_instruction_count
        );
        if optimize {
            assert!(response
                .optimization_report
                .removed_localities
                .contains(&104));
        } else {
            assert_eq!(response.object.words.len(), 19);
        }
        for (locality, word) in [
            (101, 1),
            (110, -1_000_005_005),
            (111, 6_006_001_005),
            (118, -8_004_000_000),
            (119, 9_000_000_000),
        ] {
            assert_eq!(
                response
                    .object
                    .words
                    .iter()
                    .find(|word_entry| word_entry.source_locality == locality)
                    .unwrap()
                    .word,
                word
            );
        }
        assert_eq!(response.optimization_report.vector_barriers, vec![111, 114]);
        assert!(!response.optimization_report.blocks.is_empty());
        for locality in [109, 111, 112, 114, 116] {
            let original = response
                .unoptimized_quadruples
                .iter()
                .find(|quad| quad.source_locality == locality)
                .unwrap();
            let optimized = response
                .quadruples
                .iter()
                .find(|quad| quad.source_locality == locality)
                .unwrap();
            assert_eq!(original.op, optimized.op, "loc. {locality}");
        }
        if let Some(step) = response.steps.last() {
            assert_eq!(step.memory[0], 0);
            assert_eq!(step.memory[2], 3);
            assert_eq!(step.memory[7], 4);
            assert_eq!(step.memory[8], 6);
            assert_eq!(step.memory[9], 8);
            let fin_locality = response
                .object
                .words
                .iter()
                .find(|word_entry| word_entry.source_locality == 119)
                .unwrap()
                .locality;
            assert_eq!(step.memory[fin_locality], 9_000_000_000);
        }
    }
}

#[test]
fn cambiar_una_entrada_altera_el_promedio_absoluto() {
    let response = run_machine(&MachineRequest {
        source: Some(exercise_source().into()),
        data: Vec::new(),
        instructions: Vec::new(),
        comments: Vec::new(),
        inputs: vec![3, 1, -6, 8],
        optimize: false,
    });
    assert!(response.success, "{:?}", response.diagnostics);
    assert_eq!(response.outputs, vec![5]);
}

#[test]
fn n_no_se_incluye_en_el_vector_y_el_resultado_no_usa_ceil() {
    let response = run_machine(&MachineRequest {
        source: Some(exercise_source().into()),
        data: Vec::new(),
        instructions: Vec::new(),
        comments: Vec::new(),
        inputs: vec![3, 4, -6, 7],
        optimize: false,
    });
    assert_eq!(response.outputs, vec![5]);
}

#[test]
fn traduce_filas_de_editor_a_fuente_y_ejecuta_el_programa_original() {
    for optimize in [false, true] {
        let response = run_machine(&MachineRequest {
            source: None,
            data: prescribed_data(),
            instructions: prescribed_instructions(),
            comments: Vec::new(),
            inputs: vec![3, 4, -6, 8],
            optimize,
        });
        assert!(response.success, "{:?}", response.diagnostics);
        assert_eq!(response.outputs, vec![6]);
        assert!(response.source.contains("100 -9 999 999 999"));
        assert!(response.source.contains("101 +0 000 000 001"));
        assert!(response.source.contains("119 +9 000 000 000"));
        assert!(response.phases.iter().all(|phase| phase.success));
    }
}

#[test]
fn acepta_campos_contiguos_valor_omitido_y_comentarios_de_punto_y_coma() {
    let response = run_source(
        "000 ; cero\n001 ; inicializado por defecto\n100-9999999999; delimitador\n101+0000000001; mover cero\n102-8000000000; imprimir cero\n103+9000000000; fin",
        &[],
    );
    assert!(response.success, "{:?}", response.diagnostics);
    assert_eq!(response.outputs, vec![0]);
    assert_eq!(response.data[1].value, 0);
    assert_eq!(response.data[1].comment, "inicializado por defecto");
}

#[test]
fn preprocesa_tokeniza_con_afd_y_construye_arbol_descendente() {
    let response = run_source(
        "000 0 ; cero\n001 # valor predeterminado\n100 -9 999 999 999\n101 +8 000 000 001\n102 -8 001 000 000\n103 +9 000 000 000",
        &[7],
    );
    assert!(response.success, "{:?}", response.diagnostics);
    assert_eq!(response.outputs, vec![7]);
    assert_eq!(response.preprocessed_lines.len(), 6);
    assert_eq!(response.preprocessed_lines[1].code, "001");
    assert_eq!(
        response.preprocessed_lines[1].comment,
        "valor predeterminado"
    );
    assert!(response
        .tokens
        .iter()
        .any(|token| { token.kind == "Opcode" && token.lexeme == "+8" && token.line == 4 }));
    assert!(response.dfa_trace.total_steps > 0);
    assert_eq!(
        response
            .dfa_trace
            .steps
            .iter()
            .map(|step| step.character.chars().count())
            .sum::<usize>(),
        response.dfa_trace.total_steps
    );
    assert!(!response.dfa_trace.truncated);
    assert!(response
        .dfa_trace
        .steps
        .iter()
        .any(|step| step.emitted_token.as_deref() == Some("Opcode=+8")));
    assert_eq!(response.parse_tree.kind, "Programa");
    assert_eq!(response.parse_tree.children.len(), 6);
    assert_eq!(response.phases[0].name, "Preprocesamiento y DFA léxico");
    assert_eq!(response.phases[1].name, "Análisis sintáctico descendente");
    assert!(response
        .phases
        .iter()
        .all(|phase| !phase.details.is_empty()));
}

#[test]
fn api_permite_omitir_comentarios_en_filas() {
    let request: MachineRequest = serde_json::from_str(
        r#"{"data":[{"locality":0,"value":0}],"instructions":[{"locality":101,"op":"+9","first":0,"second":0,"result":0}]}"#,
    )
    .unwrap();
    assert_eq!(request.data[0].comment, "");
    assert_eq!(request.instructions[0].comment, "");
    let response = run_machine(&request);
    assert!(response.success, "{:?}", response.diagnostics);
}

#[test]
fn errores_lexicos_y_sintacticos_detienen_las_fases_posteriores() {
    let lexical = run_source(
        "000 0\n100 -9 999 999 999\n101 +8 000 00x 001\n102 +9 000 000 000",
        &[7],
    );
    assert!(!lexical.success);
    assert!(!lexical.phases[0].success);
    assert!(lexical.phases[1..].iter().all(|phase| !phase.success));
    assert!(
        lexical
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.phase == 1
                && diagnostic.message.contains("Línea 3, columna"))
    );
    assert!(lexical
        .dfa_trace
        .steps
        .iter()
        .any(|step| step.to_state == "Error"));

    let syntax = run_source("000 0\n100 -8 999 999 999\n101 +9 000 000 000", &[]);
    assert!(!syntax.success);
    assert!(syntax.phases[0].success);
    assert!(!syntax.phases[1].success);
    assert!(syntax.phases[2..].iter().all(|phase| !phase.success));
    assert!(syntax
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.phase == 2
            && diagnostic.message.contains("delimitador debe ser")));
    assert!(syntax.unoptimized_quadruples.is_empty());
    assert!(syntax.object.words.is_empty());
    assert!(syntax.phases[2..]
        .iter()
        .all(|phase| phase.details[0].starts_with("No ejecutada:")));

    let semantic = run_source("000 1\n100 -9 999 999 999\n101 +9 000 000 000", &[]);
    assert!(!semantic.success);
    assert!(semantic.phases[0].success && semantic.phases[1].success);
    assert!(!semantic.phases[2].success);
    assert!(semantic.phases[3..]
        .iter()
        .all(|phase| phase.details[0].starts_with("No ejecutada:")));
}

#[test]
fn traza_afd_mayor_a_4096_transiciones_se_conserva_completa() {
    let mut source = String::from("000 0\n100 -9 999 999 999\n");
    for _ in 0..400 {
        source.push_str("101 +8 000 000 001\n");
    }
    let response = run_source(&source, &[]);
    assert!(!response.success);
    assert!(response.dfa_trace.total_steps > 4096);
    assert!(!response.dfa_trace.truncated);
    assert_eq!(
        response
            .dfa_trace
            .steps
            .iter()
            .map(|step| step.character.chars().count())
            .sum::<usize>(),
        response.dfa_trace.total_steps
    );
}

#[test]
fn comentarios_independientes_no_consumen_localidades() {
    let response = run_machine(&MachineRequest {
        source: None,
        data: prescribed_data(),
        instructions: prescribed_instructions(),
        comments: vec!["comentario aparte".into(), "# nota adicional".into()],
        inputs: vec![3, 4, -6, 8],
        optimize: false,
    });
    assert!(response.success, "{:?}", response.diagnostics);
    assert_eq!(response.outputs, vec![6]);
    assert!(response.source.contains("# comentario aparte"));
    assert!(response.source.contains("# nota adicional"));
    assert!(response
        .object
        .words
        .iter()
        .any(|word| word.source_locality == 119));
}

fn run_source(source: &str, inputs: &[i64]) -> compilador_ln::machine::MachineResponse {
    run_machine(&MachineRequest {
        source: Some(source.into()),
        data: Vec::new(),
        instructions: Vec::new(),
        comments: Vec::new(),
        inputs: inputs.to_vec(),
        optimize: false,
    })
}

#[test]
fn operaciones_aritmeticas_y_move() {
    let source="000 0\n001 8\n002 2\n010 0\n011 0\n012 0\n013 0\n014 0\n015 0\n016 0\n100 -9 999 999 999\n101 +0 001 000 010\n102 +1 001 002 011\n103 +2 001 002 012\n104 +3 002 000 013\n105 -1 001 002 014\n106 -2 001 002 015\n107 -3 001 000 016\n108 -8 010 000 000\n109 -8 011 000 000\n110 -8 012 000 000\n111 -8 013 000 000\n112 -8 014 000 000\n113 -8 015 000 000\n114 -8 016 000 000\n115 +9 000 000 000";
    let response = run_source(source, &[]);
    assert!(response.success, "{:?}", response.diagnostics);
    assert_eq!(response.outputs, vec![8, 10, 16, 4, 6, 4, 2]);
}

#[test]
fn saltos_condicionales_no_escriben_en_memoria() {
    for (op, a, b, jumps) in [
        ("+4", 4, 4, true),
        ("-4", 4, 3, true),
        ("+5", 5, 4, true),
        ("+5", 4, 4, true),
        ("-5", 3, 4, true),
        ("-5", 4, 4, true),
        ("+4", 4, 3, false),
        ("-4", 4, 4, false),
        ("+5", 3, 4, false),
        ("-5", 5, 4, false),
    ] {
        let source=format!("000 0\n001 {a}\n002 {b}\n003 9\n004 8\n100 -9 999 999 999\n101 {op} 001 002 103\n102 -8 003 000 000\n103 -8 004 000 000\n104 +9 000 000 000");
        let response = run_source(&source, &[]);
        assert!(response.success, "{}: {:?}", op, response.diagnostics);
        assert_eq!(
            response.outputs.first() == Some(&8),
            jumps,
            "op={op}, a={a}, b={b}"
        );
    }
}

#[test]
fn acceso_vectorial_suma_entrada_y_fin() {
    let source="000 0\n001 0\n006 6\n007 0\n008 0\n009 0\n010 42\n011 0\n100 -9 999 999 999\n101 +8 000 000 001\n102 +6 006 001 010\n103 -6 006 001 011\n104 +1 011 010 012\n105 -8 012 000 000\n106 +9 000 000 000";
    let response = run_source(source, &[0]);
    assert!(response.success, "{:?}", response.diagnostics);
    assert_eq!(response.outputs, vec![84]);
    assert_eq!(response.steps.last().unwrap().memory[7], 42);
    assert_eq!(response.steps.last().unwrap().memory[0], 0);
}

#[test]
fn acceso_vectorial_rechaza_indices_negativos_y_overflow() {
    let source = "000 0\n001 0\n006 0\n010 42\n100 -9 999 999 999\n101 +8 000 000 001\n102 +6 006 001 010\n103 +9 000 000 000";
    for index in [-1, i64::MAX] {
        let response = run_source(source, &[index]);
        assert!(!response.success);
        assert!(response
            .diagnostics
            .iter()
            .any(|d| d.phase == 8 && d.message.contains("fuera del arreglo")));
    }
}

#[test]
fn rechaza_delimitador_entrada_y_division_invalidos() {
    let missing_delimiter = "000 0\n101 +9 000 000 000";
    let response = run_source(missing_delimiter, &[]);
    assert!(!response.success);
    assert!(response.diagnostics.iter().any(|d| d.phase == 2));

    let write_zero = "000 0\n100 -9 999 999 999\n101 +8 000 000 000\n102 +9 000 000 000";
    let response = run_source(write_zero, &[12]);
    assert!(!response.success);
    assert!(response.diagnostics.iter().any(|d| d.phase == 3));

    let divide_zero =
        "000 0\n001 8\n002 0\n003 0\n100 -9 999 999 999\n101 -2 001 002 003\n102 +9 000 000 000";
    let response = run_source(divide_zero, &[]);
    assert!(!response.success);
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.phase == 8 && d.message.contains("cero")));

    let nonzero_constant = "000 9\n100 -9 999 999 999\n101 +9 000 000 000";
    let response = run_source(nonzero_constant, &[]);
    assert!(!response.success);
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.phase == 3 && d.message.contains("constante cero")));

    let increment_zero = "000 0\n001 1\n100 -9 999 999 999\n101 +7 000 001 101\n102 +9 000 000 000";
    let response = run_source(increment_zero, &[]);
    assert!(!response.success);
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.phase == 3 && d.message.contains("incrementar")));

    for instruction in [
        "101 +0 001 001 002",
        "101 +8 001 000 002",
        "101 -8 001 001 000",
        "101 +9 001 000 000",
        "101 -0 000 000 001",
        "101 -7 000 000 001",
    ] {
        let source =
            format!("000 0\n001 1\n002 0\n100 -9 999 999 999\n{instruction}\n102 +9 000 000 000");
        let response = run_source(&source, &[7]);
        assert!(
            !response.success,
            "accepted invalid operand layout: {instruction}"
        );
        assert!(response
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.phase == 3));
    }

    let unresolved_jump =
        "000 0\n001 1\n002 1\n100 -9 999 999 999\n101 +4 001 002 120\n102 +9 000 000 000";
    let response = run_source(unresolved_jump, &[]);
    assert!(!response.success);
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.phase == 7 && d.message.contains("destino")));

    for malformed in [
        "000 0\n100 -9 999 999 999\n001 4\n101 +9 000 000 000",
        "000 0\n100 -9 999 999 999\n100 -9 999 999 999\n101 +9 000 000 000",
        "000 0 extra\n100 -9 999 999 999\n101 +9 000 000 000",
        "000 0\n100 -9 999 999 999\n101 +9 000 000 000 extra",
        "000 0\n000 0\n100 -9 999 999 999\n101 +9 000 000 000",
    ] {
        let response = run_source(malformed, &[]);
        assert!(!response.success, "accepted malformed source: {malformed}");
    }
}

#[test]
fn reporta_overflow_aritmetico_sin_escribir_valores_invalidos() {
    let source = format!(
        "000 0\n001 {}\n002 1\n003 0\n100 -9 999 999 999\n101 +1 001 002 003\n102 +9 000 000 000",
        i64::MAX
    );
    let response = run_source(&source, &[]);
    assert!(!response.success);
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.phase == 8 && d.message.contains("Desbordamiento")));
}

#[test]
fn fases_se_detienen_en_el_primer_error_y_no_inventan_codigo() {
    let response = run_source("000 0\n101 +9 000 000 000", &[]);
    assert!(!response.success);
    assert!(response.quadruples.is_empty());
    assert!(response.steps.is_empty());
    assert!(response.phases[0].success);
    assert!(!response.phases[1].success);
    assert!(response.phases[2..].iter().all(|phase| !phase.success));
    assert!(response.phases[2].summary.starts_with("No ejecutada"));

    let empty = run_machine(&MachineRequest {
        source: None,
        data: Vec::new(),
        instructions: Vec::new(),
        comments: Vec::new(),
        inputs: Vec::new(),
        optimize: false,
    });
    assert!(!empty.success);
    assert!(empty.instructions.is_empty());
    assert!(empty.diagnostics.iter().any(|d| d.phase == 2));
}

#[test]
fn ensamblado_detecta_huecos_en_caida_secuencial() {
    let response = run_source(
        "000 0\n001 5\n002 0\n100 -9 999 999 999\n101 +0 001 000 002\n103 +9 000 000 000",
        &[],
    );
    assert!(!response.success);
    assert!(response.phases[3].success);
    assert!(response.phases[4].success);
    assert!(response.phases[5].success);
    assert!(!response.phases[6].success);
    assert!(!response.phases[7].success);
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.phase == 7 && d.message.contains("102")));
}

#[test]
fn fallo_de_ejecucion_se_reporta_en_la_fase_ocho() {
    let response = run_source(
        "000 0\n001 8\n002 0\n003 0\n100 -9 999 999 999\n101 -2 001 002 003\n102 +9 000 000 000",
        &[],
    );
    assert!(!response.success);
    assert!(response.phases[..7].iter().all(|phase| phase.success));
    assert!(!response.phases[7].success);
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.phase == 8 && d.message.contains("cero")));
}

#[test]
fn limita_bucles_sin_fin_y_guarda_el_error_en_fase_ocho() {
    let response = run_source(
        "000 0\n100 -9 999 999 999\n101 +4 000 000 101\n102 +9 000 000 000",
        &[],
    );
    assert!(!response.success);
    assert_eq!(response.steps.len(), 10_000);
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.phase == 8 && d.message.contains("límite de seguridad")));
}

#[test]
fn avisa_sobre_entradas_que_el_programa_no_consumio() {
    let response = run_machine(&MachineRequest {
        source: Some("000 0\n100 -9 999 999 999\n101 +9 000 000 000".into()),
        data: Vec::new(),
        instructions: Vec::new(),
        comments: Vec::new(),
        inputs: vec![42],
        optimize: false,
    });
    assert!(response.success);
    assert!(response.phases[7].success);
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.severity == "warning" && d.message.contains("no se consumieron")));
}

#[test]
fn optimizacion_conserva_resultado_y_reduce_operacion_identidad() {
    let source="000 0\n001 12\n002 0\n003 0\n100 -9 999 999 999\n101 +1 001 000 003\n102 -8 003 000 000\n103 +9 000 000 000";
    let raw = run_source(source, &[]);
    let optimized = run_machine(&MachineRequest {
        source: Some(source.into()),
        data: Vec::new(),
        instructions: Vec::new(),
        comments: Vec::new(),
        inputs: Vec::new(),
        optimize: true,
    });
    assert!(raw.success && optimized.success);
    assert_eq!(raw.outputs, optimized.outputs);
    assert_eq!(optimized.quadruples[0].op, "+0");
    assert_eq!(optimized.optimization_report.original_instruction_count, 3);
    assert_eq!(optimized.optimization_report.optimized_instruction_count, 3);
    assert_eq!(optimized.optimization_report.changes.len(), 1);
    assert_eq!(optimized.optimization_report.changes[0].locality, 101);
    assert_eq!(optimized.object.words[0].word, 1_000_003);
    assert_eq!(raw.object.words[0].word, 1_001_000_003);
    assert_eq!(optimized.steps.last().unwrap().memory[101], 1_000_003);
}

#[test]
fn optimizador_elimina_asignacion_muerta_y_reubica_sucesores() {
    let source = "000 0\n001 9\n002 0\n100 -9 999 999 999\n101 +0 001 000 002\n102 -8 001 000 000\n103 +9 000 000 000";
    let raw = run_source(source, &[]);
    let optimized = run_machine(&MachineRequest {
        source: Some(source.into()),
        data: Vec::new(),
        instructions: Vec::new(),
        comments: Vec::new(),
        inputs: Vec::new(),
        optimize: true,
    });

    assert!(raw.success, "{:?}", raw.diagnostics);
    assert!(optimized.success, "{:?}", optimized.diagnostics);
    assert_eq!(raw.outputs, vec![9]);
    assert_eq!(optimized.outputs, raw.outputs);
    assert_eq!(optimized.optimization_report.removed_localities, vec![101]);
    assert!(optimized
        .optimization_report
        .changes
        .iter()
        .any(|change| change.locality == 101
            && change.reason.contains("asignación muerta")
            && change.after.contains("eliminada")));
    assert_eq!(optimized.quadruples[0].locality, 101);
    assert_eq!(optimized.quadruples[0].source_locality, 102);
    assert_eq!(optimized.steps[0].source_locality, 102);
    assert_eq!(optimized.object.words[0].locality, 101);
    assert_eq!(optimized.object.words[0].source_locality, 102);
}

#[test]
fn optimizador_elimina_codigo_inalcanzable_y_reubica_destinos() {
    let unreachable_after_fin = run_machine(&MachineRequest {
        source: Some(
            "000 0\n001 9\n100 -9 999 999 999\n101 +9 000 000 000\n102 -8 001 000 000\n103 +9 000 000 000"
                .into(),
        ),
        data: Vec::new(),
        instructions: Vec::new(),
        comments: Vec::new(),
        inputs: Vec::new(),
        optimize: true,
    });
    assert!(
        unreachable_after_fin.success,
        "{:?}",
        unreachable_after_fin.diagnostics
    );
    assert_eq!(unreachable_after_fin.steps.len(), 1);
    assert_eq!(
        unreachable_after_fin.optimization_report.removed_localities,
        vec![102, 103]
    );

    let constant_branch = run_machine(&MachineRequest {
        source: Some(
            "000 0\n001 9\n002 5\n100 -9 999 999 999\n101 +4 000 000 104\n102 -8 002 000 000\n103 +9 000 000 000\n104 -8 001 000 000\n105 +9 000 000 000"
                .into(),
        ),
        data: Vec::new(),
        instructions: Vec::new(),
        comments: Vec::new(),
        inputs: Vec::new(),
        optimize: true,
    });
    assert!(constant_branch.success, "{:?}", constant_branch.diagnostics);
    assert_eq!(constant_branch.outputs, vec![9]);
    assert_eq!(constant_branch.quadruples[0].result, 102);
    assert_eq!(constant_branch.quadruples[0].source_locality, 101);
    assert_eq!(
        constant_branch.optimization_report.removed_localities,
        vec![102, 103]
    );
    assert_eq!(
        constant_branch
            .optimization_report
            .changes
            .iter()
            .find(|change| change.locality == 101)
            .unwrap()
            .reason,
        "destino de salto reubicado tras compactar el código"
    );
}

#[test]
fn optimizador_conserva_operaciones_que_pueden_fallar_y_lecturas_de_entrada() {
    let overflow = run_machine(&MachineRequest {
        source: Some(
            format!("000 0\n001 {}\n002 1\n003 0\n100 -9 999 999 999\n101 +1 001 002 003\n102 +9 000 000 000", i64::MAX),
        ),
        data: Vec::new(),
        instructions: Vec::new(),
        comments: Vec::new(),
        inputs: Vec::new(),
        optimize: true,
    });
    assert!(!overflow.success);
    assert_eq!(overflow.quadruples.len(), 2);
    assert!(overflow
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.phase == 8
            && diagnostic.message.contains("Desbordamiento en suma")));

    let input = run_machine(&MachineRequest {
        source: Some(
            "000 0\n001 0\n002 0\n100 -9 999 999 999\n101 +8 000 000 002\n102 -8 001 000 000\n103 +9 000 000 000"
                .into(),
        ),
        data: Vec::new(),
        instructions: Vec::new(),
        comments: Vec::new(),
        inputs: vec![42],
        optimize: true,
    });
    assert!(input.success, "{:?}", input.diagnostics);
    assert_eq!(input.outputs, vec![0]);
    assert_eq!(input.steps[0].quad.op, "+8");
    assert!(!input.optimization_report.removed_localities.contains(&101));
}
