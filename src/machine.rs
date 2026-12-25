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
    let (mut data, mut instructions) = if let Some(source) = &request.source {
        parse_source(source, &mut diagnostics)
    } else if !request.data.is_empty() || !request.instructions.is_empty() {
        (request.data.clone(), request.instructions.clone())
    } else {
        (prescribed_data(), prescribed_instructions())
    };

    data.sort_by_key(|cell|cell.locality);
    instructions.sort_by_key(|instruction|instruction.locality);
    validate(&data, &instructions, &mut diagnostics);
    let quadruples: Vec<Quadruple> = instructions.iter().map(|i| Quadruple {
        locality:i.locality, op:i.op.clone(), first:i.first, second:i.second, result:i.result
    }).collect();
    let mut optimized_quads = quadruples.clone();
    if request.optimize { optimized_quads = optimize(optimized_quads); }

    let mut memory = vec![0i64; 1000];
    for cell in &data {
        if cell.locality < 100 { memory[cell.locality] = cell.value; }
    }
    memory[100] = -9;
    for instruction in &instructions {
        if instruction.locality <= 999 {
            memory[instruction.locality] = 0;
        }
    }

    let has_compile_errors = diagnostics.iter().any(|d| d.severity == "error");
    let (outputs, steps) = if has_compile_errors {
        (Vec::new(),Vec::new())
    } else {
        execute(&memory, &optimized_quads, &request.inputs, &mut diagnostics)
    };
    let success = diagnostics.iter().all(|d| d.severity != "error");
    let phases = build_phases(&diagnostics, &quadruples, optimized_quads.len());
    MachineResponse {
        success,
        optimized: request.optimize,
        inputs: request.inputs.clone(),
        outputs,
        data,
        instructions,
        quadruples: optimized_quads.clone(),
        object:ObjectData {
            memory_size:1000,
            entry: optimized_quads.first().map(|q| q.locality).unwrap_or(101),
            delimiter:-9,
            quadruples: quadruples_for_object(&optimized_quads),
        },
        steps,
        phases,
        diagnostics,
    }
}

pub fn prescribed_data() -> Vec<DataCell> {
    vec![
        DataCell { locality:0,value:0,comment:"Constante cero".into() },
        DataCell { locality:1,value:0,comment:"i".into() },
        DataCell { locality:2,value:3,comment:"n".into() },
        DataCell { locality:3,value:0,comment:"Suma".into() },
        DataCell { locality:4,value:0,comment:"Promedio".into() },
        DataCell { locality:5,value:0,comment:"Temporal".into() },
        DataCell { locality:6,value:6,comment:"Base A".into() },
        DataCell { locality:7,value:4,comment:"A[0]".into() },
        DataCell { locality:8,value:-6,comment:"A[1]".into() },
        DataCell { locality:9,value:8,comment:"A[2]".into() },
    ]
}

pub fn prescribed_instructions() -> Vec<InstructionCell> {
    vec![
        InstructionCell { locality:101,op:"+8".into(),first:0,second:0,result:2,comment:"Leer n".into()},
        InstructionCell { locality:102,op:"+8".into(),first:0,second:0,result:7,comment:"Leer A[0]".into()},
        InstructionCell { locality:103,op:"+8".into(),first:0,second:0,result:8,comment:"Leer A[1]".into()},
        InstructionCell { locality:104,op:"+8".into(),first:0,second:0,result:9,comment:"Leer A[2]".into()},
        InstructionCell { locality:105,op:"-6".into(),first:6,second:1,result:5,comment:"Leer A[i] en temporal".into()},
        InstructionCell { locality:106,op:"+3".into(),first:5,second:0,result:5,comment:"Elevar temporal al cuadrado".into()},
        InstructionCell { locality:107,op:"-3".into(),first:5,second:0,result:5,comment:"Raíz absoluta".into()},
        InstructionCell { locality:108,op:"+1".into(),first:3,second:5,result:3,comment:"Acumular suma".into()},
        InstructionCell { locality:109,op:"+7".into(),first:1,second:2,result:105,comment:"i++ y saltar si i<n".into()},
        InstructionCell { locality:110,op:"-2".into(),first:3,second:2,result:4,comment:"Promedio entero suma/n".into()},
        InstructionCell { locality:111,op:"-8".into(),first:4,second:0,result:0,comment:"Imprimir promedio".into()},
        InstructionCell { locality:112,op:"+9".into(),first:0,second:0,result:0,comment:"Fin".into()},
    ]
}

