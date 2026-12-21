use std::fs;
use std::path::Path;

use crate::model::{Artifact, Diagnostic, Phase, State};
use crate::store::{sha256_file, topic_dir};

pub fn check_state(root: &Path, state: &State) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    check_artifacts(root, state, &mut diagnostics);
    check_review(state, &mut diagnostics);
    check_questions(root, state, &mut diagnostics);
    check_requirements(root, state, &mut diagnostics);
    crate::design::check_design(root, state, &mut diagnostics);
    diagnostics
}

fn check_artifacts(root: &Path, state: &State, diagnostics: &mut Vec<Diagnostic>) {
    for artifact in &state.artifacts {
        let path = root.join(&artifact.path);
        if !path.exists() {
            diagnostics.push(Diagnostic::blocking(
                "ARTIFACT_MISSING",
                Some(&state.topic),
                Some(&artifact.path),
                None,
                format!("冻结产物 {} 不存在", artifact.path),
                "恢复该产物或通过回溯重新记录",
            ));
            continue;
        }
        if artifact.stale {
            diagnostics.push(Diagnostic::advisory(
                "ARTIFACT_STALE",
                Some(&state.topic),
                Some(&artifact.path),
                None,
                format!("产物 {} 因上游回溯待复核", artifact.path),
                "复核受影响内容后重新冻结",
            ));
            continue;
        }
        match sha256_file(&path) {
            Ok(digest) if digest == artifact.sha256 => {}
            Ok(_) => diagnostics.push(Diagnostic::blocking(
                "FROZEN_ARTIFACT_MODIFIED",
                Some(&state.topic),
                Some(&artifact.path),
                None,
                format!("冻结产物 {} 在冻结后被修改", artifact.path),
                "回退到该阶段重新冻结，或恢复冻结版本",
            )),
            Err(message) => diagnostics.push(Diagnostic::blocking(
                "ARTIFACT_UNREADABLE",
                Some(&state.topic),
                Some(&artifact.path),
                None,
                message,
                "检查文件权限与编码",
            )),
        }
    }
    if let Some(file) = state.phase.artifact_file() {
        let path = topic_dir(root, &state.topic).join(file);
        if !path.exists() {
            diagnostics.push(Diagnostic::advisory(
                "CURRENT_ARTIFACT_MISSING",
                Some(&state.topic),
                Some(&format!("docs/topics/{}/{file}", state.topic)),
                None,
                format!("当前阶段 {} 的产物 {file} 尚未创建", state.phase),
                "按阶段内容契约创建产物",
            ));
        }
    }
}

fn check_review(state: &State, diagnostics: &mut Vec<Diagnostic>) {
    if state.review.resolved < state.review.blocking {
        diagnostics.push(Diagnostic::advisory(
            "REVIEW_BLOCKING_UNRESOLVED",
            Some(&state.topic),
            None,
            None,
            format!(
                "审查阻断项未闭环：{} 项，已解决 {} 项",
                state.review.blocking, state.review.resolved
            ),
            "逐条回应阻断项并用 record-review 更新解决数量",
        ));
    }
}

fn find_section<'a>(text: &'a str, id: &str) -> Option<&'a str> {
    let marker = format!("### {id}");
    let start = text.find(&marker)?;
    let rest = &text[start + marker.len()..];
    let end = rest.find("\n### ").unwrap_or(rest.len());
    Some(&rest[..end])
}

/// 小节标题中编号之后的名称；`section` 是 `find_section` 返回的、从编号之后开始的文本。
fn heading_name(section: &str) -> Option<&str> {
    let name = section.lines().next()?.trim();
    (!name.is_empty()).then_some(name)
}

/// 字段的值：写在标签同一行，或写成标签下面缩进的子列表（返回子列表第一项）。
fn field_value<'a>(section: &'a str, label: &str) -> Option<&'a str> {
    let mut lines = section.lines();
    while let Some(line) = lines.next() {
        let trimmed = line.trim_start_matches(['-', ' ', '*']);
        if let Some(rest) = trimmed.strip_prefix(label)
            && let Some(value) = rest.strip_prefix('：').or_else(|| rest.strip_prefix(':'))
        {
            let value = value.trim();
            if !value.is_empty() {
                return (!value.starts_with("<!--")).then_some(value);
            }
            let nested = lines.clone().find(|next| !next.trim().is_empty())?;
            let item = nested.trim_start();
            if nested.len() > item.len() && item.starts_with('-') {
                let item = item.trim_start_matches(['-', ' ']);
                return (!item.is_empty()).then_some(item);
            }
            return None;
        }
    }
    None
}

