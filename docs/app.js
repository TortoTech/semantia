'use strict';

const $ = selector => document.querySelector(selector);
let zh = (localStorage.getItem('language') || navigator.language).startsWith('zh');
const tr = (en, cn) => zh ? cn : en;
let report;
let filter = 'all';
const theme = matchMedia('(prefers-color-scheme: dark)');
const repo = 'https://github.com/TortoTech/semantia';
const role = value => value === 'heading' ? tr('Heading', '标题') : tr('Paragraph', '正文');
const yes = value => value ? tr('Yes', '是') : tr('No', '否');
const aligns = {left:'左对齐', right:'右对齐', center:'居中', justify:'两端对齐'};
const names = {
  'example-001': ['Native chapter heading', '原生章标题'],
  'example-002': ['Native subheading', '原生小标题'],
  'example-003': ['Table of contents match', '目录匹配的段落'],
  'example-004': ['Centered bold heading', '居中加粗的标题'],
  'example-005': ['Uppercase subheading', '全大写小标题'],
  'example-006': ['Body paragraph', '普通正文'],
  'example-007': ['Emphasized sentence', '整句加粗的正文'],
  'example-008': ['Figure caption', '加粗居中的图题']
};
// Illustrative surrounding prose is separate from the classifier input.
const context = {
  'example-002': 'As the water falls, tiny pools appear between the rocks.',
  'example-003': '清晨的潮水退去，露出沿岸层层叠叠的岩石。',
  'example-005': 'Start with the date and look for the nearest harbor.',
  'example-006': 'Below the surface, small crabs moved among the pebbles.',
  'example-007': 'The next fresh spring is on the far side of the headland.',
  'example-008': '海浪不断冲刷岩石，在崖壁下方留下了深浅不一的凹槽。'
};
const ruleNames = {
  native_heading:['Native heading tag', '原生标题标签'],
  toc_match:['Matching TOC destination and text', '目录位置和文本均匹配'],
  caption_or_credit:['Caption or source label', '题注或来源标记'],
  sentence_ending:['Sentence-ending punctuation', '陈述句等句末标点'],
  empty:['No visible text', '无可见文字'],
  too_long:['Exceeds the heading length limit', '超过标题长度限制'],
  non_title_text_or_size:['No letters or small type', '缺少文字或字号过小'],
  short_text:['Within the length limit', '符合短文本限制'],
  bold:['Predominantly bold', '文本大部分加粗'],
  centered:['Center alignment', '居中对齐'],
  larger_font:['Larger than body text', '字号大于正文'],
  next_prose:['Followed by body text', '后接正文'],
  uppercase:['Uppercase label', '全大写短语'],
  insufficient_evidence:['Insufficient evidence for a heading', '标题依据不足']
};

function el(tag, cls, text) {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text !== undefined) node.textContent = text;
  return node;
}
function icon(name) {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  const use = document.createElementNS(ns, 'use');
  use.setAttribute('href', '#' + name);
  svg.setAttribute('aria-hidden', 'true');
  svg.append(use);
  return svg;
}
function setTheme() {
  const dark = (localStorage.getItem('theme') || (theme.matches ? 'dark' : 'light')) === 'dark';
  document.documentElement.classList.toggle('dark', dark);
  $('#theme').replaceChildren(icon(dark ? 'sun' : 'moon'));
  $('#theme').title = dark ? tr('Light theme','浅色主题') : tr('Dark theme','深色主题');
  $('#theme').setAttribute('aria-label', $('#theme').title);
}

