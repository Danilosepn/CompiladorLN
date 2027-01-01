const dataRows=document.getElementById('dataRows');
const instructionRows=document.getElementById('instructionRows');
let data=Array.from({length:100},(_,locality)=>({locality,value:0,comment:''}));
data[0]={locality:0,value:0,comment:'Constante cero'};
data[1]={locality:1,value:0,comment:'i'};
data[2]={locality:2,value:0,comment:'n'};
data[3]={locality:3,value:0,comment:'Suma'};
data[4]={locality:4,value:0,comment:'Promedio'};
data[5]={locality:5,value:0,comment:'Temporal'};
data[6]={locality:6,value:0,comment:'Base A'};
let instructions=[
 {locality:101,op:'+0',first:0,second:0,result:1,comment:'Inicializar i'},
 {locality:102,op:'+0',first:0,second:0,result:2,comment:'Inicializar n'},
 {locality:103,op:'+0',first:0,second:0,result:3,comment:'Inicializar suma'},
 {locality:104,op:'+0',first:0,second:0,result:4,comment:'Inicializar promedio'},
 {locality:105,op:'+0',first:0,second:0,result:5,comment:'Inicializar temporal'},
 {locality:106,op:'+0',first:0,second:0,result:6,comment:'Inicializar base A'},
 {locality:107,op:'+8',first:0,second:0,result:2,comment:'Leer n'},
 {locality:108,op:'+8',first:0,second:0,result:5,comment:'Leer elemento'},
 {locality:109,op:'+5',first:5,second:0,result:111,comment:'Si elemento >= 0, guardar'},
 {locality:110,op:'-1',first:0,second:5,result:5,comment:'Negar elemento negativo'},
 {locality:111,op:'+6',first:6,second:1,result:5,comment:'Guardar en A[i]'},
 {locality:112,op:'+7',first:1,second:2,result:108,comment:'Leer los siguientes elementos'},
 {locality:113,op:'+0',first:0,second:0,result:1,comment:'Reiniciar i'},
 {locality:114,op:'-6',first:6,second:1,result:5,comment:'Leer A[i]'},
 {locality:115,op:'+1',first:3,second:5,result:3,comment:'Acumular valor absoluto'},
 {locality:116,op:'+7',first:1,second:2,result:114,comment:'Recorrer el vector'},
 {locality:117,op:'-2',first:3,second:2,result:4,comment:'División entera suma/n'},
 {locality:118,op:'-8',first:4,second:0,result:0,comment:'Imprimir promedio'},
 {locality:119,op:'+9',first:0,second:0,result:0,comment:'Fin'}
];
let steps=[];let stepIndex=0;