fn parse_source(source:&str, diagnostics:&mut Vec<MachineDiagnostic>) -> (Vec<DataCell>, Vec<InstructionCell>) {
    let mut data = Vec::new();
    let mut instructions = Vec::new();
    let mut delimiter_seen = false;
    for raw in source.lines() {
        let line=raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") { continue; }
        let code=line.split('#').next().unwrap_or(line).split("//").next().unwrap_or(line).trim();
        let comment = line.split_once('#').map(|(_,c)|c.trim().to_string()).unwrap_or_else(|| line.split_once("//").map(|(_,c)|c.trim().to_string()).unwrap_or_default());
        let parts:Vec<&str>=code.split_whitespace().collect();
        if parts.len()<2 {
            diagnostics.push(MachineDiagnostic{phase:2,severity:"error".into(),message:"Fila sin datos/localidad".into(),locality:None});
            continue;
        }
        let locality=match parts[0].parse::<usize>() {
            Ok(v)=>v,
            Err(_)=>{diagnostics.push(MachineDiagnostic{phase:1,severity:"error".into(),message:format!("Localidad inválida '{}'",parts[0]),locality:None});continue}
        };
        if locality < 100 {
            if delimiter_seen {
                diagnostics.push(MachineDiagnostic{phase:2,severity:"error".into(),message:"Los datos deben aparecer antes del delimitador".into(),locality:Some(locality)});
            }
            if parts.len()!=2 {
                diagnostics.push(MachineDiagnostic{phase:2,severity:"error".into(),message:"Una fila de datos requiere localidad y valor".into(),locality:Some(locality)});
                continue;
            }
            if let Ok(value)=parts[1].parse::<i64>() {
                data.push(DataCell { locality,value,comment });
            } else {
                diagnostics.push(MachineDiagnostic { phase:1,severity:"error".into(),message:"Dato inválido en localidad 000-099".into(),locality:Some(locality)});
            }
        } else if locality == 100 {
            if delimiter_seen {
                diagnostics.push(MachineDiagnostic{phase:2,severity:"error".into(),message:"El delimitador aparece más de una vez".into(),locality:Some(100)});
            }
            if !instructions.is_empty() {
                diagnostics.push(MachineDiagnostic{phase:2,severity:"error".into(),message:"El delimitador debe aparecer antes de las instrucciones".into(),locality:Some(100)});
            }
            delimiter_seen=true;
            if parts.len()!=5 || parts[1..] != ["-9","999","999","999"] {
                diagnostics.push(MachineDiagnostic { phase:2,severity:"error".into(),message:"El delimitador debe ser 100 -9 999 999 999".into(),locality:Some(100)});
            }
        } else if locality <= 999 {
            if !delimiter_seen {
                diagnostics.push(MachineDiagnostic{phase:2,severity:"error".into(),message:"Las instrucciones deben aparecer después del delimitador".into(),locality:Some(locality)});
            }
            if parts.len() == 5 {
                let op=parts[1].to_string();
                let first=parse_operand(parts[2],locality,diagnostics);
                let second=parse_operand(parts[3],locality,diagnostics);
                let result=parse_operand(parts[4],locality,diagnostics);
                instructions.push(InstructionCell {locality,op,first,second,result,comment});
            } else {
                diagnostics.push(MachineDiagnostic { phase:2,severity:"error".into(),message:"Una instrucción requiere op + tres operandos".into(),locality:Some(locality)});
            }
        } else {
            diagnostics.push(MachineDiagnostic { phase:2,severity:"error".into(),message:"La instrucción excede la localidad 999".into(),locality:Some(locality)});
        }
    }
    if !delimiter_seen {
        diagnostics.push(MachineDiagnostic{phase:2,severity:"error".into(),message:"Falta el delimitador 100 -9 999 999 999".into(),locality:Some(100)});
    }
    (data,instructions)
}

