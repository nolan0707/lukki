//! 方案设计产物的内容检查。
//!
//! 这里只判断“写了没有”：必需的小节、字段、覆盖项、图和用例是否存在。
//! “写得好不好”由 `docs/WORKFLOW.md` 的方案设计 rubric 和独立审查者判断，工具不替代。

use std::fs;
use std::path::Path;

use crate::check::collect_ids;
use crate::model::{Diagnostic, Phase, State};
use crate::store::topic_dir;

const REQUIRED_SECTIONS: [&str; 13] = [
    "目标与非目标",
    "使用方代码",
    "设计问题",
    "决策记录",
    "领域模型",
    "契约走查",
    "总体图",
    "契约验证",
    "需求覆盖",
    "约束遵守",
    "外部依赖",
    "未解决限制",
    "后续待办",
];

const QUESTION_LABELS: [&str; 7] = [
    "候选",
    "来源对照",
    "候选比较",
    "选择",
    "拒绝理由",
    "后果与风险",
    "推翻条件",
];

const OBJECT_COLUMNS: [&str; 4] = ["存在理由", "必要性", "身份与生命周期", "关系"];

const WALKTHROUGH_PARTS: [&str; 4] = ["对外操作", "返回值", "公开类型", "调用方义务"];

const VERIFICATION_PARTS: [&str; 4] = ["场景用例", "探针用例", "变异检查", "契约评审"];

const VERIFICATION_ROOT: &str = "contract-verification/";

/// 总体图是否已嵌入且文件存在。契约评审通过前缺图只提示，不作为阻断；
/// 冻结、前进或确认设计时由 [`check_design_diagrams`] 按阻断检查。
pub fn check_design_diagrams(root: &Path, state: &State, diagnostics: &mut Vec<Diagnostic>) {
    if !Phase::FULL.contains(&state.phase) || state.phase < Phase::Designing {
        return;
    }
    if state
        .artifacts
        .iter()
        .any(|artifact| artifact.stage == Phase::Designing && artifact.stale)
    {
        return;
    }
    let dir = topic_dir(root, &state.topic);
    let Ok(text) = fs::read_to_string(dir.join("design.md")) else {
        return;
    };
    let relative = format!("docs/topics/{}/design.md", state.topic);
    let Some(diagrams) = split_sections(&text, "## ")
        .into_iter()
        .find(|(heading, _)| heading.contains("总体图"))
        .map(|(_, body)| body)
    else {
        return;
    };
    for (message, remediation) in diagram_problems(&dir, &diagrams) {
        diagnostics.push(Diagnostic::blocking(
            "DESIGN_DIAGRAM_MISSING",
            Some(&state.topic),
            Some(&relative),
            None,
            message,
            remediation,
        ));
    }
}

/// 证据索引存在 `E` 编号表时，核对设计正文引用的编号与来源归属。
///
/// 编号必须出现在 `evidence.md` 中；“只提到一个来源”的句子（按分号、句号、
/// 换行切分）引用的每个编号都必须属于该来源。跨来源比较写在同句时不判定，
/// 断言是否被事实支撑仍由独立审查判断。
fn check_evidence_references(
    design: &str,
    evidence: &str,
    mut report: impl FnMut(&'static str, String, &'static str),
) {
    let index = evidence_index(evidence);
    if index.is_empty() {
        return;
    }
    let mut sources: Vec<&str> = index.iter().map(|(_, source)| source.as_str()).collect();
    sources.sort_unstable();
    sources.dedup();
    let mut unknown: Vec<String> = Vec::new();
    let mut mismatches: Vec<(String, String, String)> = Vec::new();
    for segment in design.split(['；', ';', '。', '\n']) {
        let references = evidence_refs(segment);
        for reference in &references {
            if index.iter().all(|(id, _)| id != reference) && !unknown.contains(reference) {
                unknown.push(reference.clone());
            }
        }
        let mentioned: Vec<&str> = sources
            .iter()
            .copied()
            .filter(|source| mentions_source(segment, source))
            .collect();
        if mentioned.len() != 1 {
            continue;
        }
        let expected = mentioned[0];
        for reference in &references {
            if let Some((_, actual)) = index.iter().find(|(id, _)| id == reference)
                && actual != expected
                && !mismatches.contains(&(reference.clone(), expected.to_owned(), actual.clone()))
            {
                mismatches.push((reference.clone(), expected.to_owned(), actual.clone()));
            }
        }
    }
    for reference in unknown {
        report(
            "DESIGN_EVIDENCE_UNKNOWN",
            format!("设计正文引用了证据索引中不存在的编号 {reference}"),
            "核对取证索引中的编号；确需新增事实时回到取证阶段补登记",
        );
    }
    for (reference, expected, actual) in mismatches {
        report(
            "DESIGN_EVIDENCE_SOURCE_MISMATCH",
            format!("该句只提到来源 {expected}，却引用了属于 {actual} 的证据 {reference}"),
            "把编号换成该来源的事实条目，或拆句分别写明来源与对应编号",
        );
    }
}

