'use strict';

// Labels are translations. Nodes, transitions, evidence and outcomes come from Rust.
const questions = {
  ...passageQuestions,
  native_table:['Native table caption?','原生表题？'],
  native_figure:['Figcaption by image?','原生图题紧邻图片？'],
  native_generic:['Other figcaption?','其他原生题注？'],
  heading_or_toc:['Heading or TOC match?','标题或目录匹配？'],
  credit:['Credit or note?','来源或附注？'],
  numbered:['Numbered label?','有题注编号？'],
  missing_image:['No adjacent image?','缺少相邻图片？'],
  strong_association:['Structure or style?','结构或样式支持？'],
  prose_reference:['Prose reference?','正文引用？'],
  wrong_object:['Object mismatch?','相邻对象不匹配？'],
  table_label:['Table number?','表格编号？'],
  listing_label:['Listing number?','代码清单编号？'],
  empty: ['Empty text?', '文本为空？'],
  native_heading: ['Native heading?', '原生标题？'],
  toc_match: ['TOC match?', '目录匹配？'],
  caption_or_credit: ['Caption or credit?', '题注或来源？'],
  sentence_ending: ['Sentence ending?', '句末标点？'],
  too_long: ['Too long?', '超出长度限制？'],
  non_title_text_or_size: ['No letters or small type?', '缺少文字或字号过小？'],
  centered_bold: ['Centered and bold?', '居中且加粗？'],
  larger_font: ['Large enough?', '字号足够大？'],
  next_prose: ['Prose follows?', '后接正文？'],
  uppercase: ['Prose + uppercase?', '后接正文且全大写？']
};

const question = id => questions[id] ? tr(...questions[id]) : id;
const num = n => Number(n.toFixed(4));
const pct = n => num(100 * n) + '%';
const stepOf = (c,id) => c?.trace.find(s => s.rule === id);
const numId = n => String(n + 1).padStart(2, '0');
const caseLabel = c => names[c.id] ? tr(...names[c.id]) : c.id;
const caseName = c => numId(report.cases.indexOf(c)) + ' · ' + caseLabel(c);

function neighborTags(v) {
  return [v.previous,v.next].map(tag => tag ? '<'+tag+'>' : '—').join(' · ');
}
function evidence(step) {
  const v = step.actual;
  switch (step.rule) {
    case 'empty': return v.length + tr(' characters',' 个字符');
    case 'native_figure': return '<'+v.tag+'> · '+ (v.image ? tr('Image','有图片') : tr('No image','无图片'));
    case 'heading_or_toc': return '<'+v.tag+'>'+(v.toc_match ? tr(' · TOC',' · 目录') : '');
    case 'numbered': case 'table_label': case 'listing_label': return v.label || tr('None','无编号');
    case 'missing_image': return neighborTags(v);
    case 'strong_association': return (v.shared ? '<figure>' : (zh ? aligns[v.alignment] : v.alignment)+' · '+num(v.size)+'×') +
      ' · '+v.length+tr(' chars',' 字符')+' · “'+v.last+'”';
    case 'prose_reference': return v.suffix ? '“'+v.suffix+'”' : tr('Label only','仅编号');
    case 'wrong_object': return v.label+' · '+neighborTags(v.neighbors);
    case 'credit': return '“'+v.prefix+'”';
    case 'native_table': case 'native_generic':
    case 'native_heading': return '<' + v.tag + '>';
    case 'toc_match': return tr('TOC match ', '目录匹配 ') + yes(v.toc_match);
    case 'caption_or_credit': return '“' + v.prefix + '”';
    case 'sentence_ending': return tr('Last character ', '末尾字符 ') + '“' + v.last + '”';
    case 'too_long': return tr('Characters ', '字符 ') + v.length + ' / ' + v.max_length +
      tr(' · Words ', ' · 词数 ') + v.words + ' / ' + v.max_words;
    case 'non_title_text_or_size': return tr('Letters ', '含文字 ') + yes(v.letters) + ' · ' +
      num(v.size) + tr('× · Minimum ', '× · 下限 ') + num(v.min_size) + '×';
    case 'centered_bold': return (zh ? aligns[v.alignment] : v.alignment) + ' · ' +
      pct(v.bold) + tr(' bold · Minimum ', ' 加粗 · 下限 ') + pct(v.min_bold);
    case 'larger_font': return num(v.size) + tr('× · Minimum ', '× · 下限 ') + num(v.min_size) + '×';
    case 'next_prose': return tr('Following prose ', '后接正文 ') + yes(v.next_is_prose);
    case 'uppercase': return tr('Following prose ', '后接正文 ') + yes(v.next_is_prose) +
      tr(' · Uppercase ', ' · 全大写 ') + (v.uppercase === null ? tr('skipped','未执行') : yes(v.uppercase));
    default: return passageTasks[task] ? passageEvidence(v) : JSON.stringify(v);
  }
}