function renderData(){
 dataRows.innerHTML=data.map(cell=>`<tr><td>${String(cell.locality).padStart(3,'0')}</td><td><input data-kind="data" data-index="${cell.locality}" value="${cell.value}"></td><td><input data-kind="data-comment" data-index="${cell.locality}" value="${escapeHtml(cell.comment)}"></td></tr>`).join('');
 dataRows.querySelectorAll('input').forEach(input=>input.addEventListener('input',()=>{
  const index=Number(input.dataset.index);
  if(input.dataset.kind==='data'){data[index].value=input.value}else{data[index].comment=input.value}
  markSourceDirty();
 }));
}
function renderInstructions(){
 const rendered=instructions.map((cell,index)=>`<tr data-locality="${cell.locality}"><td><input data-field="locality" data-index="${index}" value="${String(cell.locality).padStart(3,'0')}"></td><td><input data-field="op" data-index="${index}" value="${escapeHtml(cell.op)}"></td><td><input data-field="first" data-index="${index}" value="${cell.first}"></td><td><input data-field="second" data-index="${index}" value="${cell.second}"></td><td><input data-field="result" data-index="${index}" value="${cell.result}"></td><td><input data-field="comment" data-index="${index}" value="${escapeHtml(cell.comment)}"></td><td class="row-actions"><button class="secondary" data-delete="${index}" aria-label="Borrar instrucción ${cell.locality}">Borrar</button></td></tr>`).join('');
 const next=nextInstructionLocality();
 instructionRows.innerHTML=rendered+`<tr class="ghost-row"><td>${next<1000?String(next).padStart(3,'0'):'—'}</td><td colspan="5">Fila fantasma: añadir una instrucción</td><td><button class="secondary" id="insertGhost" ${next>=1000?'disabled':''}>Insertar</button></td></tr>`;
 instructionRows.querySelectorAll('input').forEach(input=>input.addEventListener('input',()=>{
  const index=Number(input.dataset.index),field=input.dataset.field;
  instructions[index][field]=input.value;
  markSourceDirty();
 }));
 instructionRows.querySelectorAll('[data-delete]').forEach(button=>button.addEventListener('click',()=>{
  instructions.splice(Number(button.dataset.delete),1);renderInstructions();markSourceDirty();
 }));
 document.getElementById('insertGhost').addEventListener('click',insertInstruction);
}
function nextInstructionLocality(){
 const occupied=new Set(instructions.map(i=>Number(i.locality)));
 for(let locality=101;locality<=999;locality++)if(!occupied.has(locality))return locality;
 return 1000;
}
function insertInstruction(){
 const locality=nextInstructionLocality();
 if(locality>999)return;
 instructions.push({locality,op:'+0',first:0,second:0,result:1,comment:''});
 instructions.sort((a,b)=>a.locality-b.locality);renderInstructions();markSourceDirty();
}
renderData();renderInstructions();

document.getElementById('compileBtn').addEventListener('click',runMachine);
document.getElementById('firstStep').onclick=()=>{stepIndex=0;renderStep()};
document.getElementById('prevStep').onclick=()=>{stepIndex=Math.max(0,stepIndex-1);renderStep()};
document.getElementById('nextStep').onclick=()=>{stepIndex=Math.min(steps.length-1,stepIndex+1);renderStep()};
document.getElementById('addInstruction').onclick=insertInstruction;
document.getElementById('jumpData').onclick=()=>jumpTo('data',Number(document.getElementById('dataJump').value));
document.getElementById('jumpInstruction').onclick=()=>jumpTo('instruction',Number(document.getElementById('instructionJump').value));

function jumpTo(kind,locality){
 const table=kind==='data'?dataRows:instructionRows;
 const row=table.querySelector(`[data-locality="${locality}"]`)||table.querySelector(`tr:nth-child(${locality+1})`);
 if(row){row.scrollIntoView({block:'center'});row.classList.add('ram-highlight');setTimeout(()=>row.classList.remove('ram-highlight'),1200)}
}