/// 从 `evidence.md` 的表格行读出 `E` 编号与来源键（如 `claude-code`）。
fn evidence_index(evidence: &str) -> Vec<(String, String)> {
    let mut index = Vec::new();
    for line in evidence.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("| E") {
            continue;
        }
        let cells: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() < 4 {
            continue;
        }
        let id = cells[0];
        if !id[1..].chars().all(|character| character.is_ascii_digit()) {
            continue;
        }
        let Some(key) = cells[3]
            .split_once('[')
            .and_then(|(_, rest)| rest.split_once(" 笔记]"))
            .map(|(key, _)| key.to_owned())
        else {
            continue;
        };
        index.push((id.to_owned(), key));
    }
    index
}

/// 正文中的 `E` 加数字引用，要求前面不是标识符字符、后面不是数字。
fn evidence_refs(text: &str) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    let mut references = Vec::new();
    let mut i = 0;
    while i < characters.len() {
        if characters[i] == 'E'
            && i + 1 < characters.len()
            && characters[i + 1].is_ascii_digit()
            && !i.checked_sub(1).is_some_and(|before| {
                characters[before].is_ascii_alphanumeric() || characters[before] == '_'
            })
        {
            let mut end = i + 1;
            while end < characters.len() && characters[end].is_ascii_digit() {
                end += 1;
            }
            references.push(characters[i..end].iter().collect());
            i = end;
        } else {
            i += 1;
        }
    }
    references
}

fn mentions_source(segment: &str, source: &str) -> bool {
    let alias = source.replace('-', " ").to_lowercase();
    let haystack = segment.to_lowercase();
    let mut start = 0;
    while let Some(position) = haystack[start..].find(&alias) {
        let index = start + position;
        let before = haystack[..index].chars().next_back();
        let after = haystack[index + alias.len()..].chars().next();
        if !before.is_some_and(|character| character.is_alphanumeric())
            && !after.is_some_and(|character| character.is_alphanumeric())
        {
            return true;
        }
        start = index + alias.len();
    }
    false
}

fn diagram_problems(dir: &Path, body: &str) -> Vec<(String, &'static str)> {
    let mut problems = Vec::new();
    let targets = image_targets(body);
    if targets.len() < 2 {
        problems.push((
            format!(
                "总体图一节嵌入了 {} 张图，需要系统总体图和设计总图两张",
                targets.len()
            ),
            "契约评审通过后由作图子代理绘制并导出，用“![说明](文件)”嵌入正文",
        ));
    }
    for target in targets {
        if !target.contains("://") && !dir.join(&target).is_file() {
            problems.push((
                format!("嵌入的图 {target} 不存在"),
                "重新导出该图或修正链接",
            ));
        }
    }
    problems
}