function graphLink(c, id) {
  return taskLink(task,true) + '/' + (c?.id || 'all') + '/' + id;
}

function pathList(c) {
  const box = el('section','path-box');
  const title = el('div','path-title');
  const link = el('a','',tr('View on graph ↗','在决策图中查看 ↗'));
  link.href = graphLink(c, c.trace.at(-1).rule);
  title.append(el('h3','',tr('Decision path','执行路径')),link);
  const list = el('ol','trace');
  for (const [i,step] of c.trace.entries()) {
    const item = el('li');
    const row = el('a');
    row.href = graphLink(c,step.rule);
    row.append(el('span','sequence',numId(i)), el('span','',question(step.rule)),
      el('span','observation',evidence(step)),el('b', step.matched ? 'yes':'no',yes(step.matched)));
    item.append(row);
    list.append(item);
  }
  const outcome = el('li','outcome ' + (c.expected === c.actual ? 'right':'wrong'));
  outcome.append(icon(c.expected === c.actual ? 'check':'cross'), tr('Return ', '返回') + role(c.actual));
  list.append(outcome);
  box.append(title,list);
  return box;
}

function navigate(scroll) {
  if (!report) return;
  const [view, caseId, nodeId] = location.hash.slice(1).replace(new RegExp('^'+task+'/'),'').split('/');
  const graphMode = view === 'rules';
  const wasGraph = !$('#rules').hidden;
  $('#examples').hidden = graphMode;
  $('#rules').hidden = !graphMode;
  $('#status').hidden = graphMode;
  $('#task-picker').value=task;
  for (const link of document.querySelectorAll('#tasks a[data-task]')) {
    link.href=taskLink(link.dataset.task,graphMode);
    if (link.dataset.task===task) link.setAttribute('aria-current','page');
    else link.removeAttribute('aria-current');
  }
  for (const [i,link] of [...$('#views').children].entries()) {
    link.href=taskLink(task,i===1);
    if ((i===1)===graphMode) link.setAttribute('aria-current','page');
    else link.removeAttribute('aria-current');
  }
  document.title = 'Semantia · ' + $(graphMode ? '#rules h1' : '.intro h1').textContent;
  if (graphMode) {
    const c = report.cases.find(row => row.id === caseId);
    const node = report.graph.nodes.find(n => n.id === nodeId) ||
      report.graph.nodes.find(n => n.id === report.graph.entry);
    if (!wasGraph && scroll) window.scrollTo(0,0);
    drawGraph(c,node,!wasGraph,scroll);
    return;
  }
  if (!scroll) return;
  const example = report.cases.find(c => c.id === view);
  if (!example) { window.scrollTo(0,0); return; }
  const article = document.getElementById(view);
  if (article.hidden) {
    filter='all';
    $('#query').value='';
    updateVisible();
  }
  if (wasGraph) article.querySelector('details').open = true;
  article.scrollIntoView();
}

function statistics() {
  const stats = new Map();
  for (const n of report.graph.nodes) stats.set(n.id,{yes:[],no:[]});
  for (const c of report.cases) {
    for (const s of c.trace) stats.get(s.rule)[s.matched ? 'yes':'no'].push(c);
  }
  return stats;
}