function preview(c, original) {
  const data = c.input;
  const block = el('div', 'sample');
  const label = el('div', 'label', original ? tr('Original','原始样式') : tr('Classified','分类后'));
  if (original) label.append(el('code', '', '<' + data.tag + '>'));
  const text = el('div', original ? 'text' : 'text ' + c.actual, data.text);
  text.lang = /[\u3400-\u9fff]/.test(data.text) ? 'zh' : 'en';
  if (original) {
    text.style.fontSize = data.font_size_ratio * 1.125 + 'rem';
    text.style.fontWeight = Math.round(400 + 300 * data.bold_ratio);
    text.style.textAlign = data.alignment;
  }
  block.append(label, text);
  if (data.next_is_prose && context[c.id]) block.append(el('p','prose',context[c.id]));
  return block;
}
function details(label) {
  const box = el('details');
  const toggle = el('summary','',label);
  toggle.append(icon('down'));
  box.append(toggle);
  return box;
}
function explanation(c) {
  const data = c.input;
  const info = details(tr('Input & decision path','输入与决策过程'));
  const grid = el('div','facts');
  const left = el('div');
  const dl = el('dl');
  const features = [
    [tr('HTML tag','原始标签'), '<' + data.tag + '>'],
    [tr('Relative font size','相对字号'), num(data.font_size_ratio) + '×'],
    [tr('Bold text','加粗比例'), Math.round(data.bold_ratio * 100) + '%'],
    [tr('Alignment','对齐方式'), zh ? aligns[data.alignment] : data.alignment],
    [tr('TOC match','目录匹配'), yes(data.toc_match)],
    [tr('Followed by prose','后接正文'), yes(data.next_is_prose)]
  ];
  for (const [label, value] of features) dl.append(el('dt','',label), el('dd','',value));
  left.append(el('h3','',tr('Input features','输入特征')),dl);
  const rules = el('div');
  rules.append(el('h3','',tr('Matched rules','命中规则')));
  for (const id of c.rules) {
    const line = el('p','rule');
    line.append(el('code','',id), ruleNames[id] ? tr(...ruleNames[id]) : '');
    rules.append(line);
  }
  grid.append(left,rules);
  const raw = details(tr('View JSON','查看 JSON'));
  raw.append(el('pre','',JSON.stringify(c, null, 2)));
  info.append(grid, pathList(c), raw);
  return info;
}
function card(c, index) {
  const pass = c.expected === c.actual;
  const article = el('article');
  article.id = c.id;
  const head = el('div','card-title');
  const title = names[c.id] ? tr(...names[c.id]) : c.id;
  const link = el('a','link');
  link.href = '#' + encodeURIComponent(c.id);
  link.setAttribute('aria-label', tr('Link to ','定位案例 ') + title);
  link.append(icon('link'));
  const badge = el('span', pass ? 'badge' : 'badge fail');
  badge.append(icon(pass ? 'check':'cross'), pass ? tr('Passed','通过') : tr('Failed','未通过'));
  head.append(el('span','index',String(index + 1).padStart(2,'0')),el('h2','',title),link,badge);
  const spread = el('div','spread');
  spread.append(preview(c,true),preview(c,false));
  const outcome = el('div','result');
  for (const [label, value] of [[tr('Expected','预期'),c.expected],[tr('Actual','实际'),c.actual]]) {
    const item = el('span','',label);
    item.append(el('b','',role(value)));
    outcome.append(item);
  }
  article.append(head,spread,outcome,explanation(c));
  return article;
}

function updateVisible() {
  if (!report) return;
  const term = $('#query').value.trim().toLowerCase();
  let found = 0;
  for (const item of $('#filters').children) item.setAttribute('aria-pressed', item.dataset.key === filter);
  report.cases.forEach((c,i) => {
    const row = $('#cases').children[i];
    const status = c.expected === c.actual ? 'pass':'fail';
    const terms = [c.id, i+1, String(i+1).padStart(2,'0'), ...(names[c.id] || []),
      c.input.text, c.input.tag, c.actual, role(c.actual), ...c.rules,
      ...c.rules.flatMap(r => ruleNames[r] || [])];
    row.hidden = (filter !== 'all' && filter !== status) ||
      !terms.join(' ').toLowerCase().includes(term);
    if (!row.hidden) found++;
  });
  $('#status').replaceChildren();
  if (!found) {
    const clear = el('button','',tr('Show all cases','查看全部案例'));
    clear.onclick = () => { filter='all'; $('#query').value=''; updateVisible(); $('#query').focus(); };
    $('#status').append(filter === 'fail' && !term ? tr('No failed cases in this run.','本次评测没有未通过的案例。')
      : tr('No matching cases.','没有匹配的案例。'),clear);
  }
}

