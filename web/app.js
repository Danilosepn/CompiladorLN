const dataRows=document.getElementById('dataRows');
const instructionRows=document.getElementById('instructionRows');
let data=[
 {locality:0,value:0,comment:'Constante cero'},
 {locality:1,value:0,comment:'i'},
 {locality:2,value:0,comment:'n'},
 {locality:3,value:0,comment:'Suma'},
 {locality:4,value:0,comment:'Promedio'},
 {locality:5,value:0,comment:'Temporal'},
 {locality:6,value:0,comment:'Base A'}
];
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
let steps=[];let stepIndex=0;let playbackTimer=null;let optimizedAway=[];let optimizationChanges=[];let objectWords=[];let consoleEvents=[];

function renderData(){
 const rows=data.map((cell,index)=>`<tr data-locality="${cell.locality}"><td><button class="locality-link" data-jump-kind="data" data-jump-to="${cell.locality}">${String(cell.locality).padStart(3,'0')}</button></td><td><input data-kind="data" data-index="${index}" value="${escapeHtml(cell.value)}" ${cell.locality===0?'disabled aria-label="Constante cero"':''}></td><td><input data-kind="data-comment" data-index="${index}" value="${escapeHtml(cell.comment)}"></td><td class="row-actions"><button class="secondary" data-delete-data="${index}" aria-label="Borrar dato ${cell.locality}" ${cell.locality===0?'disabled':''}>Borrar</button></td></tr>`).join('');
 const next=nextDataLocality();
 dataRows.innerHTML=rows+`<tr class="ghost-row" id="dataGhost"><td>${next<100?String(next).padStart(3,'0'):'—'}</td><td colspan="2">Fila fantasma: insertar un dato en la primera localidad libre</td><td><button class="secondary" id="insertDataGhost" ${next>=100?'disabled':''}>Insertar</button></td></tr>`;
 dataRows.querySelectorAll('input').forEach(input=>input.addEventListener('input',()=>{
  const index=Number(input.dataset.index);
  if(input.dataset.kind==='data'){data[index].value=input.value}else{data[index].comment=input.value}
  markSourceDirty();
 }));
 dataRows.querySelectorAll('.locality-link').forEach(button=>button.addEventListener('click',()=>{
  jumpTo('data',Number(button.dataset.jumpTo));
 }));
 dataRows.querySelectorAll('[data-delete-data]').forEach(button=>button.addEventListener('click',()=>{
  const index=Number(button.dataset.deleteData);
  if(data[index]?.locality===0)return;
  data.splice(index,1);renderData();markSourceDirty();
 }));
 document.getElementById('insertDataGhost').addEventListener('click',()=>insertData(next));
}
function renderInstructions(){
 const rendered=instructions.map((cell,index)=>{
  const sign=cell.op.startsWith('-')?'-':'+';
  const opcode=cell.op.slice(1);
  const branch=['+4','-4','+5','-5','+7'].includes(cell.op);
  const removed=optimizedAway.includes(Number(cell.locality));
  const reason=removed?optimizationReason(Number(cell.locality)):'';
  return `<tr data-locality="${cell.locality}" class="${removed?'optimized-away':''}" title="${escapeHtml(reason)}"><td><div class="locality-cell"><button class="locality-link" data-jump-kind="instruction" data-jump-to="${cell.locality}">${String(cell.locality).padStart(3,'0')}</button><input type="number" min="101" max="999" data-field="locality" data-index="${index}" value="${escapeHtml(cell.locality)}" aria-label="Localidad"></div></td><td><input data-field="sign" data-index="${index}" value="${escapeHtml(sign)}" maxlength="1" aria-label="Signo"></td><td><input data-field="opcode" data-index="${index}" value="${escapeHtml(opcode)}" maxlength="1" aria-label="Operación"></td><td><input data-field="first" data-index="${index}" value="${escapeHtml(cell.first)}"></td><td><input data-field="second" data-index="${index}" value="${escapeHtml(cell.second)}"></td><td><input data-field="result" data-index="${index}" value="${escapeHtml(cell.result)}"></td><td><input data-field="comment" data-index="${index}" value="${escapeHtml(cell.comment)}"></td><td class="row-actions"><button class="secondary" data-delete="${index}" aria-label="Borrar instrucción ${cell.locality}">Borrar</button><button class="jump-target" data-target-index="${index}" aria-label="Ir al destino de salto" ${branch?'':'hidden'}>↗</button></td></tr>`;
 }).join('');
 const next=nextInstructionLocality();
 instructionRows.innerHTML=rendered+`<tr class="ghost-row"><td>${next<1000?String(next).padStart(3,'0'):'—'}</td><td colspan="6">Fila fantasma: añadir una instrucción</td><td><button class="secondary" id="insertGhost" ${next>=1000?'disabled':''}>Insertar</button></td></tr>`;
 instructionRows.querySelectorAll('input').forEach(input=>input.addEventListener('input',()=>{
  const index=Number(input.dataset.index),field=input.dataset.field,cell=instructions[index];
  if(field==='sign')cell.op=`${input.value}${cell.op.slice(1)}`;
  else if(field==='opcode')cell.op=`${cell.op.startsWith('-')?'-':'+'}${input.value}`;
  else cell[field]=input.value;
  const row=input.closest('tr');
  row.dataset.locality=String(cell.locality);
  const localityLink=row.querySelector('.locality-link');
  localityLink.dataset.jumpTo=String(cell.locality);
  localityLink.textContent=String(cell.locality).padStart(3,'0');
  const target=row.querySelector('.jump-target');
  if(target){
   target.hidden=!['+4','-4','+5','-5','+7'].includes(cell.op);
   target.dataset.targetIndex=String(index);
  }
  markSourceDirty();
 }));
 instructionRows.querySelectorAll('[data-field="locality"]').forEach(input=>input.addEventListener('change',()=>{
  instructions.sort((a,b)=>Number(a.locality)-Number(b.locality));renderInstructions();
 }));
 instructionRows.querySelectorAll('[data-delete]').forEach(button=>button.addEventListener('click',()=>{
  instructions.splice(Number(button.dataset.delete),1);renderInstructions();markSourceDirty();
 }));
 instructionRows.querySelectorAll('.jump-target').forEach(button=>button.addEventListener('click',()=>{
  const cell=instructions[Number(button.dataset.targetIndex)];
  if(cell)jumpTo('instruction',Number(cell.result));
 }));
 instructionRows.querySelectorAll('.locality-link').forEach(button=>button.addEventListener('click',()=>{
  jumpTo('instruction',Number(button.dataset.jumpTo));
 }));
 document.getElementById('insertGhost').addEventListener('click',()=>insertInstruction(next));
}
function nextDataLocality(){
 const occupied=new Set(data.map(cell=>Number(cell.locality)));
 for(let locality=1;locality<100;locality++)if(!occupied.has(locality))return locality;
 return 100;
}
function insertData(locality=nextDataLocality()){
 if(!Number.isInteger(locality)||locality<1||locality>=100||data.some(cell=>Number(cell.locality)===locality))return;
 data.push({locality,value:0,comment:''});data.sort((a,b)=>a.locality-b.locality);
 renderData();markSourceDirty();
}
function nextInstructionLocality(){
 const occupied=new Set(instructions.map(i=>Number(i.locality)));
 for(let locality=101;locality<=999;locality++)if(!occupied.has(locality))return locality;
 return 1000;
}
function insertInstruction(locality=Number(document.getElementById('instructionJump').value)){
 if(!Number.isInteger(locality)||locality<101||locality>999||instructions.some(i=>Number(i.locality)===locality))locality=nextInstructionLocality();
 if(locality>999)return;
 instructions.push({locality,op:'+0',first:0,second:0,result:1,comment:''});
 instructions.sort((a,b)=>a.locality-b.locality);renderInstructions();markSourceDirty();
}
renderData();renderInstructions();