pub fn check_design(root: &Path, state: &State, diagnostics: &mut Vec<Diagnostic>) {
    if !Phase::FULL.contains(&state.phase) || state.phase < Phase::Designing {
        return;
    }
    // 上游回溯后旧设计标记为待复核，进入方案设计阶段时先修订再冻结；
    // 在这之前不按新需求检查旧设计内容。
    if state
        .artifacts
        .iter()
        .any(|artifact| artifact.stage == Phase::Designing && artifact.stale)
    {
        return;
    }
    let dir = topic_dir(root, &state.topic);
    let Ok(text) = fs::read_to_string(dir.join("design.md")) else {
        return;
    };
    let relative = format!("docs/topics/{}/design.md", state.topic);
    macro_rules! report {
        ($code:expr, $message:expr, $remediation:expr $(,)?) => {
            diagnostics.push(Diagnostic::blocking(
                $code,
                Some(&state.topic),
                Some(&relative),
                None,
                $message,
                $remediation,
            ))
        };
    }

    let evidence = fs::read_to_string(dir.join("evidence.md")).unwrap_or_default();
    check_evidence_references(&text, &evidence, |code, message, remediation| {
        report!(code, message, remediation);
    });

    let sections = split_sections(&text, "## ");
    let section = |keyword: &str| {
        sections
            .iter()
            .find(|(heading, _)| heading.contains(keyword))
            .map(|(_, body)| body.as_str())
    };
    for keyword in REQUIRED_SECTIONS {
        if section(keyword).is_none() {
            report!(
                "DESIGN_SECTION_MISSING",
                format!("设计缺少小节：{keyword}"),
                "按方案设计内容契约补上该小节；确实没有内容时写明“无”及原因",
            );
        }
    }

    let questions: Vec<(String, String)> = split_sections(&text, "### ")
        .into_iter()
        .filter(|(heading, _)| question_id(heading).is_some())
        .collect();
    if questions.is_empty() {
        report!(
            "DESIGN_QUESTION_MISSING",
            "设计没有设计问题（“### DQ”加序号的小节）".to_owned(),
            "每个设计问题写成一个“### DQ1 名称”小节",
        );
    }
    for (heading, body) in &questions {
        let id = question_id(heading).unwrap_or_default();
        for label in QUESTION_LABELS {
            if !has_field(body, label) {
                report!(
                    "DESIGN_QUESTION_FIELD_MISSING",
                    format!("设计问题 {id} 缺少字段：{label}"),
                    "补齐该字段；来源没有对应做法时在来源对照里写明“来源无对应”",
                );
            }
        }
        if has_field(body, "候选")
            && nested_items(body, "候选") < 2
            && !has_field(body, "唯一候选理由")
        {
            report!(
                "DESIGN_CANDIDATES_TOO_FEW",
                format!("设计问题 {id} 的候选少于两个"),
                "在“候选”下逐条列出至少两个候选；确实只有一个时增加“唯一候选理由”字段",
            );
        }
    }

    let requirements = fs::read_to_string(dir.join("requirements.md")).unwrap_or_default();
    if let Some(coverage) = section("需求覆盖") {
        for id in ["F", "N", "C"]
            .iter()
            .flat_map(|prefix| collect_ids(&requirements, prefix))
        {
            if !contains_token(coverage, &id) {
                report!(
                    "DESIGN_REQUIREMENT_UNCOVERED",
                    format!("需求覆盖中没有 {id}"),
                    "在“需求覆盖与追踪”里为该需求或设计约束写明对应的契约与用例",
                );
            }
        }
    }

    match verification_dir(&text).filter(|name| root.join(VERIFICATION_ROOT).join(name).is_dir()) {
        None => report!(
            "DESIGN_VERIFICATION_DIR_MISSING",
            "设计没有指向已存在的契约验证目录".to_owned(),
            "在设计中写出 contract-verification/<目录>/ 并确认目录存在",
        ),
        Some(name) => {
            let mut code = String::new();
            read_tree(&root.join(VERIFICATION_ROOT).join(name), &mut code);
            let code = code.to_lowercase();
            for id in scenario_ids(&requirements) {
                let lower = id.to_lowercase();
                if !contains_token(&code, &lower)
                    && !contains_token(&code, &lower.replace('-', "_"))
                {
                    report!(
                        "DESIGN_SCENARIO_WITHOUT_CASE",
                        format!("判定场景 {id} 在契约验证目录中没有用例"),
                        "为该场景写用例，并在用例名或注释中标出场景编号",
                    );
                }
            }
        }
    }

    if let Some(model) = section("领域模型") {
        let has_table = model.lines().any(|line| {
            line.trim_start().starts_with('|')
                && OBJECT_COLUMNS.iter().all(|column| line.contains(column))
                && (line.contains("命名依据") || line.contains("名称依据"))
        });
        if !has_table {
            report!(
                "DESIGN_OBJECT_FIELD_MISSING",
                "领域模型没有逐个对象写明存在理由、必要性、身份与生命周期、关系和命名依据的表"
                    .to_owned(),
                "用一张表逐个对象写明这五项",
            );
        }
    }

    if let Some(walkthrough) = section("契约走查") {
        let parts = split_sections(walkthrough, "### ");
        for keyword in WALKTHROUGH_PARTS {
            if !parts.iter().any(|(heading, _)| heading.contains(keyword)) {
                report!(
                    "DESIGN_WALKTHROUGH_INCOMPLETE",
                    format!("契约走查缺少：{keyword}"),
                    "在“契约走查”下增加对应的“###”小节",
                );
            }
        }
    }

    if let Some(diagrams) = section("总体图") {
        for (message, remediation) in diagram_problems(&dir, diagrams) {
            diagnostics.push(Diagnostic::advisory(
                "DESIGN_DIAGRAM_MISSING",
                Some(&state.topic),
                Some(&relative),
                None,
                message,
                remediation,
            ));
        }
    }

    if let Some(verification) = section("契约验证") {
        for keyword in VERIFICATION_PARTS {
            if !verification.contains(keyword) {
                report!(
                    "DESIGN_VERIFICATION_RECORD_INCOMPLETE",
                    format!("契约验证记录缺少：{keyword}"),
                    "记录该项的结果；契约评审写明审查者、结论和修改记录",
                );
            }
        }
    }
}

