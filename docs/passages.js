'use strict';

// Display metadata only. Graph topology, rule outcomes and observations come from Rust.
const passageTasks = {
  ordinals: {
    title:['Chapter numbers','章节序号评测'], graph:['Chapter number decisions','章节序号决策图'],
    description:['Check whether a standalone number introduces the next title.','结合后一块标题，区分独立章号、页码和普通数字。']
  },
  separators: {
    title:['Separator recognition','分隔符评测'], graph:['Separator decisions','分隔符决策图'],
    description:['Compare rules, recurring symbols, thin images and intentional space.','对比水平线、重复符号、装饰图片和显式留白。']
  },
  definitions: {
    title:['Definition lists','定义列表评测'], graph:['Definition decisions','定义列表决策图'],
    description:['Inspect native terms and descriptions alongside compact glossary entries.','识别原生术语与释义，检查术语表中的单段条目。']
  },
  footnotes: {
    title:['Footnotes and endnotes','脚注与尾注评测'], graph:['Footnote decisions','脚注与尾注决策图'],
    description:['Inspect note bodies and sections using explicit roles and verified links.','根据语义标记和双向链接，识别脚注正文、尾注和注释区。']
  },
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
  'ordinal-001':['Chapter number', '英文章号'],
  'ordinal-002':['Chinese part number', '中文篇号'],
  'ordinal-003':['Roman numeral', '罗马数字'],
  'ordinal-004':['Number before a styled title', '多级编号后接已确认标题'],
  'ordinal-005':['Before ordinary prose', '数字后接正文'],
  'ordinal-006':['Page marker', '页码标记'],
  'ordinal-007':['Number inside a list', '列表中的数字'],
  'ordinal-008':['Complete heading', '编号和标题同一行'],
  'separator-001':['Horizontal rule', '原生水平线'],
  'separator-002':['Spaced asterisks', '星号间有空格'],
  'separator-003':['Centered ornament beside a rule', '横线旁的居中花饰'],
  'separator-004':['Thin image', '细长装饰图'],
  'separator-005':['Authored blank', '显式留白'],
  'separator-006':['Asterisks inside code', '代码中的星号'],
  'separator-007':['Unconfirmed dash', '缺少上下文的横线'],
  'separator-008':['Captioned image', '带题注的图片'],
  'definition-001':['Native term', '原生术语'],
  'definition-002':['Native description', '原生释义'],
  'definition-003':['Compact glossary entry', '术语表中的单段条目'],
  'definition-004':['Full-width colon', '全角冒号'],
  'definition-005':['Colon in prose', '正文中的冒号'],
  'definition-006':['Heading in a glossary', '术语表内的标题'],
  'definition-007':['Missing description', '缺少释义'],
  'definition-008':['Web address', '网址中的冒号'],
  'footnote-001':['Explicit footnote', '显式脚注'],
  'footnote-002':['Explicit endnote', '列表中的尾注'],
  'footnote-003':['Notes section', '尾注区'],
  'footnote-004':['Verified return link', '注标与注释双向关联'],
  'footnote-005':['One-way reference', '仅有单向引用'],
  'footnote-006':['Note in prose', '正文中的提示'],
  'footnote-007':['Bibliography', '参考文献条目'],
  'footnote-008':['Heading above notes', '注释区的标题'],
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
  heading_ordinal:['Chapter no.','章节序号'],
  not_ordinal:['Not ordinal','非章号'],
  rule:['Rule','水平线'],
  symbols:['Symbols','符号分隔'],
  ornament:['Ornament','装饰图'],
  spacing:['Spacing','留白'],
  not_separator:['Not a break','非分隔符'],
  term:['Term','术语'],
  description:['Description','释义'],
  glossary_entry:['Entry','术语条目'],
  not_definition:['Not a pair','非定义'],
  footnote:['Footnote','脚注'],
  endnote:['Endnote','尾注'],
  note_section:['Notes area','注释区'],
  not_footnote:['Not a note','非注释'],
  media_source:['Media source','图表来源'],quote_credit:['Quote credit','引文署名'],
  not_attribution:['Not a credit','非署名或来源'],ordered:['Ordered','有序列表'],
  unordered:['Unordered','无序列表'],not_list:['Not a list','非列表'],
  quote:['Quote','引用'],not_quote:['Not a quote','非引用'],undecided:['Undecided','待判定']
};
const passageRules = {
  ordinal_excluded:['Protected block','受保护的结构'],
  invalid_ordinal:['No standalone number','缺少独立章号'],
  title_follows:['Separate title follows','后接独立标题'],
  separator_excluded:['Protected block','受保护的结构'],
  horizontal_rule:['Horizontal rule','水平线'],
  thin_ornament:['Thin uncaptioned image','无题注的细长图'],
  ordinary_image:['Other image','其他图片'],
  blank_space:['Intentional blank','显式留白'],
  separator_symbols:['Decorative symbols','分隔符号'],
  native_term:['Term in dl','原生术语'],
  native_description:['Description in dl','原生释义'],
  outside_glossary:['Outside glossary prose','不属于术语表段落'],
  glossary_pair:['Term and definition','术语与释义齐全'],
  note_section:['Notes collection','注释区'],
  note_excluded:['Protected block','受保护的结构'],
  explicit_footnote:['Explicit footnote','显式脚注'],
  explicit_endnote:['Explicit endnote','显式尾注'],
  linked_note:['Verified link pair','双向链接'],
  missing_title:['No following title','未找到后续标题'],
  no_separator:['Insufficient decoration','分隔依据不足'],
  missing_pair:['No valid pair','术语与释义不匹配'],
  unverified_note:['No verified note','注释依据不足'],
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
  ordinal_excluded:['Excluded context?','排除该上下文？'],
  invalid_ordinal:['Invalid number?','编号格式不符？'],
  title_follows:['Title follows?','后接标题？'],
  separator_excluded:['Excluded context?','排除该上下文？'],
  horizontal_rule:['Horizontal rule?','水平线？'],
  thin_ornament:['Thin ornament?','细长装饰图？'],
  ordinary_image:['Other image?','其他图片？'],
  blank_space:['Intentional space?','显式留白？'],
  separator_symbols:['Separator symbols?','分隔符号？'],
  native_term:['Term in dl?','原生术语？'],
  native_description:['Description in dl?','原生释义？'],
  outside_glossary:['Outside glossary?','非术语表段落？'],
  glossary_pair:['Term and definition?','术语和释义齐全？'],
  note_section:['Notes collection?','注释区？'],
  note_excluded:['Excluded context?','排除该上下文？'],
  explicit_footnote:['Footnote role?','脚注标记？'],
  explicit_endnote:['Endnote role?','尾注标记？'],
  linked_note:['Verified link pair?','注标双向关联？'],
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
  ordinal_excluded:['Only body headings, paragraphs and divs qualify. Exclude page markers, code and embedded content.','只检查正文中的标题、段落与 div，排除页码、整块代码和嵌入内容。'],
  invalid_ordinal:['Look for a short Arabic, dotted, Roman or Chinese chapter number, or an explicit appendix label. A complete title with a number stays intact.','识别短数字、点分编号、罗马数字、中文章号和附录编号。保留编号与标题同一行的完整标题。'],
  title_follows:['The next block must be a native heading or an independently verified title with letters and more than a number.','后一块须为原生标题或已确认的标题，包含文字且不能只是另一个编号。'],
  separator_excluded:['Check hr, p, div and standalone img in the body. Protect code, TOC matches and embedded content.','只检查正文中的 hr、p、div 和独立图片。排除代码、目录匹配及嵌入内容。'],
  horizontal_rule:['Look for hr or an empty, accessibility-hidden block with a visible border.','检查 hr，或对辅助技术隐藏且有可见边框的空块。'],
  thin_ornament:['Require an image 32–512 px wide, 1–8 px high and at least 8 times as wide as tall. Exclude alt text and adjacent captions.','图宽 32–512 px、高 1–8 px，宽高比至少为 8。排除有替代文字或相邻题注的图片。'],
  ordinary_image:['Remaining images cannot act as blank space or separator symbols.','其余图片不参与留白和符号判断。'],
  blank_space:['An empty block needs authored spacing, a nonbreaking space or an ideographic space.','空块须有显式间距、不换行空格或全角空格。'],
  separator_symbols:['Look for repeated stars or bullets, or decorative punctuation hidden from accessibility. Weak marks need centering and a nearby rule or spaced prose on both sides.','检查重复星号、圆点或对辅助技术隐藏的装饰符号。弱符号须居中，并紧邻横线或在两段正文间留有间距。'],
  native_term:['The dt belongs to a definition list.','dt 位于 dl 中。'],
  native_description:['The dd belongs to a definition list.','dd 位于 dl 中。'],
  outside_glossary:['Only plain paragraphs in a verified glossary qualify for compact entries. Exclude code and embedded content.','只检查已确认的术语表段落，排除整块代码和嵌入内容。'],
  glossary_pair:['A colon follows a term of up to 79 characters containing letters. Require a description and exclude URLs.','术语含文字，连同冒号不超过 80 字符。冒号后须有释义，排除网址。'],
  note_section:['The block has a plural footnotes or endnotes role.','当前块标记为 footnotes 或 endnotes 集合。'],
  note_excluded:['Only blocks in body text, notes or lists qualify. Exclude code, navigation and references.','只检查正文、注释区或列表中的候选块，排除代码、导航和参考文献。'],
  explicit_footnote:['The block itself has a normalized footnote role.','块自身带有归一化后的 footnote 语义。'],
  explicit_endnote:['The block itself has a normalized endnote role.','块自身带有归一化后的 endnote 语义。'],
  linked_note:['A note reference resolves to this block and the return link resolves to the same marker.','注标指向当前块，块内回链指向同一个注标。'],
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

const evidenceLabels = {
  next_heading:['Verified next title','后续标题已确认'],page_marker:['Page marker','页码标记'],
  image_px:['Image size','图片尺寸'],caption:['Adjacent caption','相邻题注'],
  authored_spacing:['Explicit spacing','显式间距'],aria_hidden:['ARIA hidden','对辅助技术隐藏'],
  visible_border:['Visible border','可见边框'],embedded_content:['Embedded content','嵌入内容'],
  note_role:['Note role','注释语义'],note_target:['Note target','注标指向此处'],backlink:['Return link','回到原注标']
};
function structuralFeatures(v, includeFalse) {
  return Object.entries(evidenceLabels).flatMap(([key,label]) => {
    const value=v[key];
    if (value==null || (!includeFalse && !value)) return [];
    const display=Array.isArray(value) ? value.join(' × ')+' px' : typeof value==='boolean' ? yes(value) : value;
    return [[tr(...label),display]];
  });
}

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
    [tr('Next block','后一块'),context(b.next)],
    ...structuralFeatures(b.evidence || {},false)
  ];
}

function passageEvidence(v) {
  const align = a => zh ? aligns[a] : a;
  if (v.marker) return 'before' in v ? [v.before || '—',v.marker,v.after || '—'].join(' · ') : v.marker;
  if (!v.tag && v.container) return v.container+' · '+neighborTags(v)+(v.inset ? ' · '+num(v.inset)+' px' : '');
  const parts=structuralFeatures(v,true).map(pair=>pair.join(' '));
  if (v.tag) parts.unshift('<'+v.tag+'> · '+v.container+(v.code ? ' · code' : ''));
  if (v.next || v.previous) parts.push(neighborTags(v));
  if (v.prefix) parts.push('“'+v.prefix+'”');
  if (v.length != null) parts.push(v.length+tr(' chars',' 字符'));
  if (v.alignment) parts.push(align(v.alignment));
  if (v.inset != null) parts.push(num(v.inset)+' px');
  return parts.join(' · ') || tr('None','无');
}