fn parse_operand(token:&str, locality:usize, diagnostics:&mut Vec<MachineDiagnostic>) -> usize {
    match token.parse::<usize>() {
        Ok(v)=>v,
        Err(_)=>{diagnostics.push(MachineDiagnostic {phase:3,severity:"error".into(),message:format!("Operando inválido '{}'",token),locality:Some(locality)});0}
    }
}

fn validate(data:&[DataCell], instructions:&[InstructionCell], diagnostics:&mut Vec<MachineDiagnostic>) {
    let mut seen=HashMap::new();
    for cell in data {
        if cell.locality >= 100 { diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:"Los datos deben ocupar 000-099".into(),locality:Some(cell.locality)}); }
        if cell.locality == 0 && cell.value != 0 {
            diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:"La localidad 000 es constante cero".into(),locality:Some(0)});
        }
        if seen.insert(cell.locality,1).is_some() { diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:"Localidad de dato duplicada".into(),locality:Some(cell.locality)}); }
    }
    let mut instruction_localities=HashMap::new();
    for instruction in instructions {
        if instruction_localities.insert(instruction.locality,()).is_some() {
            diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:"Localidad de instrucción duplicada".into(),locality:Some(instruction.locality)});
        }
        if instruction.locality <=100 || instruction.locality>999 {
            diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:"Las instrucciones deben comenzar en 101".into(),locality:Some(instruction.locality)});
        }
        if !["+0","+1","+2","+3","+4","+5","+6","+7","+8","+9","-1","-2","-3","-4","-5","-6","-8"].contains(&instruction.op.as_str()) {
            diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:format!("Operación '{}' no reconocida",instruction.op),locality:Some(instruction.locality)});
        }
        let control_flow = matches!(instruction.op.as_str(), "+4"|"-4"|"+5"|"-5"|"+7");
        if instruction.first >= 100 || instruction.second >= 100 {
            diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:"Los operandos deben usar localidades 000-099".into(),locality:Some(instruction.locality)});
        }
        if control_flow {
            if !(101..=999).contains(&instruction.result) {
                diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:"El destino de salto debe estar entre 101 y 999".into(),locality:Some(instruction.locality)});
            }
        } else if instruction.op != "+9" && instruction.result >= 100 {
            diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:"El destino de datos debe estar entre 000 y 099".into(),locality:Some(instruction.locality)});
        }
        let writes_result=matches!(instruction.op.as_str(),"+0"|"+1"|"+2"|"+3"|"-1"|"-2"|"-3"|"-6"|"+8");
        if writes_result && instruction.result == 0 {
            diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:"La localidad 000 es constante y no admite escritura".into(),locality:Some(instruction.locality)});
        }
        if instruction.op == "+7" && instruction.first == 0 {
            diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:"La localidad 000 es constante y no se puede incrementar".into(),locality:Some(instruction.locality)});
        }
    }
    if instructions.iter().all(|i| i.locality != 101) {
        diagnostics.push(MachineDiagnostic{phase:3,severity:"error".into(),message:"El programa debe iniciar en la localidad 101".into(),locality:Some(101)});
    }
    let code_addresses:HashMap<usize,()> = instructions.iter().map(|i|(i.locality,())).collect();
    for instruction in instructions.iter().filter(|i|matches!(i.op.as_str(),"+4"|"-4"|"+5"|"-5"|"+7")) {
        if !code_addresses.contains_key(&instruction.result) {
            diagnostics.push(MachineDiagnostic{phase:7,severity:"error".into(),message:"El destino de salto no contiene una instrucción".into(),locality:Some(instruction.locality)});
        }
    }
}