function coverage(stats) {
  const counts = [...stats.values()];
  const visited = counts.filter(s => s.yes.length + s.no.length).length;
  const branches = counts.flatMap(s => [s.yes,s.no]).filter(list => list.length).length;
  const box = $('#coverage');
  box.replaceChildren();
  for (const [title, value, total] of [[tr('Nodes','节点覆盖'),visited,stats.size],
                                      [tr('Branches','分支覆盖'),branches,2 * stats.size]]) {
    const item = el('div');
    item.append(el('small','',title),el('b','',value + ' / ' + total),
      el('span','', (100 * value / total).toFixed(1) + '%'));
    box.append(item);
  }
}

function condition(id) {
  if (passageTasks[task]) return tr(...passageConditions[id]);
  const v = report.graph.limits;
  if (isCaption()) {
    const captions = {
      empty:['No text remains after trimming whitespace.','去掉首尾空白后没有文本。'],
      native_table:['A caption element names its enclosing table.','原生 caption 元素标注所属表格。'],
      native_figure:['A figcaption is next to an image.','原生 figcaption 与图片相邻。'],
      native_generic:['Keep a figcaption without a neighboring image as a generic caption.','没有相邻图片的 figcaption 保留为通用题注。'],
      heading_or_toc:['A heading tag or a verified TOC match takes priority.','优先保护 h1–h6 和目录位置、文字均匹配的标题。'],
      credit:['Identify explicit source, credit and note prefixes.','检查明确的来源、署名或附注前缀。'],
      numbered:['The text starts with a figure, table or listing label and a number.','开头是图、表或代码清单标签，且紧跟编号。'],
      missing_image:['An unnumbered paragraph needs an adjacent image.','无编号的普通段落需要紧邻图片。'],
      strong_association:['Up to '+v.max_unlabelled+' characters. Requires a shared figure or centered text at most '+v.small_size+'× body size without final sentence punctuation.',
        '不超过 '+v.max_unlabelled+' 字符。与图片同属 figure，或居中、字号不超过正文的 '+v.small_size+' 倍且无句末标点。'],
      prose_reference:['Check for prose cues after the number, such as “shows” or “illustrates”.','检查编号后的“展示了”“所示”“shows”等正文引用表达。'],
      wrong_object:['A figure needs an image, a table needs a table, and a listing needs pre, code or blockquote on either side.','图题需相邻图片，表题需相邻表格，代码题注需相邻 pre、code 或 blockquote。'],
      table_label:['The matched label identifies a table.','已匹配的编号以表格标签开头。'],
      listing_label:['A listing label identifies a code example. The remaining labels identify figures.','检查是否为代码清单编号，其余已匹配的编号为图号。']
    };
    return tr(...captions[id]);
  }
  const explanations = {
    empty: ['No text remains after trimming whitespace.', '去掉首尾空白后没有文本。'],
    native_heading: ['The source tag is h1 through h6.', '原始标签是 h1 到 h6 之一。'],
    toc_match: ['The destination and normalized label both match the table of contents.', '目录目标位置和规范化后的标题文字均匹配。'],
    caption_or_credit: ['A numbered figure, table or listing label, or an explicit credit prefix.', '以图、表、代码清单等编号标记或明确的来源说明开头。'],
    sentence_ending: ['Ends with one of these marks  ' + v.endings.join('  '), '末尾出现以下任一符号  ' + v.endings.join('  ')],
    too_long: [
      'More than '+v.han_length+' characters with Han text or '+v.length+' otherwise, or over '+v.words+' whitespace-separated words.',
      '含汉字时超过 '+v.han_length+' 字符，其他文本超过 '+v.length+' 字符，或按空白分隔后超过 '+v.words+' 个词。'],
    non_title_text_or_size: ['No alphabetic characters, or size below '+num(v.min_size)+'× body text.',
      '无字母或汉字等文字，或字号小于正文的 '+num(v.min_size)+' 倍。'],
    centered_bold: ['Centered with at least '+pct(v.bold)+' of visible text bold.', '居中对齐且至少 '+pct(v.bold)+' 的可见文字加粗。'],
    larger_font: ['Size is at least '+num(v.large_size)+'× body text.', '字号达到正文的 '+num(v.large_size)+' 倍或更大。'],
    next_prose: ['The next block is body text.', '下一块是普通正文。'],
    uppercase: ['Body text follows and the text qualifies as an uppercase label. A single acronym is excluded.',
      '后接正文且符合全大写短语规则。单独的缩写不计入。']
  };
  return explanations[id] ? tr(...explanations[id]) : id;
}