async function runMachine(){
 const button=document.getElementById('compileBtn');button.disabled=true;
 const isIntegerField=value=>/^[+-]?\d+$/.test(String(value).trim())&&Number.isSafeInteger(Number(value));
 if(data.some(cell=>!isIntegerField(cell.locality)||!isIntegerField(cell.value))||
    instructions.some(cell=>!isIntegerField(cell.locality)||!isIntegerField(cell.first)||!isIntegerField(cell.second)||!isIntegerField(cell.result))){
  toast('Completa las localidades, valores y operandos con enteros válidos');
  button.disabled=false;
  return;
 }
 const inputText=document.getElementById('inputs').value.trim();
 const inputs=inputText?inputText.split(',').map(v=>v.trim()):[];
 if(inputs.some(v=>!isIntegerField(v))){
  toast('Las entradas deben ser enteros válidos separados por comas');
  button.disabled=false;
  return;
 }
 try{
  const numericData=data.map(cell=>({...cell,locality:Number(cell.locality),value:Number(cell.value)}));
  const numericInstructions=instructions.map(cell=>({...cell,locality:Number(cell.locality),first:Number(cell.first),second:Number(cell.second),result:Number(cell.result)}));
  const response=await fetch('/api/machine',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({data:numericData,instructions:numericInstructions,inputs:inputs.map(Number),optimize:document.getElementById('optimize').checked})});
  const result=await response.json();
  data=result.data||data;instructions=result.instructions||instructions;
  document.getElementById('sourcePreview').textContent=result.source||'';
  document.getElementById('sourceStatus').textContent='Fuente traducida por Rust desde las filas de datos e instrucciones.';
  steps=result.steps||[];stepIndex=0;
  renderData();renderInstructions();renderPhases(result.phases||[],result);renderQuadruples(result.quadruples||[]);renderStep();
  const firstError=(result.diagnostics||[]).find(d=>d.severity==='error');
  const errorLocation=firstError&&firstError.locality!=null?` · loc. ${String(firstError.locality).padStart(3,'0')}`:'';
  toast(result.success?'Ejecución válida':firstError?`Error en fase ${firstError.phase}${errorLocation}: ${firstError.message}`:'Errores encontrados');
 }catch(error){toast(`Error en la solicitud: ${error.message}`)}finally{button.disabled=false}
}
function renderPhases(phases,result){
 const tabs=document.getElementById('phaseTabs');
 const detail=document.getElementById('phaseDetail');
 if(!phases.length){tabs.innerHTML='';detail.textContent='No hay datos de fases.';return}
 tabs.innerHTML=phases.map((p,i)=>`<button role="tab" id="phase-tab-${p.number}" aria-controls="phaseDetail" aria-selected="${i===0}" class="${p.success?'ok':'fail'}">${p.number}. ${escapeHtml(p.name)}</button>`).join('');
 const select=(index)=>{
  const p=phases[index];
  tabs.querySelectorAll('button').forEach((button,i)=>button.setAttribute('aria-selected',String(i===index)));
  const diags=(p.diagnostics||[]).map(d=>`<div class="diagnostic">[${escapeHtml(d.severity)}] ${d.locality==null?'':`loc. ${d.locality}: `}${escapeHtml(d.message)}</div>`).join('');
  const details=(p.details||[]).length?`<pre class="phase-details">${escapeHtml(p.details.join('\n'))}</pre>`:'';
  detail.innerHTML=`<strong>Fase ${p.number}: ${escapeHtml(p.name)}</strong><p>${escapeHtml(p.summary)}</p><p>Estado: ${p.success?'Correcta':'Con errores'}</p>${diags||'<p>Sin diagnósticos.</p>'}${details}${renderPhaseArtifact(p.number,result)}`;
 };
 tabs.querySelectorAll('button').forEach((button,index)=>button.addEventListener('click',()=>select(index)));
 select(0);
}
function renderPhaseArtifact(phase,result){
 if(phase===1){
  const lines=(result.preprocessed_lines||[]).map(line=>`${String(line.line).padStart(3,'0')}: ${line.code}${line.comment?` ; ${line.comment}`:''}`);
  const tokens=(result.tokens||[]).map(token=>`${token.kind} ${JSON.stringify(token.lexeme)} @ ${token.line}:${token.column}`);
  const trace=result.dfa_trace||{steps:[],total_steps:0,truncated:false};
  const transitions=(trace.steps||[]).map(step=>`${step.line}:${step.column} ${JSON.stringify(step.character)} ${step.from_state} → ${step.to_state}${step.emitted_token?` · ${step.emitted_token}`:''}`);
  if(trace.truncated)transitions.push(`… traza truncada; pasos totales: ${trace.total_steps}`);
  return `<details class="phase-artifact"><summary>Preprocesador, tokens y AFD (${trace.total_steps} transiciones)</summary><pre>${escapeHtml(['Líneas:',...lines,'','Tokens:',...tokens,'','Transiciones DFA:',...transitions].join('\n'))}</pre></details>`;
 }
 if(phase===2){
  return `<details class="phase-artifact"><summary>Árbol sintáctico generado</summary><pre>${escapeHtml(JSON.stringify(result.parse_tree||{},null,2))}</pre></details>`;
 }
 if(phase===3){
  return `<details class="phase-artifact"><summary>Informe de validación semántica</summary><pre>${escapeHtml(JSON.stringify(result.semantic_report||{},null,2))}</pre></details>`;
 }
 if(phase===4){
  return `<details class="phase-artifact"><summary>Representación intermedia</summary><pre>${escapeHtml(formatQuadruples(result.unoptimized_quadruples||[]))}</pre></details>`;
 }
 if(phase===5){
  const report=JSON.stringify(result.optimization_report||{},null,2);
  return `<details class="phase-artifact"><summary>Bloques, barreras y transformaciones</summary><pre>${escapeHtml(`${report}\n\nIR optimizado:\n${formatQuadruples(result.quadruples||[])}`)}</pre></details>`;
 }
 if(phase===6){
  const object=result.object||{};
  const words=(object.words||[]).map(word=>`${String(word.locality).padStart(3,'0')}: ${word.word}`);
  return `<details class="phase-artifact"><summary>Palabras de objeto (${words.length})</summary><pre>${escapeHtml(words.join('\n')||'Objeto no generado.')}</pre></details>`;
 }
 if(phase===7){
  return `<details class="phase-artifact"><summary>Verificaciones de ensamblado</summary><pre>${escapeHtml((result.phases?.[6]?.details||[]).join('\n'))}</pre></details>`;
 }
 if(phase===8){
  return `<details class="phase-artifact"><summary>Traza de ejecución</summary><pre>${escapeHtml((result.phases?.[7]?.details||[]).join('\n'))}</pre></details>`;
 }
 return '';
}
function formatQuadruples(quads){
 return quads.map(q=>`${String(q.locality).padStart(3,'0')} ${q.op} ${String(q.first).padStart(3,'0')} ${String(q.second).padStart(3,'0')} ${String(q.result).padStart(3,'0')}`).join('\n')||'Sin cuádruplas.';
}
function renderQuadruples(quads){
 document.getElementById('quadruples').textContent=formatQuadruples(quads);
}
function renderStep(){
 if(!steps.length){document.getElementById('execution').innerHTML='Sin ejecución.';return}
 stepIndex=Math.max(0,Math.min(stepIndex,steps.length-1));
 const step=steps[stepIndex];
 instructionRows.querySelectorAll('tr').forEach(row=>row.classList.remove('ram-highlight'));
 const currentRow=instructionRows.querySelector(`[data-locality="${step.locality}"]`);
 if(currentRow)currentRow.classList.add('ram-highlight');
 const ramRows=step.memory.slice(0,101).map((value,locality)=>`<tr><td>${String(locality).padStart(3,'0')}</td><td>${value}</td></tr>`).join('');
 const codeRows=step.memory.slice(101).map((value,index)=>({locality:index+101,value})).filter(row=>row.value!==0).map(row=>`<tr><td>${String(row.locality).padStart(3,'0')}</td><td>${row.value}</td></tr>`).join('');
 document.getElementById('execution').innerHTML=`<h3>Paso ${stepIndex+1} de ${steps.length}: ${escapeHtml(step.message)}</h3><strong>RAM de datos y delimitador · 000–100</strong><table><thead><tr><th>Localidad</th><th>Valor</th></tr></thead><tbody>${ramRows}</tbody></table><strong>RAM de instrucciones · objeto codificado</strong><table><thead><tr><th>Localidad</th><th>Palabra</th></tr></thead><tbody>${codeRows}</tbody></table><div class="output"><strong>Salida:</strong> ${step.output.length?step.output.join(', '):'—'}</div>`;
}
function markSourceDirty(){
 document.getElementById('sourceStatus').textContent='Las tablas cambiaron; vuelve a compilar para actualizar la fuente.';
}
function escapeHtml(value){return String(value).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#039;'})[c])}
function toast(message){const el=document.getElementById('toast');el.textContent=message;el.classList.add('show');setTimeout(()=>el.classList.remove('show'),2200)}