fn optimize(mut quads:Vec<Quadruple>) -> Vec<Quadruple> {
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

fn quadruples_for_object(quads:&[Quadruple]) -> Vec<Quadruple> { quads.to_vec() }

fn execute(memory:&[i64], quads:&[Quadruple], inputs:&[i64], diagnostics:&mut Vec<MachineDiagnostic>) -> (Vec<i64>,Vec<RamStep>) {
    let mut ram=memory.to_vec();
    let mut outputs=Vec::new();
    let mut steps=Vec::new();
    let mut pc=0usize;
    let mut input_index=0usize;
    let mut guard=0usize;
    let mut finished=false;
    let mut quad_by_locality:HashMap<usize,&Quadruple>=HashMap::new();
    for q in quads { quad_by_locality.insert(q.locality,q); }
    let mut locality=quads.first().map(|q|q.locality).unwrap_or(101);

    while let Some(quad)=quad_by_locality.get(&locality).copied() {
        if guard>=10000 { diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:"Ejecución detenida por límite de seguridad".into(),locality:Some(locality)}); break; }
        guard+=1;
        let message;
        match quad.op.as_str() {
            "+0" => {
                let value=ram.get(quad.first).copied().unwrap_or(0);
                ram[quad.result]=value;
                message=format!("MOVE {} → {}",quad.first,quad.result);
                locality+=1;
            }
            "+1" => {
                let a=ram.get(quad.first).copied().unwrap_or(0);
                let b=ram.get(quad.second).copied().unwrap_or(0);
                let Some(value)=a.checked_add(b) else {
                    diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:"Desbordamiento en suma".into(),locality:Some(locality)});
                    break;
                };
                ram[quad.result]=value;
                message=format!("SUMA {} + {} = {}",a,b,value);
                locality+=1;
            }
            "+2" => {
                let a=ram.get(quad.first).copied().unwrap_or(0);
                let b=ram.get(quad.second).copied().unwrap_or(0);
                let Some(value)=a.checked_mul(b) else {
                    diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:"Desbordamiento en multiplicación".into(),locality:Some(locality)});
                    break;
                };
                ram[quad.result]=value;
                message=format!("MULTIPLICACIÓN {} * {} = {}",a,b,value);
                locality+=1;
            }
            "+3" => {
                let value=ram.get(quad.first).copied().unwrap_or(0);
                let Some(squared)=value.checked_mul(value) else {
                    diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:"Desbordamiento en cuadrado".into(),locality:Some(locality)});
                    break;
                };
                ram[quad.result]=squared;
                message=format!("CUADRADO {} = {}",value,squared);
                locality+=1;
            }
            "-1" => {
                let a=ram.get(quad.first).copied().unwrap_or(0);
                let b=ram.get(quad.second).copied().unwrap_or(0);
                let Some(value)=a.checked_sub(b) else {
                    diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:"Desbordamiento en resta".into(),locality:Some(locality)});
                    break;
                };
                ram[quad.result]=value;
                message=format!("RESTA {} - {} = {}",a,b,value);
                locality+=1;
            }
            "-3" => {
                let value=ram.get(quad.first).copied().unwrap_or(0);
                if value < 0 {
                    diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:"Raíz cuadrada de número negativo".into(),locality:Some(locality)});
                    break;
                }
                let root=integer_sqrt(value as u64) as i64;
                ram[quad.result]=root;
                message=format!("RAÍZ entera de {} = {}",value,root);
                locality+=1;
            }
            "+4"|"-4"|"+5"|"-5" => {
                let a=ram.get(quad.first).copied().unwrap_or(0);
                let b=ram.get(quad.second).copied().unwrap_or(0);
                let jump=match quad.op.as_str() {
                    "+4"=>a==b,
                    "-4"=>a!=b,
                    "+5"=>a>b,
                    "-5"=>a<b,
                    _=>false,
                };
                message=format!("SALTO {} si {} {} {}",quad.result,a,quad.op,b);
                locality=if jump{quad.result}else{locality+1};
            }
            "+6" => {
                let iii=ram.get(quad.second).copied().unwrap_or(0);
                let address=quad.first as i64+1+iii;
                let value=ram.get(quad.result).copied().unwrap_or(0);
                if address<1 || address>=100 {
                    diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:format!("Acceso vectorial fuera de 001-099: {}",address),locality:Some(locality)});
                    break;
                }
                ram[address as usize]=value;
                message=format!("A[i] GUARDAR i={} dirección={} valor={}",iii,address,value);
                locality+=1;
            }
            "-6" => {
                let iii=ram.get(quad.second).copied().unwrap_or(0);
                let address=quad.first as i64+1+iii;
                if address<1 || address>=100 {
                    diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:format!("Acceso vectorial fuera de 001-099: {}",address),locality:Some(locality)});
                    break;
                }
                let value=ram[address as usize];
                if quad.result<ram.len(){ram[quad.result]=value;}
                message=format!("A[i] LEER i={} dirección={} valor={}",iii,address,value);
                locality+=1;
            }
            "+7" => {
                let i=ram.get(quad.first).copied().unwrap_or(0);
                let n=ram.get(quad.second).copied().unwrap_or(0);
                let Some(value)=i.checked_add(1) else {
                    diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:"Desbordamiento al incrementar".into(),locality:Some(locality)});
                    break;
                };
                ram[quad.first]=value;
                if value<n { locality=quad.result; } else { locality+=1; }
                message=format!("INCREMENTAR/COMPARAR i={} n={}",value,n);
            }
            "+8" => {
                let Some(value)=inputs.get(input_index).copied() else {
                    diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:"No hay suficientes valores de entrada".into(),locality:Some(locality)});
                    break;
                };
                input_index+=1;
                if quad.result<ram.len(){ram[quad.result]=value;}
                message=format!("LECTURA {} en localidad {:03}",value,quad.result);
                locality+=1;
            }
            "+9" => {
                finished=true;
                steps.push(RamStep {pc:pc+1,locality,quad:quad.clone(),memory:ram.clone(),output:outputs.clone(),message:"FIN".into()});
                break;
            }
            "-2" => {
                let numerator=ram.get(quad.first).copied().unwrap_or(0);
                let denominator=ram.get(quad.second).copied().unwrap_or(0);
                if denominator==0 {
                    diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:"División entre cero".into(),locality:Some(locality)});
                    break;
                }
                let Some(value)=numerator.checked_div(denominator) else {
                    diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:"Desbordamiento en división entera".into(),locality:Some(locality)});
                    break;
                };
                ram[quad.result]=value;
                message=format!("DIVISIÓN ENTERA {} / {} = {}",numerator,denominator,value);
                locality+=1;
            }
            "-8" => {
                let value=ram.get(quad.first).copied().unwrap_or(0);
                outputs.push(value);
                message=format!("ESCRITURA {} desde localidad {:03}",value,quad.first);
                locality+=1;
            }
            _ => {
                diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:format!("Operación '{}' no ejecutable",quad.op),locality:Some(locality)});
                break;
            }
        }
        pc+=1;
        steps.push(RamStep { pc, locality, quad:quad.clone(), memory:ram.clone(), output:outputs.clone(), message });
    }
    if !finished && guard < 10000 && !diagnostics.iter().any(|d| d.phase == 8 && d.severity == "error") {
        let next = locality;
        diagnostics.push(MachineDiagnostic{phase:8,severity:"error".into(),message:format!("Ejecución terminó sin instrucción FIN en localidad {}",next),locality:Some(next)});
    }
    (outputs,steps)
}