document.getElementById('compileBtn').addEventListener('click',runMachine);
document.getElementById('restart').onclick=()=>{stopPlayback();stepIndex=0;renderStep()};
document.getElementById('prevStep').onclick=()=>{stopPlayback();stepIndex=Math.max(0,stepIndex-1);renderStep()};
document.getElementById('nextStep').onclick=()=>{stopPlayback();stepIndex=Math.min(Math.max(0,steps.length-1),stepIndex+1);renderStep()};
document.getElementById('playPause').onclick=()=>playbackTimer?stopPlayback():startPlayback();
document.getElementById('playSpeed').addEventListener('input',()=>{
 document.getElementById('speedLabel').textContent=`${document.getElementById('playSpeed').value} ms`;
 if(playbackTimer){stopPlayback();startPlayback()}
});
document.getElementById('addData').onclick=()=>{
 const locality=Number(document.getElementById('dataJump').value);
 insertData(locality>0&&locality<100&&!data.some(cell=>Number(cell.locality)===locality)?locality:nextDataLocality());
};
document.getElementById('addInstruction').onclick=()=>insertInstruction();
document.getElementById('jumpData').onclick=()=>jumpTo('data',Number(document.getElementById('dataJump').value));
document.getElementById('jumpInstruction').onclick=()=>jumpTo('instruction',Number(document.getElementById('instructionJump').value));
document.getElementById('standaloneComments').addEventListener('input',markSourceDirty);