/// 需求小节里是否定义了至少一个判定场景，编号形如 `F01-S1`。
fn has_scenario(section: &str, id: &str) -> bool {
    let marker = format!("{id}-S");
    section.match_indices(&marker).any(|(index, _)| {
        section[index + marker.len()..]
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_digit())
    })
}

pub(crate) fn collect_ids(text: &str, prefix: &str) -> Vec<String> {
    let marker = format!("### {prefix}");
    text.match_indices(&marker)
        .filter_map(|(index, _)| {
            let rest = &text[index + marker.len()..];
            let id = rest
                .chars()
                .take_while(|character| character.is_ascii_digit())
                .collect::<String>();
            if id.is_empty() {
                None
            } else {
                Some(format!("{prefix}{id}"))
            }
        })
        .collect()
}

fn check_questions(root: &Path, state: &State, diagnostics: &mut Vec<Diagnostic>) {
    let path = topic_dir(root, &state.topic).join("questions.md");
    let Ok(text) = fs::read_to_string(&path) else {
        return;
    };
    let ids = collect_ids(&text, "P");
    for id in &ids {
        let Some(section) = find_section(&text, id) else {
            continue;
        };
        for label in ["服务的决策", "改变决策的答案", "失效条件", "证据依据"] {
            if field_value(section, label).is_none() {
                diagnostics.push(Diagnostic::blocking(
                    "QUESTION_FIELD_MISSING",
                    Some(&state.topic),
                    Some(&format!("docs/topics/{}/questions.md", state.topic)),
                    None,
                    format!("正式问题 {id} 缺少字段：{label}"),
                    "补齐该字段或删除不成立的问题并记录修订",
                ));
            }
        }
    }
}

fn check_requirements(root: &Path, state: &State, diagnostics: &mut Vec<Diagnostic>) {
    let path = topic_dir(root, &state.topic).join("requirements.md");
    let Ok(text) = fs::read_to_string(&path) else {
        return;
    };
    for id in collect_ids(&text, "F")
        .into_iter()
        .chain(collect_ids(&text, "N"))
    {
        let Some(section) = find_section(&text, &id) else {
            continue;
        };
        if heading_name(section).is_none() {
            diagnostics.push(Diagnostic::blocking(
                "REQUIREMENT_NAME_MISSING",
                Some(&state.topic),
                Some(&format!("docs/topics/{}/requirements.md", state.topic)),
                None,
                format!("需求 {id} 缺少名称"),
                "在编号后写简短名称，例如“### F01 调用标识与结果归属”",
            ));
        }
        for label in ["适用对象", "触发条件", "可观察结果", "前提", "边界", "依据"]
        {
            if field_value(section, label).is_none() {
                diagnostics.push(Diagnostic::blocking(
                    "REQUIREMENT_FIELD_MISSING",
                    Some(&state.topic),
                    Some(&format!("docs/topics/{}/requirements.md", state.topic)),
                    None,
                    format!("需求 {id} 缺少字段：{label}"),
                    "按需求基线内容契约补齐字段；没有前提时写“无”",
                ));
            }
        }
        if !has_scenario(section, &id) {
            diagnostics.push(Diagnostic::blocking(
                "REQUIREMENT_SCENARIO_MISSING",
                Some(&state.topic),
                Some(&format!("docs/topics/{}/requirements.md", state.topic)),
                None,
                format!("需求 {id} 没有判定场景"),
                "至少写一个判定场景并编号，例如“F01-S1”",
            ));
        }
        if section.contains("design.md") || contains_constraint_ref(section) {
            diagnostics.push(Diagnostic::blocking(
                "REQUIREMENT_MIXES_DESIGN",
                Some(&state.topic),
                Some(&format!("docs/topics/{}/requirements.md", state.topic)),
                None,
                format!("需求 {id} 引用了设计文档或设计约束编号"),
                "需求基线应独立于设计，移除设计引用",
            ));
        }
    }
    for id in collect_ids(&text, "C") {
        let Some(section) = find_section(&text, &id) else {
            continue;
        };
        for label in ["主要依据", "限定"] {
            if field_value(section, label).is_none() {
                diagnostics.push(Diagnostic::blocking(
                    "CONSTRAINT_FIELD_MISSING",
                    Some(&state.topic),
                    Some(&format!("docs/topics/{}/requirements.md", state.topic)),
                    None,
                    format!("设计约束 {id} 缺少字段：{label}"),
                    "按设计约束内容契约补齐字段，无额外限定时写“无补充限定”",
                ));
            }
        }
    }
    check_requirement_relations(&text, &state.topic, diagnostics);
}

