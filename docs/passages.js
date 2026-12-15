'use strict';

// Display metadata only. Graph topology, rule outcomes and observations come from Rust.
const passageTasks = {
  attributions: {
    title:['Sources and credits','来源与署名评测'],
    graph:['Attribution decisions','来源与署名决策图'],
    description:['Check whether a line credits a nearby image, table or quotation.',
      '结合相邻的图片、表格和引文，区分资料来源、引文署名和普通段落。']
  },
  lists: {
    title:['List recognition','列表识别评测'],
    graph:['List decisions','列表决策图'],
    description:['Compare explicit list items with plain paragraphs that share consecutive markers.',
      '对照原生列表与连续的段落标记，查看编号和项目符号如何影响判断。']
  },
  quotes: {
    title:['Quote recognition','引用识别评测'],
    graph:['Quote decisions','引用决策图'],
    description:['Inspect quotation markup, paragraph indentation and signatures. Preformatted examples may remain undecided.',
      '查看引用标签、整段缩进和署名如何影响判断。预格式化内容保留为待判定。']
  }
};

const passageNames = {
  'attribution-001':['Image source','图片来源'],
  'attribution-002':['Table data source','表格数据来源'],
  'attribution-003':['Credit inside a quotation','引用容器内的署名'],
  'attribution-004':['Signature after indented text','缩进段落后的署名'],
  'attribution-005':['Numbered figure caption','带编号的图题'],
  'attribution-006':['Note below a table','表格下方的附注'],
  'attribution-007':['Standalone copyright notice','独立版权声明'],
  'attribution-008':['Dialogue with a dash','破折号开头的对话'],
  'list-001':['Native ordered item','原生有序列表项'],
  'list-002':['Native bullet item','原生无序列表项'],
  'list-003':['Consecutive numbers','连续数字编号'],
  'list-004':['Repeated bullets','重复的项目符号'],
  'list-005':['Chinese numbering','连续中文编号'],
  'list-006':['Isolated number','孤立编号'],
  'list-007':['Section numbers','章节编号'],
  'list-008':['Dialogue on separate lines','分行对话'],
  'quote-001':['Paragraph in a blockquote','引用容器中的段落'],
  'quote-002':['Native blockquote','原生引用块'],
  'quote-003':['Indented prose and author','整段缩进与作者署名'],
  'quote-004':['Chinese quotation and credit','中文引文与署名'],
  'quote-005':['Signature inside a quote','引用中的署名'],
  'quote-006':['Preformatted example','预格式化片段'],
  'quote-007':['Quotation marks in prose','正文中的引号'],
  'quote-008':['Indentation alone','只有整段缩进']
};
const passageRoles = {
  media_source:['Media source','图表来源'],quote_credit:['Quote credit','引文署名'],
  not_attribution:['Not a credit','非署名或来源'],ordered:['Ordered','有序列表'],
  unordered:['Unordered','无序列表'],not_list:['Not a list','非列表'],
  quote:['Quote','引用'],not_quote:['Not a quote','非引用'],undecided:['Undecided','待判定']
};
const passageRules = {
  credit_excluded:['Excluded structure','不适用的来源结构'],
  source_prefix:['Source label','来源标记'],media_context:['Related figure or table','关联图表'],
  no_media_context:['No associated media','缺少关联图表'],
  signature:['Signature form','署名形式'],no_signature:['No signature evidence','缺少署名依据'],
  quote_context:['Related quote','关联引文'],no_quote_context:['No associated quote','缺少关联引文'],
  native_ordered:['Item in an ordered list','有序列表中的列表项'],
  native_unordered:['Item in an unordered list','无序列表中的列表项'],
  list_excluded:['Outside ordinary prose','不属于普通正文'],
  no_marker:['No supported marker','无有效标记'],isolated_marker:['No matching sibling','相邻标记不连续'],
  paired_markers:['Consecutive sibling markers','相邻标记连续'],
  bullet_marker:['Repeated bullet','重复的项目符号'],ordinal_marker:['Consecutive numbering','连续编号'],
  ambiguous_code:['Code or quotation left open','代码与引用待判定'],
  quote_excluded:['Excluded structure','不适用的引用结构'],
  is_signature:['Source or signature','来源或署名'],native_quote:['Authored quotation','原生引用结构'],
  weak_indent:['Insufficient inset or right alignment','缩进不足或右对齐'],
  indented_body:['Indented paragraph','整段缩进'],
  following_credit:['Following credit','后接署名'],no_following_credit:['No matching credit','没有匹配的后置署名']
};
const passageQuestions = {
  credit_excluded:['Excluded structure?','结构不适用？'],
  source_prefix:['Source label?','有来源标记？'],
  media_context:['Related media?','有关联图表？'],
  weak_signature:['Missing signature?','缺少署名特征？'],
  quote_context:['Related quotation?','有关联引文？'],
  native_ordered:['Ordered list item?','原生有序列表项？'],
  native_unordered:['Unordered item?','原生无序列表项？'],
  list_excluded:['Excluded context?','排除该上下文？'],
  no_marker:['Missing marker?','缺少有效标记？'],
  isolated_marker:['Isolated marker?','孤立标记？'],
  bullet_marker:['Bullet marker?','项目符号？'],
  ambiguous_code:['Code or preformatted?','代码或预格式化？'],
  quote_excluded:['Excluded structure?','结构不适用？'],
  is_signature:['Source or signature?','来源或署名？'],
  native_quote:['Native quotation?','原生引用？'],
  weak_indent:['Weak indent evidence?','缩进依据不足？'],
  following_credit:['Followed by a credit?','后接署名？']
};
const passageConditions = {
  empty:['No visible text after trimming.','去掉首尾空白后没有文字。'],
  heading_or_toc:['Preserve h1–h6 and verified TOC entries.','保护 h1–h6 及目录匹配的标题。'],
  credit_excluded:['Only paragraphs, citations and blockquotes outside code, lists and navigation qualify.','只检查正文、图表或引文中的 p、cite 和 blockquote，排除整块代码。'],
  source_prefix:['An explicit source or credit label with a colon and content, or © followed by text.','来源或署名标签后有冒号及内容，或 © 后有文字。'],
  media_context:['Check both neighbors for images, tables or captions and the container for a figure or table.','相邻块是图片、表格或题注，或当前块位于图表容器中。'],
  weak_signature:['Look for a short cite, a line starting with a long dash, or a right-aligned credit. Questions and exclamations are excluded.','寻找较短的 cite、破折号开头的署名或右对齐的落款。排除问句和感叹句。'],
  quote_context:['Look for a quotation container, a preceding quotation or an indented passage with a right-aligned credit. A cite may precede a blockquote.','检查引用容器、前置引用或整段缩进后的右对齐署名。cite 也可以位于引用前。'],
  native_ordered:['The original li belongs to an ol.','原始 li 属于 ol。'],
  native_unordered:['The original li belongs to a ul.','原始 li 属于 ul。'],
  list_excluded:['Only ordinary body paragraphs can form an inferred list.','只从正文普通段落恢复列表，排除注释、导航、参考文献和整块代码等。'],
  no_marker:['Check bullets, circled numbers and delimited Arabic, Chinese, alphabetic or Roman numbers. Exclude dashes and decimal headings.','识别项目符号、带圈数字和带分隔符的数字、中文、字母或罗马编号，排除破折号与小数式章节编号。'],
  isolated_marker:['At least one adjacent paragraph must repeat the bullet or continue the same numbering in sequence.','至少一个相邻段落要有相同项目符号，或有同一格式且顺序相连的编号。'],
  bullet_marker:['Repeated bullets form unordered items. Numbered sequences form ordered items.','相同项目符号表示无序列表，连续编号表示有序列表。'],
  ambiguous_code:['Leave pre, code and blocks fully marked as code undecided. No AI is called.','pre、code 及整块代码标记保留为待判定，不调用 AI。'],
  quote_excluded:['Only paragraphs and blockquotes in body or quotation context qualify.','只检查正文或引用容器内的 p 和 blockquote。'],
  is_signature:['Exclude explicit sources and signatures associated with quotes.','排除明确的来源说明和关联引文的署名。'],
  native_quote:['The block is a blockquote or sits inside one.','当前块是 blockquote，或位于该容器中。'],
  weak_indent:['A candidate needs at least 4 px of whole-block inset and must not be right aligned. First-line indentation is ignored.','整段缩进至少 4 px，且不能右对齐。首行缩进不计入。'],
  following_credit:['The next line must look like a right-aligned signature with no greater inset, allowing 0.5 px for rounding.','下一块为右对齐的短署名，缩进不超过引文，容许 0.5 px 舍入误差。']
};