// The rule description already gives the thresholds. Show only the observed values here.
function shortEvidence(step) {
  const v = step.actual;
  switch (step.rule) {
    case 'wrong_object': return neighborTags(v.neighbors);
    case 'strong_association': return v.shared ? '<figure>' : (zh ? aligns[v.alignment] : v.alignment)+' · '+num(v.size)+'×';
    case 'empty': return v.length + tr(' chars',' 字符');
    case 'toc_match': return v.toc_match ? tr('Matched','匹配') : tr('Unmatched','不匹配');
    case 'sentence_ending': return '“' + v.last + '”';
    case 'too_long': return v.length + tr(' chars · ',' 字符 · ') + v.words + tr(' words',' 词');
    case 'non_title_text_or_size': return (v.letters ? tr('Letters','有文字') : tr('No letters','无文字')) +
      ' · ' + num(v.size) + '×';
    case 'centered_bold': return (zh ? aligns[v.alignment] : v.alignment) + ' · ' + pct(v.bold);
    case 'larger_font': return num(v.size) + '×';
    case 'next_prose': return v.next_is_prose ? tr('Prose','正文') : tr('No prose','非正文');
    case 'uppercase': return !v.next_is_prose ? tr('No prose','未后接正文') :
      (v.uppercase ? tr('Uppercase','全大写') : tr('Not uppercase','非全大写'));
    default: return evidence(step);
  }
}

function inspector(node, c, groups) {
  const box = $('#inspector');
  box.replaceChildren();
  const idx = report.graph.nodes.indexOf(node);
  const title = el('div','rule-title');
  const source = el('a','source');
  source.append(icon('code'));
  source.href = sourcePath() + (passageTasks[task] ? '.rs#L' : '/graph.rs#L') + node.line;
  source.target = '_blank';
  source.rel = 'noopener';
  source.title = tr('View Rust implementation','查看 Rust 实现');
  source.setAttribute('aria-label',source.title);
  title.append(el('span','sequence',numId(idx)),el('h2','',question(node.id)),source);
  box.append(title,el('p','description',condition(node.id)));
  for (const key of ['yes','no']) {
    const side = el('section','branch-list');
    side.append(el('h3','',yes(key === 'yes')));
    if (!groups[key].length) side.append(el('small','uncovered',tr('No cases','暂无案例')));
    for (const row of groups[key]) {
      const step = stepOf(row,node.id);
      const line = el('div','related');
      const follow = el('a','follow');
      follow.append(el('span','case-number',numId(report.cases.indexOf(row))),el('span','',caseLabel(row)));
      follow.href = graphLink(row,node.id);
      follow.title = tr('Follow case path','查看案例路径');
      if (row === c) follow.setAttribute('aria-current','true');
      const open = el('a','open',shortEvidence(step));
      open.href = '#' + row.id;
      open.title = tr('Open case ','打开案例 ') + caseName(row) + ' · ' + evidence(step);
      open.setAttribute('aria-label',open.title);
      line.append(follow,open);
      side.append(line);
    }
    box.append(side);
  }
}