fn build_phases(diagnostics:&[MachineDiagnostic], quads:&[Quadruple], optimized_len:usize) -> Vec<MachinePhase> {
    let has=&|p:usize| !diagnostics.iter().any(|d|d.phase==p&&d.severity=="error");
    let ready=has(1)&&has(2)&&has(3);
    let specs=[
        (1,"Análisis léxico","Localidades y tokens de operación reconocidos".to_string(),has(1)),
        (2,"Análisis sintáctico","Formato de filas y delimitador verificados".to_string(),has(2)),
        (3,"Análisis semántico","Operaciones, operandos y destinos verificados".to_string(),has(3)),
        (4,"Generación intermedia",format!("{} cuádruplas producidas",quads.len()),ready&&!quads.is_empty()),
        (5,"Optimización",format!("{} cuádruplas en el código optimizado",optimized_len),ready),
        (6,"Generación de código","Objeto para memoria de 1000 enteros generado".to_string(),ready&&!quads.is_empty()),
        (7,"Ensamblado","Direcciones y destinos de salto resueltos".to_string(),ready&&!quads.is_empty()),
        (8,"Ejecutar en RAM","VM int[1000] ejecutada paso a paso".to_string(),ready&&has(8)),
    ];
    specs.into_iter().map(|(number,name,summary,success)| MachinePhase {
        number,
        name:name.into(),
        success,
        summary,
        diagnostics:diagnostics.iter().filter(|d|d.phase==number).cloned().collect(),
    }).collect()
}

fn integer_sqrt(value:u64)->u64 {
    if value<2 { return value; }
    let mut current=value;
    let mut next=(current+value/current)/2;
    while next<current {
        current=next;
        next=(current+value/current)/2;
    }
    current
}