/// 需求基线的可判定关联一致性：场景编号不跨需求引用、角色表与“适用对象”一致、问题—需求追踪与“依据”“关联问题”一致。
/// 只核对写法与集合，不判断分支覆盖或语义质量。
fn check_requirement_relations(text: &str, topic: &str, diagnostics: &mut Vec<Diagnostic>) {
    let path = format!("docs/topics/{topic}/requirements.md");
    let requirement_ids: Vec<String> = collect_ids(text, "F")
        .into_iter()
        .chain(collect_ids(text, "N"))
        .collect();
    let mut requirement_roles: std::collections::BTreeMap<
        String,
        std::collections::BTreeSet<String>,
    > = std::collections::BTreeMap::new();
    let mut requirement_basis: std::collections::BTreeMap<
        String,
        std::collections::BTreeSet<String>,
    > = std::collections::BTreeMap::new();
    for id in &requirement_ids {
        let Some(section) = find_section(text, id) else {
            continue;
        };
        for scenario in scenario_ids(section) {
            let owner = scenario_owner(&scenario);
            if owner.as_deref() != Some(id.as_str()) {
                diagnostics.push(Diagnostic::blocking(
                    "REQUIREMENT_SCENARIO_CROSS_REF",
                    Some(topic),
                    Some(&path),
                    None,
                    format!("需求 {id} 的小节里出现其他需求的场景编号 {scenario}"),
                    "判定场景只判定本需求的可观察结果，不引用其他需求的场景编号；相邻需求的行为写在相邻需求里",
                ));
            }
        }
        let roles = field_value(section, "适用对象")
            .map(split_names)
            .unwrap_or_default();
        requirement_roles.insert(id.clone(), roles);
        let basis = field_value(section, "依据")
            .map(|value| prefixed_ids(value, 'P'))
            .unwrap_or_default();
        requirement_basis.insert(id.clone(), basis);
    }
    if let Some(table) = role_table(text) {
        for (role, listed) in &table {
            for id in &requirement_ids {
                let in_table = listed.contains(id);
                let in_field = requirement_roles
                    .get(id)
                    .is_some_and(|roles| roles.contains(role));
                if in_table != in_field {
                    diagnostics.push(Diagnostic::blocking(
                        "REQUIREMENT_ROLE_TABLE_MISMATCH",
                        Some(topic),
                        Some(&path),
                        None,
                        if in_table {
                            format!("角色表说 {role} 适用于 {id}，但 {id} 的“适用对象”未列该角色")
                        } else {
                            format!("{id} 的“适用对象”列了 {role}，但角色表的“适用的需求”未列 {id}")
                        },
                        "逐行核对角色表“适用的需求”列与各项需求的“适用对象”字段",
                    ));
                }
            }
        }
        for id in &requirement_ids {
            for role in requirement_roles.get(id).into_iter().flatten() {
                if !table.contains_key(role) {
                    diagnostics.push(Diagnostic::blocking(
                        "REQUIREMENT_ROLE_TABLE_MISMATCH",
                        Some(topic),
                        Some(&path),
                        None,
                        format!("{id} 的“适用对象”写了角色表中没有的角色“{role}”"),
                        "使用综合中交互方的角色名称，并在角色表中列出",
                    ));
                }
            }
        }
    }
    if let Some(trace) = trace_table(text) {
        for id in &requirement_ids {
            let expected: std::collections::BTreeSet<String> = trace
                .iter()
                .filter(|(_, reqs, _)| reqs.contains(id))
                .map(|(problem, _, _)| problem.clone())
                .collect();
            let actual = requirement_basis.get(id).cloned().unwrap_or_default();
            if expected != actual {
                diagnostics.push(Diagnostic::blocking(
                    "REQUIREMENT_TRACE_MISMATCH",
                    Some(topic),
                    Some(&path),
                    None,
                    format!(
                        "问题—需求追踪表中覆盖 {id} 的问题为 {:?}，而 {id} 的“依据”写了 {:?}",
                        sorted(&expected),
                        sorted(&actual)
                    ),
                    "让追踪表与各项需求的“依据”双向一致",
                ));
            }
        }
        for id in collect_ids(text, "C") {
            let Some(section) = find_section(text, &id) else {
                continue;
            };
            let expected: std::collections::BTreeSet<String> = trace
                .iter()
                .filter(|(_, _, cons)| cons.contains(&id))
                .map(|(problem, _, _)| problem.clone())
                .collect();
            let actual = field_value(section, "关联问题")
                .map(|value| prefixed_ids(value, 'P'))
                .unwrap_or_default();
            if expected != actual {
                diagnostics.push(Diagnostic::blocking(
                    "REQUIREMENT_TRACE_MISMATCH",
                    Some(topic),
                    Some(&path),
                    None,
                    format!(
                        "问题—需求追踪表中关联 {id} 的问题为 {:?}，而 {id} 的“关联问题”写了 {:?}",
                        sorted(&expected),
                        sorted(&actual)
                    ),
                    "让追踪表与设计约束的“关联问题”双向一致",
                ));
            }
        }
    }
}