// Dagre positions the decisions. Each return is drawn at its own exit so a
// short-circuit does not need a long connector back across unrelated tests.
const H = 46;
function layout(compact) {
  const W = compact ? 184 : 216;
  const endW = compact ? 86 : 104;
  const graph = new dagre.graphlib.Graph().setGraph({rankdir:'TB',ranksep:46,nodesep:compact ? 24 : 96})
    .setDefaultEdgeLabel(() => ({}));
  for (const node of report.graph.nodes) graph.setNode(node.id, {width:W,height:H});
  for (const node of report.graph.nodes) {
    for (const dest of [node.yes, node.no]) if (dest.next) graph.setEdge(node.id,dest.next);
  }
  dagre.layout(graph);
  // Dagre may flip siblings to minimize crossings. Keep the continuation
  // directly below its test and order forks by outcome, not by return role.
  for (const node of report.graph.nodes) {
    const parent = graph.node(node.id);
    const left = graph.node(node.no.next);
    const right = graph.node(node.yes.next);
    if (left && right) {
      const offset = Math.abs(right.x - left.x) / 2;
      left.x = parent.x - offset;
      right.x = parent.x + offset;
    } else if (left) {
      left.x = parent.x;
    }
  }
  // Reserve space on the right for the affirmative exits.
  const width = graph.graph().width + (compact ? 28 : 200);
  // Place a side exit below the node if the adjacent lane or chart edge
  // would cut through the result. A fork can have unequal branch depths.
  const crowdedRanks = new Set();
  for (const node of report.graph.nodes) {
    const point = graph.node(node.id);
    const direction = node.yes.end ? 1 : -1;
    const outer = point.x + direction * ((compact ? 160 : 196) + endW/2);
    const blocked = graph.nodes().some(id => {
      const peer = graph.node(id);
      return peer.y === point.y && (peer.x-point.x)*direction > 0 &&
        (peer.x-outer)*direction < W/2+8;
    });
    const edge = outer + (compact ? 14 : 32);
    point.below = (!!node.yes.end !== !!node.no.end) && (blocked || edge < 0 || edge > width);
    if (point.below) crowdedRanks.add(point.y);
  }
  for (const id of graph.nodes()) {
    const point = graph.node(id);
    point.x += compact ? 14 : 32;
    point.y += 66 + [...crowdedRanks].filter(row => row < point.y).length * 56;
  }
  return {graph, width, W, endW, compact, height:graph.graph().height + 166 + crowdedRanks.size * 56};
}

function svg(tag, attributes, text) {
  const e = document.createElementNS('http://www.w3.org/2000/svg',tag);
  for (const [k,v] of Object.entries(attributes)) e.setAttribute(k,v);
  if (text !== undefined) e.textContent = text;
  return e;
}

function boxAt(group, x, y, width, height, radius) {
  group.append(svg('rect',{x:x-width/2,y:y-height/2,width,height,rx:radius}));
}

function connector(canvas, start, end, label, style, horizontal) {
  const group = svg('g',{class:'edge '+style});
  const [x,y] = start;
  const [tx,ty] = end;
  const mx = (x+tx)/2, my = (y+ty)/2;
  const d = horizontal || x===tx ? 'M'+start+' L'+end :
    'M'+start+' C'+x+','+my+' '+tx+','+my+' '+end;
  const direction = horizontal ? (tx>x ? 0 : 180) : 90;
  group.append(svg('path',{d}), svg('polygon',{
    points:'0,0 -7,-4 -7,4',transform:'translate('+end+') rotate('+direction+')'
  }));
  if (label) {
    const compactExit = horizontal && diagram.compact;
    const ax = compactExit ? tx + Math.sign(tx-x) * diagram.endW/2 :
      horizontal ? mx : x===tx ? mx+27 : mx;
    const ay = compactExit ? my-26 : horizontal ? my-13 : my;
    group.append(svg('text',{x:ax,y:ay+4},label));
  }
  canvas.append(group);
}