// A historical, manually checked snapshot. No book excerpts or identifiers.
function snapshot() {
  const section = $('#snapshot');
  const intro = el('p','',tr(
    'Eight private EPUB excerpts were checked separately with Torto v0.11.1. All eight agreed on heading vs. non-heading at the time. Only the structure and outcomes are shown here.',
    '曾用 Torto v0.11.1 单独核对 8 条真实 EPUB 片段，当时是否为标题的判断均一致。下表只列出结构与结果，省略书籍原文。'));
  const note = el('p','',tr(
    'This is a historical check. The live report uses synthetic examples. Preview styles illustrate the two roles. Context sentences are for display only.',
    '对照表是一次历史记录。主页面用合成样本重新评测，分类后样式仅示意标题和正文的区别，配文仅用于展示。'));
  const table = el('table');
  const header = table.createTHead().insertRow();
  for (const title of [tr('Scenario & style','场景与原始样式'), 'Torto', 'Semantia']) header.append(el('th','',title));
  const rows = [
    ['h1 · 2.20×','Heading(1)'],['h3 · 1.15×','Heading(3)'],['p · 1.6×','Heading(1)'],
    ['p · 1.1×','Heading(3)'],['p · ≈1.23×','Heading(4)'],['p · 1×','Paragraph'],
    ['p · 1×','Paragraph'],['p · 1×','Caption']
  ];
  const body = table.createTBody();
  rows.forEach(([style,result],i) => {
    const row = body.insertRow();
    const scenario = row.insertCell();
    scenario.append(tr(...names['example-00'+(i+1)]), el('small','',style));
    row.insertCell().textContent = result;
    row.insertCell().textContent = i < 5 ? 'Heading' : 'Paragraph';
  });
  section.replaceChildren(intro,table,note);
}

function render() {
  document.documentElement.lang = zh ? 'zh-CN':'en';
  document.querySelectorAll('[data-en]').forEach(e => e.textContent = tr(e.dataset.en,e.dataset.zh));
  document.title = 'Semantia · ' + $('h1').textContent;
  $('#lang').textContent = tr('中文','EN');
  $('#close').setAttribute('aria-label',tr('Close','关闭'));
  $('#query').placeholder = tr('Search cases or rules','搜索案例或规则');
  $('#query').setAttribute('aria-label',$('#query').placeholder);
  $('#filters').setAttribute('aria-label',tr('Filter cases','筛选案例'));
  setTheme();
  snapshot();
  if (!report) return;
  $('#version').textContent = 'v' + report.version;
  if (report.commit) {
    $('#commit').href = repo + '/commit/' + report.commit;
    $('#commit').textContent = report.commit.slice(0,7);
    $('#commit').hidden=false;
  }
  const n = report.cases.length;
  const passed = report.cases.filter(c => c.expected === c.actual).length;
  $('#filters').replaceChildren();
  for (const [key,label,count] of [['all',tr('All cases','全部案例'),n],['pass',tr('Passed','通过'),passed],['fail',tr('Failed','未通过'),n-passed]]) {
    const b = el('button','',label);
    b.dataset.key = key;
    b.append(el('span','',count));
    b.onclick = () => {filter=key; updateVisible();};
    $('#filters').append(b);
  }
  const open = Array.from(document.querySelectorAll('#cases details'), d=>d.open);
  $('#cases').replaceChildren(...report.cases.map(card));
  document.querySelectorAll('#cases details').forEach((d,i)=>d.open=!!open[i]);
  updateVisible();
  navigate(false);
}

$('#compare').onclick = () => $('dialog').showModal();
$('#theme').onclick = () => {
  localStorage.setItem('theme',document.documentElement.classList.contains('dark') ? 'light':'dark');
  setTheme();
};
theme.addEventListener('change',setTheme);
$('#lang').onclick = () => {zh=!zh; localStorage.setItem('language',zh?'zh':'en'); render();};
$('#query').oninput = updateVisible;
initGraphControls();
render();
window.addEventListener('hashchange', () => navigate(true));
fetch('./generated/results.json').then(r => {
  if (!r.ok) throw Error(r.status);
  return r.json();
}).then(data => {
  report = data;
  render();
  if (location.hash) navigate(true);
}).catch(() => {
  $('#status').textContent = tr('Could not load the report. Refresh to retry.','报告加载失败，请刷新重试。');
});