function passageFeatures(b) {
  const context = n => n ? '<'+n.tag+'> · '+num(n.inset_px)+' px' : '—';
  return [
    [tr('HTML tag','原始标签'),'<'+b.tag+'>'],
    [tr('Container','所在容器'),b.container],
    [tr('Alignment','对齐方式'),zh ? aligns[b.alignment] : b.alignment],
    [tr('Block inset','整段缩进'),num(b.inset_px)+' px'],
    [tr('TOC match','目录匹配'),yes(b.toc_match)],
    [tr('Entire block marked as code','整块代码标记'),yes(b.code_content)],
    [tr('Previous block','前一块'),context(b.previous)],
    [tr('Next block','后一块'),context(b.next)]
  ];
}

function passageEvidence(v) {
  const align = a => zh ? aligns[a] : a;
  if (v.marker) return 'before' in v ? [v.before || '—',v.marker,v.after || '—'].join(' · ') : v.marker;
  if (v.tag) return '<'+v.tag+'> · '+v.container+(v.code ? ' · code' : '');
  if (v.container) return v.container+' · '+neighborTags(v)+(v.inset ? ' · '+num(v.inset)+' px' : '');
  const parts=[];
  if (v.prefix) parts.push('“'+v.prefix+'”');
  if (v.length != null) parts.push(v.length+tr(' chars',' 字符'));
  if (v.alignment) parts.push(align(v.alignment));
  if (v.inset != null) parts.push(num(v.inset)+' px');
  return parts.join(' · ') || tr('None','无');
}