function drawEdges(canvas, graph, node, c, groups) {
  const {x,y,below} = graph.node(node.id);
  const {W,endW,compact} = diagram;
  const step = stepOf(c,node.id);
  for (const key of ['yes','no']) {
    const dest = node[key];
    const taken = step && step.matched === (key === 'yes');
    const count = groups[key].length;
    const label = yes(key === 'yes');
    const style = (count ? '' : 'unused ') + (c ? (taken ? 'lit':'dim') : '');
    if (dest.next) {
      const to = graph.node(dest.next);
      const offset = below ? -52 : 0;
      connector(canvas,[x+offset,y+H/2],[to.x+offset,to.y-H/2],label,style,false);
      continue;
    }
    const horizontal = !below && !!(node.yes.next || node.no.next);
    // Single exits sit beside a test. Paired exits occupy the next rank.
    const sign = key === 'yes' ? 1 : -1;
    const distance = horizontal ? (compact ? 160 : 196) : (compact ? 50 : 72);
    const ex = x + sign * distance, ey = y + (horizontal ? 0 : 84);
    const start = horizontal ? [x+sign*W/2,y] : [x,y+H/2];
    const end = horizontal ? [ex-sign*endW/2,ey] : [ex,ey-16];
    connector(canvas,start,end,label,style,horizontal);
    const result = taken ? (c.actual === c.expected ? 'right':'wrong') : '';
    const group = svg('g',{class:'exit '+style+' '+result});
    boxAt(group,ex,ey,endW,32,16);
    group.append(svg('text',{x:ex,y:ey+5},role(dest.end.role)));
    canvas.append(group);
  }
}

let scale = 1;
let diagram;
let drag;
const viewport = () => $('.viewport');
const fitScale = () => Math.min(1,viewport().offsetWidth/diagram.width);
function zoomTo(value, reset=false) {
  const pane = viewport();
  const x = pane.clientWidth >= diagram.width*scale ? diagram.width/2 : (pane.scrollLeft+pane.clientWidth/2)/scale;
  const y = (pane.scrollTop+pane.clientHeight/2)/scale;
  scale = Math.min(2, Math.max(0.25,value));
  // Let the page fit every rank. Only manual magnification needs a pan area.
  const fit = fitScale();
  pane.classList.toggle('zoomed',scale > fit);
  pane.style.maxHeight = scale > fit ? Math.ceil(diagram.height*fit) + 'px' : '';
  const sheet = $('#sheet');
  sheet.style.width = diagram.width*scale + 'px';
  sheet.style.height = diagram.height*scale + 'px';
  $('#zoom').textContent = Math.round(100*scale)+'%';
  pane.scrollLeft = reset ? 0 : x*scale-pane.clientWidth/2;
  pane.scrollTop = reset ? 0 : y*scale-pane.clientHeight/2;
}

function focusNode(point) {
  const pane = viewport();
  const W = diagram.W;
  const top = point.y*scale - pane.scrollTop;
  const left = point.x*scale - pane.scrollLeft;
  if (top < 35 || top > pane.clientHeight-35) pane.scrollTop = point.y*scale - pane.clientHeight/2;
  if (left < W*scale/2 || left > pane.clientWidth-W*scale/2) pane.scrollLeft = point.x*scale - pane.clientWidth/2;
}