/// 按标题前缀切分小节，返回（标题文字，正文）。围栏代码块里的行不当作标题；
/// 正文到下一个同级或更高级标题为止。
fn split_sections(text: &str, marker: &str) -> Vec<(String, String)> {
    let level = marker.trim_end().len();
    let mut sections: Vec<(String, String)> = Vec::new();
    let mut open = false;
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if !fenced && line.starts_with('#') {
            let hashes = line
                .chars()
                .take_while(|character| *character == '#')
                .count();
            if hashes == level && line[hashes..].starts_with(' ') {
                sections.push((line[hashes..].trim().to_owned(), String::new()));
                open = true;
                continue;
            }
            if hashes < level {
                open = false;
                continue;
            }
        }
        if open && let Some((_, body)) = sections.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    sections
}

fn question_id(heading: &str) -> Option<String> {
    let digits: String = heading
        .strip_prefix("DQ")?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    (!digits.is_empty()).then(|| format!("DQ{digits}"))
}

/// 列表项里“标签：”之后的文字；标签后可以带一个全角括号说明，例如“候选比较（使用方代码）：”。
fn label_value<'a>(line: &'a str, label: &str) -> Option<&'a str> {
    let rest = line
        .trim_start()
        .trim_start_matches(['-', '*', ' '])
        .strip_prefix(label)?;
    let rest = match rest.strip_prefix('（') {
        Some(inner) => &inner[inner.find('）')? + '）'.len_utf8()..],
        None => rest,
    };
    rest.strip_prefix('：').or_else(|| rest.strip_prefix(':'))
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// 字段有内容：写在标签同一行，或写成标签下面缩进的子列表。
fn has_field(body: &str, label: &str) -> bool {
    let lines: Vec<&str> = body.lines().collect();
    lines.iter().enumerate().any(|(index, line)| {
        label_value(line, label).is_some_and(|value| {
            let value = value.trim();
            if !value.is_empty() {
                return !value.starts_with("<!--");
            }
            lines[index + 1..]
                .iter()
                .find(|next| !next.trim().is_empty())
                .is_some_and(|next| indent(next) > indent(line))
        })
    })
}