fn sorted(set: &std::collections::BTreeSet<String>) -> Vec<String> {
    set.iter().cloned().collect()
}

/// 小节内出现的场景编号（形如 `F01-S1`、`N02-S4`），去重并保持出现顺序。
fn scenario_ids(section: &str) -> Vec<String> {
    let bytes = section.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if matches!(bytes[index], b'F' | b'N')
            && (index == 0 || !bytes[index - 1].is_ascii_alphanumeric())
            && index + 3 < bytes.len()
            && bytes[index + 1].is_ascii_digit()
            && bytes[index + 2].is_ascii_digit()
            && bytes[index + 3] == b'-'
            && bytes[index + 4..].first() == Some(&b'S')
            && bytes.get(index + 5).is_some_and(u8::is_ascii_digit)
        {
            let mut end = index + 5;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            let id = section[index..end].to_string();
            if !found.contains(&id) {
                found.push(id);
            }
            index = end;
        } else {
            index += 1;
        }
    }
    found
}

fn scenario_owner(scenario: &str) -> Option<String> {
    let (prefix, _) = scenario.split_once("-S")?;
    Some(prefix.to_string())
}

fn split_names(value: &str) -> std::collections::BTreeSet<String> {
    value
        .trim_end_matches('。')
        .split(['、', '，', ','])
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

/// 文本里带指定前缀的编号集合，例如 `P02`、`P03`。
fn prefixed_ids(value: &str, prefix: char) -> std::collections::BTreeSet<String> {
    let chars: Vec<char> = value.chars().collect();
    let mut found = std::collections::BTreeSet::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == prefix
            && (index == 0 || !chars[index - 1].is_ascii_alphanumeric())
            && chars.get(index + 1).is_some_and(char::is_ascii_digit)
        {
            let mut end = index + 1;
            while end < chars.len() && chars[end].is_ascii_digit() {
                end += 1;
            }
            found.insert(chars[index..end].iter().collect::<String>());
            index = end;
        } else {
            index += 1;
        }
    }
    found
}

/// 解析表格行，返回去掉首尾空白后的单元格。
fn table_rows(text: &str, first_header: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            if inside {
                break;
            }
            continue;
        }
        let cells: Vec<String> = trimmed
            .trim_matches('|')
            .split('|')
            .map(|cell| cell.trim().to_string())
            .collect();
        if !inside {
            if cells.first().is_some_and(|cell| cell == first_header) {
                inside = true;
            }
            continue;
        }
        if cells
            .iter()
            .all(|cell| cell.chars().all(|c| c == '-' || c == ':'))
        {
            continue;
        }
        rows.push(cells);
    }
    rows
}

/// 角色表：角色名 → “适用的需求”列展开后的需求编号集合。
fn role_table(
    text: &str,
) -> Option<std::collections::BTreeMap<String, std::collections::BTreeSet<String>>> {
    let header = "| 角色 |";
    let start = text.find(header)?;
    let rest = &text[start..];
    let rows = table_rows(rest, "角色");
    let header_cells: Vec<&str> = rest
        .lines()
        .next()?
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect();
    let column = header_cells.iter().position(|cell| *cell == "适用的需求")?;
    let mut table = std::collections::BTreeMap::new();
    for row in rows {
        let Some(role) = row.first() else { continue };
        let listed = row.get(column).cloned().unwrap_or_default();
        table.insert(role.clone(), expand_requirement_list(&listed));
    }
    (!table.is_empty()).then_some(table)
}