function drawGraph(c, selected, fresh, scroll) {
  const pane = viewport();
  const select = $('#focus-case');
  select.replaceChildren(new Option(tr('All execution paths','全部执行路径'), 'all'));
  for (const row of report.cases) select.add(new Option(caseName(row),row.id));
  select.value = c?.id || 'all';
  select.setAttribute('aria-label',tr('Follow a case','选择案例路径'));
  select.onchange = () => {
    const row = report.cases.find(k => k.id === select.value);
    location.hash = graphLink(row, row?.trace.at(-1).rule || selected.id);
  };
  const stats = statistics();
  coverage(stats);
  inspector(selected,c,stats.get(selected.id));
  const compact = pane.offsetWidth < 555;
  if (diagram?.compact !== compact) {
    diagram = layout(compact);
    fresh = true;
  }
  const {graph,width,height,W} = diagram;
  const canvas = svg('svg',{viewBox:'0 0 '+width+' '+height, class:'diagram',
    'aria-label':tr('Decision graph','决策图')});
  const entry = graph.node(report.graph.entry);
  const start = svg('g',{class:'entry'});
  boxAt(start,entry.x,26,160,32,16);
  start.append(svg('text',{x:entry.x,y:31}, c ? c.id : tr('Input · ','输入 · ') + report.cases.length));
  canvas.append(start);
  connector(canvas,[entry.x,42],[entry.x,entry.y-H/2],'','lit',false);
  const nodes = report.graph.nodes;
  for (const node of nodes) drawEdges(canvas,graph,node,c,stats.get(node.id));
  for (const [index,node] of nodes.entries()) {
    const {x,y} = graph.node(node.id);
    const counts = stats.get(node.id);
    const total = counts.yes.length + counts.no.length;
    const step = stepOf(c,node.id);
    const label = question(node.id);
    const number = numId(index);
    const next = graphLink(c,node.id);
    const group = svg('a',{href:next,class:'decision' + (total ? '':' unused') +
      (c ? (step ? ' lit':' dim'):'') + (node===selected ? ' chosen':''),
      'data-rule':node.id,'aria-label':number+' '+label});
    group.append(svg('title',{},step ? label+' · '+evidence(step) : label));
    boxAt(group,x,y,W,H,9);
    const line = svg('text',{x,y:y+5});
    line.append(svg('tspan',{class:'sub'},number),svg('tspan',{dx:8},label));
    group.append(line);
    canvas.append(group);
  }
  $('#sheet').replaceChildren(canvas);
  for (const line of canvas.querySelectorAll('.decision text')) {
    if (line.getComputedTextLength() > W-16) {
      line.setAttribute('textLength',W-16);
      line.setAttribute('lengthAdjust','spacingAndGlyphs');
    }
  }
  for (const label of canvas.querySelectorAll('.exit text')) {
    if (label.getComputedTextLength() > diagram.endW-10) {
      label.setAttribute('textLength',diagram.endW-10);
      label.setAttribute('lengthAdjust','spacingAndGlyphs');
    }
  }
  if (fresh) zoomTo(fitScale(),true);
  if (scroll) {
    focusNode(graph.node(selected.id));
    canvas.querySelector('.chosen').scrollIntoView({block:'nearest',inline:'nearest'});
  }
  if (scroll && document.activeElement === document.body && !fresh) {
    canvas.querySelector('.chosen')?.focus({preventScroll:true});
  }
  pane.setAttribute('aria-label',tr('Pan the graph or use arrow keys','拖动画布或使用方向键浏览'));
  $('#smaller').title = tr('Zoom out','缩小');
  $('#bigger').title = tr('Zoom in','放大');
  $('#zoom').title = tr('Reset zoom','还原缩放');
}

function initGraphControls() {
  const pane = viewport();
  let lastWidth = 0;
  new ResizeObserver(() => {
    if (!diagram || !pane.offsetWidth || pane.offsetWidth === lastWidth) return;
    lastWidth = pane.offsetWidth;
    navigate(false);
    zoomTo(fitScale(),true);
    const active = document.querySelector('.chosen');
    if (active) focusNode(diagram.graph.node(active.dataset.rule));
  }).observe(pane);
  $('#smaller').onclick = () => zoomTo(scale/1.2);
  $('#bigger').onclick = () => zoomTo(scale*1.2);
  $('#zoom').onclick = () => zoomTo(1);
  $('#fit').onclick = () => zoomTo(fitScale(),true);
  pane.addEventListener('pointerdown', e => {
    if (!pane.classList.contains('zoomed') || e.pointerType !== 'mouse' || e.button !== 0 || e.target.closest('a')) return;
    if (e.target === pane && e.offsetX >= pane.clientWidth) return;
    drag = {x:e.clientX,y:e.clientY,left:pane.scrollLeft,top:pane.scrollTop};
    pane.setPointerCapture(e.pointerId);
    pane.classList.add('dragging');
  });
  pane.addEventListener('pointermove', e => {
    if (!drag) return;
    pane.scrollLeft = drag.left + drag.x - e.clientX;
    pane.scrollTop = drag.top + drag.y - e.clientY;
  });
  pane.addEventListener('lostpointercapture', () => {
    drag = null;
    pane.classList.remove('dragging');
  });
}