/// 标签下面一层子列表的条数。
fn nested_items(body: &str, label: &str) -> usize {
    let lines: Vec<&str> = body.lines().collect();
    let Some(start) = lines
        .iter()
        .position(|line| label_value(line, label).is_some())
    else {
        return 0;
    };
    let base = indent(lines[start]);
    let mut level = None;
    let mut count = 0;
    for line in &lines[start + 1..] {
        if line.trim().is_empty() {
            continue;
        }
        let current = indent(line);
        if current <= base {
            break;
        }
        if current == *level.get_or_insert(current) {
            count += 1;
        }
    }
    count
}

/// `needle` 作为完整编号出现：前面不是字母或数字，后面不是数字。
fn contains_token(haystack: &str, needle: &str) -> bool {
    haystack.match_indices(needle).any(|(index, _)| {
        let before = haystack[..index].chars().next_back();
        let after = haystack[index + needle.len()..].chars().next();
        !before.is_some_and(|character| character.is_ascii_alphanumeric())
            && !after.is_some_and(|character| character.is_ascii_digit())
    })
}

/// 需求基线中的判定场景编号，形如 `F01-S1`、`N02-S3`。
fn scenario_ids(requirements: &str) -> Vec<String> {
    let characters: Vec<char> = requirements.chars().collect();
    let mut ids: Vec<String> = Vec::new();
    let digits = |from: usize| {
        characters[from..]
            .iter()
            .take_while(|character| character.is_ascii_digit())
            .count()
    };
    for (index, character) in characters.iter().enumerate() {
        if !matches!(character, 'F' | 'N')
            || (index > 0 && characters[index - 1].is_ascii_alphanumeric())
        {
            continue;
        }
        let number = digits(index + 1);
        let dash = index + 1 + number;
        if number == 0
            || characters.get(dash) != Some(&'-')
            || characters.get(dash + 1) != Some(&'S')
        {
            continue;
        }
        let scenario = digits(dash + 2);
        if scenario == 0 {
            continue;
        }
        let id: String = characters[index..dash + 2 + scenario].iter().collect();
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// 设计中写出的契约验证目录名（`contract-verification/` 之后的一段）。
fn verification_dir(text: &str) -> Option<&str> {
    text.match_indices(VERIFICATION_ROOT)
        .find_map(|(index, _)| {
            let rest = &text[index + VERIFICATION_ROOT.len()..];
            let end = rest
                .find(|character: char| {
                    !(character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.'))
                })
                .unwrap_or(rest.len());
            let name = rest[..end].trim_end_matches('.');
            (!name.is_empty()).then_some(name)
        })
}

/// 读入目录下的文本文件；跳过构建输出和隐藏目录。
fn read_tree(dir: &Path, output: &mut String) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || name == "target" {
            continue;
        }
        if path.is_dir() {
            read_tree(&path, output);
        } else if let Ok(content) = fs::read_to_string(&path) {
            output.push_str(&content);
            output.push('\n');
        }
    }
}

/// 正文里嵌入的图片目标（`![说明](目标)`）；围栏代码块里的不算。
fn image_targets(body: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut fenced = false;
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if fenced {
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find("![") {
            rest = &rest[start + 2..];
            let Some(open) = rest.find("](") else {
                break;
            };
            let after = &rest[open + 2..];
            let Some(close) = after.find(')') else {
                break;
            };
            let target = after[..close].split_whitespace().next().unwrap_or_default();
            if !target.is_empty() {
                targets.push(target.to_owned());
            }
            rest = &after[close..];
        }
    }
    targets
}