fn expand_requirement_list(value: &str) -> std::collections::BTreeSet<String> {
    let mut result = std::collections::BTreeSet::new();
    for item in value.split(['、', '，', ',']) {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if let Some((start, end)) = item.split_once('—').or_else(|| item.split_once('-')) {
            let (Some(sp), Some(ep)) = (start.chars().next(), end.chars().next()) else {
                continue;
            };
            let (Ok(sn), Ok(en)) = (start[1..].parse::<u32>(), end[1..].parse::<u32>()) else {
                continue;
            };
            if sp == ep && sn <= en {
                for number in sn..=en {
                    result.insert(format!("{sp}{number:02}"));
                }
            }
        } else {
            result.insert(item.to_string());
        }
    }
    result
}

type TraceRow = (
    String,
    std::collections::BTreeSet<String>,
    std::collections::BTreeSet<String>,
);

/// 问题—需求追踪表：(问题, 覆盖的需求, 覆盖的设计约束)。
fn trace_table(text: &str) -> Option<Vec<TraceRow>> {
    let start = text.find("## 问题—需求追踪")?;
    let rest = &text[start..];
    let end = rest[1..]
        .find("\n## ")
        .map(|index| index + 1)
        .unwrap_or(rest.len());
    let rows = table_rows(&rest[..end], "问题");
    let mut trace = Vec::new();
    for row in rows {
        let problem = row.first().cloned().unwrap_or_default();
        if !problem.starts_with('P') {
            continue;
        }
        let reqs = row.get(1).map(|cell| split_names(cell)).unwrap_or_default();
        let cons = row.get(2).map(|cell| split_names(cell)).unwrap_or_default();
        trace.push((problem, reqs, cons));
    }
    (!trace.is_empty()).then_some(trace)
}

fn contains_constraint_ref(section: &str) -> bool {
    let bytes = section.as_bytes();
    let mut index = 0;
    while index + 1 < bytes.len() {
        if bytes[index] == b'C' && bytes[index + 1].is_ascii_digit() {
            let before_ok = index == 0 || !bytes[index - 1].is_ascii_alphanumeric();
            if before_ok {
                return true;
            }
        }
        index += 1;
    }
    false
}

#[allow(clippy::result_large_err)]
pub fn phase_artifact_ready(root: &Path, state: &State, phase: Phase) -> Result<(), Diagnostic> {
    let Some(file) = phase.artifact_file() else {
        return Ok(());
    };
    let relative = format!("docs/topics/{}/{file}", state.topic);
    let artifact = state
        .artifacts
        .iter()
        .rev()
        .find(|artifact| artifact.stage == phase && artifact.path == relative);
    let Some(artifact) = artifact else {
        return Err(Diagnostic::blocking(
            "ARTIFACT_NOT_FROZEN",
            Some(&state.topic),
            Some(&relative),
            None,
            format!("阶段 {phase} 的产物尚未冻结"),
            "先用 freeze 记录产物摘要",
        ));
    };
    if artifact.stale {
        return Err(Diagnostic::blocking(
            "ARTIFACT_STALE",
            Some(&state.topic),
            Some(&relative),
            None,
            format!("阶段 {phase} 的产物待复核，不能作为交接依据"),
            "复核后重新冻结",
        ));
    }
    match sha256_file(&root.join(&artifact.path)) {
        Ok(digest) if digest == artifact.sha256 => Ok(()),
        Ok(_) => Err(Diagnostic::blocking(
            "FROZEN_ARTIFACT_MODIFIED",
            Some(&state.topic),
            Some(&relative),
            None,
            format!("冻结产物 {} 在冻结后被修改", artifact.path),
            "恢复冻结版本或回退到该阶段重新冻结",
        )),
        Err(message) => Err(Diagnostic::blocking(
            "ARTIFACT_UNREADABLE",
            Some(&state.topic),
            Some(&relative),
            None,
            message,
            "检查文件是否存在",
        )),
    }
}

pub fn upsert_artifact(artifacts: &mut Vec<Artifact>, stage: Phase, path: String, sha256: String) {
    if let Some(existing) = artifacts.iter_mut().rev().find(|item| item.path == path) {
        let revision = if existing.stale || existing.sha256 != sha256 {
            existing.revision + 1
        } else {
            existing.revision
        };
        existing.stage = stage;
        existing.sha256 = sha256;
        existing.revision = revision;
        existing.stale = false;
    } else {
        artifacts.push(Artifact {
            stage,
            path,
            sha256,
            revision: 1,
            stale: false,
        });
    }
}