function jumpTo(kind,locality){
 const table=kind==='data'?dataRows:instructionRows;
 const row=table.querySelector(`tr[data-locality="${locality}"]`);
 document.getElementById(kind==='data'?'dataJump':'instructionJump').value=String(locality);
 if(row){row.scrollIntoView({block:'center'});row.classList.add('ram-highlight');setTimeout(()=>row.classList.remove('ram-highlight'),1200)}
 else toast(`La localidad ${String(locality).padStart(3,'0')} no tiene una fila declarada`);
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
  stopPlayback();
  const comments=document.getElementById('standaloneComments').value.split('\n');
  const response=await fetch('/api/machine',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({data:numericData,instructions:numericInstructions,comments,inputs:inputs.map(Number),optimize:document.getElementById('optimize').checked})});
  const result=await response.json();
  optimizedAway=result.optimization_report?.removed_localities||[];
  optimizationChanges=result.optimization_report?.changes||[];
  objectWords=result.object?.words||[];
  document.getElementById('sourcePreview').textContent=result.source||'';
  document.getElementById('sourceStatus').textContent='Fuente traducida por Rust desde las filas de datos e instrucciones.';
  steps=result.steps||[];stepIndex=0;consoleEvents=[];
  let emitted=0;
  steps.forEach((step,index)=>{
   for(let outputIndex=emitted;outputIndex<step.output.length;outputIndex++){
    consoleEvents.push({stepIndex:index,sourceLocality:step.source_locality,value:step.output[outputIndex]});
   }
   emitted=step.output.length;
  });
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
  const transitions=(trace.steps||[]).flatMap(step=>{
   const characters=Array.from(step.character);
   return characters.map((character,index)=>`${step.line}:${step.column+index} ${JSON.stringify(character)} ${step.from_state} → ${step.to_state}${index===characters.length-1&&step.emitted_token?` · ${step.emitted_token}`:''}`);
  });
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
  const report=result.optimization_report||{};
  const changes=(report.changes||[]).map(change=>`loc. ${String(change.locality).padStart(3,'0')}: ${change.before} → ${change.after} (${change.reason})`);
  const detail=[
   `Instrucciones: ${report.original_instruction_count||0} antes, ${report.optimized_instruction_count||0} después.`,
   'Cambios con motivo:',
   ...(changes.length?changes:['Sin cambios.']),
   `Localidades eliminadas: ${(report.removed_localities||[]).map(value=>String(value).padStart(3,'0')).join(', ')||'ninguna'}.`,
   `Barreras vectoriales: ${(report.vector_barriers||[]).map(value=>String(value).padStart(3,'0')).join(', ')||'ninguna'}.`,
   `Bloques antes: ${JSON.stringify(report.blocks||[])}`,
   `Bloques después: ${JSON.stringify(report.optimized_blocks||[])}`,
   '',
   'IR optimizado:',
   formatQuadruples(result.quadruples||[])
  ].join('\n');
  return `<details class="phase-artifact"><summary>Antes/después, motivos, bloques y barreras</summary><pre>${escapeHtml(detail)}</pre></details>`;
 }
 if(phase===6){
  const object=result.object||{};
  const words=(object.words||[]).map(word=>`${String(word.locality).padStart(3,'0')} (origen ${String(word.source_locality).padStart(3,'0')}): ${word.word}`);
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
 return quads.map(q=>`${String(q.locality).padStart(3,'0')}${q.source_locality!==q.locality?` (origen ${String(q.source_locality).padStart(3,'0')})`:''} ${q.op} ${String(q.first).padStart(3,'0')} ${String(q.second).padStart(3,'0')} ${String(q.result).padStart(3,'0')}`).join('\n')||'Sin cuádruplas.';
}
function renderQuadruples(quads){
 document.getElementById('quadruples').textContent=formatQuadruples(quads);
}
function renderStep(){
 if(!steps.length){
  document.getElementById('execution').textContent='Sin ejecución.';
  document.getElementById('consoleOutput').textContent='Sin salida.';
  return;
 }
 stepIndex=Math.max(0,Math.min(stepIndex,steps.length-1));
 const step=steps[stepIndex];
 instructionRows.querySelectorAll('tr').forEach(row=>row.classList.remove('ram-highlight'));
 const currentRow=instructionRows.querySelector(`[data-locality="${step.source_locality}"]`);
 if(currentRow)currentRow.classList.add('ram-highlight');
 const ramRows=step.memory.slice(0,101).map((value,locality)=>`<tr><td>${String(locality).padStart(3,'0')}</td><td>${value}</td></tr>`).join('');
 const sourceByAddress=new Map(objectWords.map(word=>[word.locality,word.source_locality]));
 const codeRows=step.memory.slice(101).map((value,index)=>({locality:index+101,value})).filter(row=>row.value!==0).map(row=>`<tr><td>${String(row.locality).padStart(3,'0')}${sourceByAddress.has(row.locality)&&sourceByAddress.get(row.locality)!==row.locality?` (origen ${String(sourceByAddress.get(row.locality)).padStart(3,'0')})`:''}</td><td>${row.value}</td></tr>`).join('');
 document.getElementById('execution').innerHTML=`<h3>Paso ${stepIndex+1} de ${steps.length}: ${escapeHtml(step.message)}</h3><p>PC ${String(step.locality).padStart(3,'0')} · localidad fuente ${String(step.source_locality).padStart(3,'0')}</p><strong>RAM de datos y delimitador · 000–100</strong><table><thead><tr><th>Localidad</th><th>Valor</th></tr></thead><tbody>${ramRows}</tbody></table><strong>RAM de instrucciones · objeto codificado</strong><table><thead><tr><th>PC / origen</th><th>Palabra</th></tr></thead><tbody>${codeRows}</tbody></table><div class="output"><strong>Salida:</strong> ${step.output.length?step.output.join(', '):'—'}</div>`;
 renderConsole(stepIndex);
}
function renderConsole(throughStep=steps.length-1){
 const visible=consoleEvents.filter(event=>event.stepIndex<=throughStep);
 document.getElementById('consoleOutput').innerHTML=visible.length?visible.map(event=>`<div class="console-line">Paso ${event.stepIndex+1} · loc. ${String(event.sourceLocality).padStart(3,'0')}: ${escapeHtml(event.value)}</div>`).join(''):'Sin salida.';
}
function optimizationReason(locality){
 return optimizationChanges.find(change=>change.locality===locality)?.reason||'El optimizador eliminó esta instrucción.';
}
function startPlayback(){
 if(!steps.length)return;
 if(stepIndex>=steps.length-1)stepIndex=0;
 document.getElementById('playPause').textContent='Pausar';
 playbackTimer=setInterval(()=>{
  if(stepIndex>=steps.length-1){stopPlayback();return}
  stepIndex++;renderStep();
  if(stepIndex>=steps.length-1)stopPlayback();
 },Number(document.getElementById('playSpeed').value));
 renderStep();
}
function stopPlayback(){
 if(playbackTimer){clearInterval(playbackTimer);playbackTimer=null}
 document.getElementById('playPause').textContent='Reproducir';
}
function markSourceDirty(){
 optimizedAway=[];optimizationChanges=[];
 instructionRows.querySelectorAll('.optimized-away').forEach(row=>{row.classList.remove('optimized-away');row.removeAttribute('title')});
 document.getElementById('sourceStatus').textContent='Las tablas cambiaron; vuelve a compilar para actualizar la fuente.';
}
function escapeHtml(value){return String(value).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#039;'})[c])}
function toast(message){const el=document.getElementById('toast');el.textContent=message;el.classList.add('show');setTimeout(()=>el.classList.remove('show'),2200)}
